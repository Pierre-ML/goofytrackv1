//! Détection des contacts entre la coque du châssis et la piste, comme Bullet 2.82 :
//!
//! - coque / plan : `btConvexPlaneCollisionAlgorithm` (point d'appui le plus bas, sans
//!   perturbation, car `m_minimumPointsPerturbationThreshold` = 0) ;
//! - coque / maillage : `btConvexConcaveCollisionAlgorithm` (`btConvexTriangleCallback`) : boîte de
//!   la coque dans le repère du maillage, triangles dans l'ordre des feuilles de la BVH, puis pour
//!   chaque triangle `btConvexConvexAlgorithm`, c'est-à-dire `btGjkPairDetector` (GJK avec
//!   `btVoronoiSimplexSolver`) sur les formes sans marge, marges ajoutées ensuite. L'enveloppe du
//!   jeu n'a pas de « polyhedral features » (`m_polyhedron` = 0, lu en mémoire) : pas de découpage
//!   de faces, pas de perturbation.
//! - pénétration profonde (les formes sans marge se recoupent) : `btGjkEpaPenetrationDepthSolver`,
//!   c'est-à-dire le GJK puis l'EPA de `btGjkEpa2` (Nathanael Presson), portés opération par
//!   opération. L'ancienne résolution par axes séparateurs reste disponible avec la
//!   fonctionnalité `penetration-sat` (comparaison seulement).
//! - points de contact persistants : `btPersistentManifold` (4 points, remplacement du point qui
//!   maximise l'aire, rafraîchissement, démarrage à chaud) ; un manifold par objet de la piste,
//!   rangés comme le tableau du `btCollisionDispatcher`, puis dans l'ordre où l'île de
//!   `btSimulationIslandManager` les passe au solveur.
//!
//! Tous les calculs sont faits dans les repères de Bullet : transform du châssis, transform de la
//! pièce (triangles en repère local), décalage `positionOffset` du GJK.

use crate::coque::{Coque, SEUIL_RUPTURE_GLOBAL};
use crate::maths::{EPSILON, GRAND, Transform, V3, espace_plan, v3};
use crate::piste::{Forme, Maillage, Objet, Piste, candidats};

/// Point de contact persistant (`btManifoldPoint`), corps A = châssis, corps B = piste.
#[derive(Clone, Copy, Debug, Default)]
pub struct PointContact {
    pub local_a: V3,
    pub local_b: V3,
    pub monde_a: V3,
    pub monde_b: V3,
    /// Normale sur B (vers A), repère monde.
    pub normale: V3,
    /// Distance signée (négative = pénétration).
    pub distance: f32,
    pub frottement: f32,
    pub restitution: f32,
    /// Impulsion normale du pas précédent (démarrage à chaud).
    pub impulsion: f32,
    /// Impulsion de frottement du pas précédent.
    pub impulsion_laterale: f32,
    pub duree: i32,
    /// Indice du triangle touché dans son maillage (`m_index1`), 0 pour un plan.
    pub triangle: i32,
}

/// Jeu de 4 points de contact au plus entre le châssis et un objet (`btPersistentManifold`).
#[derive(Clone, Debug)]
pub struct Manifold {
    pub points: [PointContact; 4],
    pub nombre: usize,
    pub seuil_rupture: f32,
    pub seuil_traitement: f32,
    /// Indice de l'objet de la piste (ordre d'ajout à la [`Piste`]).
    pub objet: usize,
}

impl Manifold {
    pub fn nouveau(seuil_rupture: f32, seuil_traitement: f32) -> Manifold {
        Manifold { points: [PointContact::default(); 4], nombre: 0, seuil_rupture, seuil_traitement, objet: 0 }
    }

    pub fn vider(&mut self) {
        self.nombre = 0;
    }

    /// `getCacheEntry` : point existant le plus proche (côté A) à moins du seuil.
    fn entree_cache(&self, p: &PointContact) -> Option<usize> {
        let mut plus_court = self.seuil_rupture * self.seuil_rupture;
        let mut proche = None;
        for i in 0..self.nombre {
            let d = self.points[i].local_a - p.local_a;
            let d2 = d.dot(d);
            if d2 < plus_court {
                plus_court = d2;
                proche = Some(i);
            }
        }
        proche
    }

    /// `sortCachedPoints` : garde le plus profond et maximise l'aire (3 points, `gContactCalcArea3Points`).
    fn indice_a_remplacer(&self, p: &PointContact) -> usize {
        let mut indice_max = usize::MAX;
        let mut penetration_max = p.distance;
        for i in 0..4 {
            if self.points[i].distance < penetration_max {
                indice_max = i;
                penetration_max = self.points[i].distance;
            }
        }
        let c = &self.points;
        let aire = |a: V3, b: V3| a.cross(b).length2();
        let mut res = [0.0f32; 4];
        if indice_max != 0 {
            res[0] = aire(p.local_a - c[1].local_a, c[3].local_a - c[2].local_a);
        }
        if indice_max != 1 {
            res[1] = aire(p.local_a - c[0].local_a, c[3].local_a - c[2].local_a);
        }
        if indice_max != 2 {
            res[2] = aire(p.local_a - c[0].local_a, c[3].local_a - c[1].local_a);
        }
        if indice_max != 3 {
            res[3] = aire(p.local_a - c[0].local_a, c[2].local_a - c[1].local_a);
        }
        // closestAxis4 : plus grande valeur absolue, la première en cas d'égalité
        let mut meilleur = 0;
        let mut valeur = -GRAND;
        for (i, r) in res.iter().enumerate() {
            if r.abs() > valeur {
                valeur = r.abs();
                meilleur = i;
            }
        }
        meilleur
    }

    /// `addManifoldPoint` : nouveau point (impulsions et durée à zéro).
    fn ajouter_point(&mut self, p: PointContact) {
        let i = if self.nombre == 4 {
            self.indice_a_remplacer(&p)
        } else {
            self.nombre += 1;
            self.nombre - 1
        };
        self.points[i] = p;
    }

    /// `replaceContactPoint` : garde impulsions et durée de vie (`MAINTAIN_PERSISTENCY`).
    fn remplacer_point(&mut self, p: PointContact, i: usize) {
        let ancien = self.points[i];
        self.points[i] = p;
        self.points[i].impulsion = ancien.impulsion;
        self.points[i].impulsion_laterale = ancien.impulsion_laterale;
        self.points[i].duree = ancien.duree;
    }

    /// `removeContactPoint` : le dernier point prend la place du point retiré.
    fn retirer_point(&mut self, i: usize) {
        let dernier = self.nombre - 1;
        if i != dernier {
            self.points[i] = self.points[dernier];
            self.points[dernier].impulsion = 0.0;
            self.points[dernier].impulsion_laterale = 0.0;
            self.points[dernier].duree = 0;
        }
        self.nombre -= 1;
    }

    /// `btManifoldResult::addContactPoint`.
    #[allow(clippy::too_many_arguments)]
    pub fn ajouter_contact(&mut self, ta: &Transform, tb: &Transform, normale_b: V3, point_b: V3, profondeur: f32, frottement: f32, restitution: f32) {
        self.ajouter_contact_triangle(ta, tb, normale_b, point_b, profondeur, frottement, restitution, 0);
    }

    #[allow(clippy::too_many_arguments)]
    fn ajouter_contact_triangle(&mut self, ta: &Transform, tb: &Transform, normale_b: V3, point_b: V3, profondeur: f32, frottement: f32, restitution: f32, triangle: i32) {
        if profondeur > self.seuil_rupture {
            return;
        }
        let point_a = point_b + normale_b * profondeur;
        let mut p = PointContact {
            local_a: ta.inv_applique(point_a),
            local_b: tb.inv_applique(point_b),
            monde_a: point_a,
            monde_b: point_b,
            normale: normale_b,
            distance: profondeur,
            triangle,
            ..Default::default()
        };
        let indice = self.entree_cache(&p);
        p.frottement = frottement.clamp(-10.0, 10.0);
        p.restitution = restitution;
        match indice {
            Some(i) => self.remplacer_point(p, i),
            None => self.ajouter_point(p),
        }
    }

    /// `refreshContactPoints` : recalcule positions et distances, retire les points trop
    /// éloignés (selon la normale ou latéralement).
    pub fn rafraichir(&mut self, ta: &Transform, tb: &Transform) {
        if self.nombre == 0 {
            return;
        }
        for i in (0..self.nombre).rev() {
            let p = &mut self.points[i];
            p.monde_a = ta.applique(p.local_a);
            p.monde_b = tb.applique(p.local_b);
            p.distance = (p.monde_a - p.monde_b).dot(p.normale);
            p.duree += 1;
        }
        let seuil2 = self.seuil_rupture * self.seuil_rupture;
        for i in (0..self.nombre).rev() {
            let p = self.points[i];
            if p.distance > self.seuil_rupture {
                self.retirer_point(i);
            } else {
                let projete = p.monde_a - p.normale * p.distance;
                let ecart = p.monde_b - projete;
                if ecart.dot(ecart) > seuil2 {
                    self.retirer_point(i);
                }
            }
        }
    }
}

/// Les manifolds du châssis, un par objet de la piste au plus, rangés comme le tableau
/// `m_manifoldsPtr` du `btCollisionDispatcher` : un manifold créé va à la fin, un manifold détruit
/// est remplacé par le dernier (`releaseManifold`).
#[derive(Clone, Debug, Default)]
pub struct Contacts {
    par_objet: Vec<Option<Manifold>>,
    /// Indices des objets, dans l'ordre du tableau du répartiteur.
    ordre: Vec<usize>,
}

impl Contacts {
    pub fn nouveau(objets: usize) -> Contacts {
        Contacts { par_objet: vec![None; objets], ordre: Vec::new() }
    }

    /// Détruit tous les manifolds.
    pub fn vider(&mut self) {
        self.par_objet.fill(None);
        self.ordre.clear();
    }

    fn existe(&self, objet: usize) -> bool {
        self.par_objet[objet].is_some()
    }

    fn creer(&mut self, objet: usize, seuil_rupture: f32, seuil_traitement: f32) {
        let mut m = Manifold::nouveau(seuil_rupture, seuil_traitement);
        m.objet = objet;
        self.par_objet[objet] = Some(m);
        self.ordre.push(objet);
    }

    fn detruire(&mut self, objet: usize) {
        if self.par_objet[objet].take().is_none() {
            return;
        }
        if let Some(i) = self.ordre.iter().position(|&o| o == objet) {
            let dernier = self.ordre.len() - 1;
            self.ordre.swap(i, dernier);
            self.ordre.pop();
        }
    }

    /// Manifolds dans l'ordre du répartiteur.
    pub fn iter(&self) -> impl Iterator<Item = &Manifold> {
        self.ordre.iter().filter_map(move |&o| self.par_objet[o].as_ref())
    }

    /// Manifolds dans l'ordre où le solveur les reçoit : `buildIslands` les recopie dans l'ordre
    /// du répartiteur, puis `quickSort(btPersistentManifoldSortPredicate)` les trie par île. Tous
    /// touchent le châssis, donc ont la même clé : le tri rapide de Bullet (non stable) les
    /// permute alors d'une façon fixe, reproduite ici.
    pub fn ordre_solveur(&mut self) -> Vec<&mut Manifold> {
        let mut ordre = self.ordre.clone();
        if ordre.len() > 1 {
            let fin = ordre.len() as isize - 1;
            tri_rapide_cles_egales(&mut ordre, 0, fin);
        }
        let mut cases: Vec<Option<&mut Manifold>> = self.par_objet.iter_mut().map(|m| m.as_mut()).collect();
        ordre.iter().filter_map(|&o| cases[o].take()).collect()
    }
}

/// `btAlignedObjectArray::quickSortInternal` quand le prédicat est toujours faux (clés égales) :
/// seuls les échanges symétriques autour du pivot restent.
fn tri_rapide_cles_egales<T>(a: &mut [T], lo: isize, hi: isize) {
    let (mut i, mut j) = (lo, hi);
    loop {
        if i <= j {
            a.swap(i as usize, j as usize);
            i += 1;
            j -= 1;
        }
        if i > j {
            break;
        }
    }
    if lo < j {
        tri_rapide_cles_egales(a, lo, j);
    }
    if i < hi {
        tri_rapide_cles_egales(a, i, hi);
    }
}

/// Distance (m) au-dessus du plan sous laquelle le plan statique est présent dans le monde. Le jeu
/// n'ajoute le plan y = 0 au monde que près du sol (présent sur la piste plate à y = 0,35, absent
/// sur summer1 et spa à y = 55) ; le seuil exact n'a pas été mesuré.
pub const HAUTEUR_PRESENCE_SOL: f32 = 5.0;

/// Une étape de détection des collisions (`performDiscreteCollisionDetection`) pour le châssis :
/// création et destruction des manifolds selon les boîtes de la phase large, puis contacts de
/// chaque objet.
pub(crate) fn detecter(coque: &Coque, ta: &Transform, piste: &Piste, contacts: &mut Contacts, frottement_coque: f32, seuil_traitement: f32) {
    // phase large : boîte de la coque élargie de gContactBreakingThreshold (updateSingleAabb)
    let (bmin, bmax) = coque.boite(ta);
    let e = v3(SEUIL_RUPTURE_GLOBAL, SEUIL_RUPTURE_GLOBAL, SEUIL_RUPTURE_GLOBAL);
    let (bmin, bmax) = (bmin - e, bmax + e);
    let mut vus = Vec::new();
    for (i, objet) in piste.objets.iter().enumerate() {
        let present = match &objet.forme {
            Forme::Sol { hauteur } => bmin.y <= *hauteur + HAUTEUR_PRESENCE_SOL,
            Forme::Triangles(_) => objet.boite_phase_large(SEUIL_RUPTURE_GLOBAL).is_some_and(|(omin, omax)| boites_se_recoupent(bmin, bmax, omin, omax)),
        };
        if !present {
            contacts.detruire(i);
            continue;
        }
        if !contacts.existe(i) {
            contacts.creer(i, seuil_rupture(coque, objet), seuil_traitement);
        }
        let Some(m) = contacts.par_objet[i].as_mut() else { continue };
        let frottement = frottement_coque * objet.frottement;
        match &objet.forme {
            Forme::Sol { hauteur } => contact_plan(coque, ta, *hauteur, frottement, m),
            Forme::Triangles(maillage) => contact_maillage(coque, ta, objet, maillage, frottement, m, &mut vus),
        }
    }
}

/// `getContactBreakingThreshold` du manifold : le plus petit des deux seuils de forme
/// (`getAngularMotionDisc() × 0,02`), en pratique celui de la coque.
fn seuil_rupture(coque: &Coque, objet: &Objet) -> f32 {
    match &objet.forme {
        Forme::Sol { .. } => coque.seuil_rupture,
        Forme::Triangles(m) => {
            let (min, max) = crate::maths::boite_transformee(m.min, m.max, objet.marge, &Transform::IDENTITE);
            let rayon = (max - min).length() * 0.5;
            let centre = (min + max) * 0.5;
            let seuil = (rayon + centre.length()) * SEUIL_RUPTURE_GLOBAL;
            if seuil < coque.seuil_rupture { seuil } else { coque.seuil_rupture }
        }
    }
}

/// `btConvexConcaveCollisionAlgorithm::processCollision` pour un maillage.
fn contact_maillage(coque: &Coque, ta: &Transform, objet: &Objet, maillage: &Maillage, frottement: f32, m: &mut Manifold, vus: &mut Vec<u32>) {
    let tb = &objet.transform;
    // setTimeStepAndCounters : boîte de la coque dans le repère du maillage, plus la marge du maillage
    let coque_dans_maillage = tb.inverse().compose(ta);
    let (qmin, qmax) = coque.boite(&coque_dans_maillage);
    let e = v3(objet.marge, objet.marge, objet.marge);
    let (qmin, qmax) = (qmin - e, qmax + e);
    candidats(&maillage.grille, &maillage.grands, qmin, qmax, vus);
    // processAllTriangles : ordre des feuilles de la BVH
    vus.sort_unstable_by_key(|&k| maillage.rang[k as usize]);
    for &k in vus.iter() {
        let t = &maillage.triangles[k as usize];
        if triangle_dans_boite(&t.s, qmin, qmax) {
            contact_triangle_indice(coque, ta, tb, &t.s, objet.marge, frottement, m, k as i32);
        }
    }
    m.rafraichir(ta, tb);
}

/// Coque contre le plan y = hauteur (normale +y), transform du plan = identité.
pub fn contact_plan(coque: &Coque, ta: &Transform, hauteur: f32, frottement: f32, m: &mut Manifold) {
    let normale = v3(0.0, 1.0, 0.0);
    // planeInConvex = inverse(ta) * identité : base = transposée de la base du châssis
    let plan_dans_coque = ta.inverse().compose(&Transform::IDENTITE);
    let sommet = coque.appui_avec_marge(plan_dans_coque.base.mul_v(-normale));
    let coque_dans_plan = Transform::IDENTITE.inverse().compose(ta);
    let dans_plan = coque_dans_plan.applique(sommet);
    let distance = normale.dot(dans_plan) - hauteur;
    let projete = dans_plan - normale * distance;
    let monde = Transform::IDENTITE.applique(projete);
    if distance < m.seuil_rupture {
        let n = Transform::IDENTITE.base.mul_v(normale);
        m.ajouter_contact(ta, &Transform::IDENTITE, n, monde, distance, frottement, 0.0);
    }
    m.rafraichir(ta, &Transform::IDENTITE);
}

/// `TestTriangleAgainstAabb2`.
pub fn triangle_dans_boite(s: &[V3; 3], min: V3, max: V3) -> bool {
    let mn = |i: usize| s[0].get(i).min(s[1].get(i)).min(s[2].get(i));
    let mx = |i: usize| s[0].get(i).max(s[1].get(i)).max(s[2].get(i));
    !(mn(0) > max.x || mx(0) < min.x || mn(2) > max.z || mx(2) < min.z || mn(1) > max.y || mx(1) < min.y)
}

/// Coque contre un triangle donné en repère monde (marge `marge_b`) : ajoute au plus un point au
/// manifold.
pub fn contact_triangle(coque: &Coque, ta: &Transform, s: &[V3; 3], marge_b: f32, frottement: f32, m: &mut Manifold) {
    contact_triangle_indice(coque, ta, &Transform::IDENTITE, s, marge_b, frottement, m, 0);
}

/// `btConvexConvexAlgorithm::processCollision` pour (coque, triangle du maillage de transform `tb`).
#[allow(clippy::too_many_arguments)]
fn contact_triangle_indice(coque: &Coque, ta: &Transform, tb: &Transform, s: &[V3; 3], marge_b: f32, frottement: f32, m: &mut Manifold, indice: i32) {
    let marge_a = coque.marge;
    let distance_max = marge_a + marge_b + m.seuil_rupture;
    if let Some((normale, point_b, distance)) = plus_proches(coque, ta, tb, s, marge_b, distance_max * distance_max) {
        m.ajouter_contact_triangle(ta, tb, normale, point_b, distance, frottement, 0.0, indice);
    }
}

const ERREUR_REL2: f32 = 1.0e-6;

/// Appui d'un triangle sans marge (`btTriangleShape::localGetSupportingVertexWithoutMargin`).
fn appui_triangle(s: &[V3; 3], dir: V3) -> V3 {
    let d = v3(dir.dot(s[0]), dir.dot(s[1]), dir.dot(s[2]));
    s[d.axe_max()]
}

/// `btConvexInternalShape::localGetSupportingVertex` : appui sans marge selon `dir`, plus la marge
/// selon `dir` normalisée.
fn appui_marge_virtuel(appui: V3, dir: V3, marge: f32) -> V3 {
    if marge == 0.0 {
        return appui;
    }
    let mut n = dir;
    if n.length2() < EPSILON * EPSILON {
        n = v3(-1.0, -1.0, -1.0);
    }
    appui + n.normalise() * marge
}

/// `btConvexInternalShape::getAabbSlow` du triangle (`btTriangleShape::getAabb`).
fn boite_triangle(s: &[V3; 3], marge: f32, t: &Transform) -> (V3, V3) {
    let mut min = V3::ZERO;
    let mut max = V3::ZERO;
    for i in 0..3 {
        let mut vec = V3::ZERO;
        vec.set(i, 1.0);
        let d = t.base.v_mul(vec);
        let sv = appui_marge_virtuel(appui_triangle(s, d), d, marge);
        max.set(i, t.applique(sv).get(i) + marge);
        vec.set(i, -1.0);
        let d = t.base.v_mul(vec);
        let sv = appui_marge_virtuel(appui_triangle(s, d), d, marge);
        min.set(i, t.applique(sv).get(i) - marge);
    }
    (min, max)
}

/// `btGjkPairDetector::getClosestPointsNonVirtual` pour (coque de transform `ta`, triangle local
/// du maillage de transform `tb`). Renvoie (normale sur B, point sur B, distance) si le contact
/// est à retenir.
fn plus_proches(coque: &Coque, ta: &Transform, tb: &Transform, s: &[V3; 3], marge_b: f32, distance_max2: f32) -> Option<(V3, V3, f32)> {
    let decalage = (ta.origine + tb.origine) * 0.5;
    let mut la = *ta;
    la.origine -= decalage;
    let mut lb = *tb;
    lb.origine -= decalage;
    let marge_a = coque.marge;
    let marge = marge_a + marge_b;

    let mut axe = v3(0.0, 1.0, 0.0);
    let mut distance = 0.0f32;
    let mut normale = V3::ZERO;
    let mut point_a = V3::ZERO;
    let mut point_b = V3::ZERO;
    let mut valide = false;
    let mut verifier_simplexe = false;
    let mut degenere = 0;
    let mut carre = GRAND;
    let mut simplexe = Simplexe::nouveau();
    let mut iterations = 0;
    loop {
        let sep_a = ta.base.v_mul(-axe);
        let sep_b = tb.base.v_mul(axe);
        let p_a = coque.appui_sans_marge(sep_a);
        let q_b = appui_triangle(s, sep_b);
        let p_monde = la.applique(p_a);
        let q_monde = lb.applique(q_b);
        let w = p_monde - q_monde;
        let delta = axe.dot(w);
        if delta > 0.0 && delta * delta > carre * distance_max2 {
            degenere = 10;
            verifier_simplexe = true;
            break;
        }
        if simplexe.contient(w) {
            degenere = 1;
            verifier_simplexe = true;
            break;
        }
        let f0 = carre - delta;
        let f1 = carre * ERREUR_REL2;
        if f0 <= f1 {
            degenere = if f0 <= 0.0 { 2 } else { 11 };
            verifier_simplexe = true;
            break;
        }
        simplexe.ajouter(w, p_monde, q_monde);
        let (ok, nouvel_axe) = simplexe.plus_proche();
        if !ok {
            degenere = 3;
            verifier_simplexe = true;
            break;
        }
        if nouvel_axe.length2() < ERREUR_REL2 {
            axe = nouvel_axe;
            degenere = 6;
            verifier_simplexe = true;
            break;
        }
        let precedent = carre;
        carre = nouvel_axe.length2();
        if precedent - carre <= EPSILON * precedent {
            verifier_simplexe = true;
            degenere = 12;
            break;
        }
        axe = nouvel_axe;
        let depasse = iterations > 1000;
        iterations += 1;
        if depasse {
            break;
        }
        if simplexe.plein() {
            degenere = 13;
            break;
        }
    }
    if verifier_simplexe {
        let (pa, pb) = simplexe.points();
        point_a = pa;
        point_b = pb;
        normale = axe;
        let l2 = axe.length2();
        if l2 > EPSILON * EPSILON {
            let rlen = 1.0 / l2.sqrt();
            normale *= rlen;
            let sq = carre.sqrt();
            point_a -= axe * (marge_a / sq);
            point_b += axe * (marge_b / sq);
            distance = (1.0 / rlen) - marge;
            valide = true;
        }
    }
    // `(distance + margin) < 0.01` : comparaison d'un float avec un double en C++
    let cas_degenere = degenere != 0 && f64::from(distance + marge) < 0.01;
    if !valide || cas_degenere {
        // calcPenDepth : m_cachedSeparatingAxis remis à zéro, puis rempli par la normale d'EPA
        let mut axe_pen = V3::ZERO;
        let resultat = profondeur(coque, &la, s, &lb, marge_b, &mut axe_pen);
        match resultat {
            Some((tpa, tpb, true)) => {
                let mut n = tpb - tpa;
                let mut l2 = n.length2();
                if l2 <= EPSILON * EPSILON {
                    n = axe_pen;
                    l2 = axe_pen.length2();
                }
                if l2 > EPSILON * EPSILON {
                    n *= 1.0 / l2.sqrt();
                    let d2 = -(tpa - tpb).length();
                    if !valide || d2 < distance {
                        distance = d2;
                        point_a = tpa;
                        point_b = tpb;
                        normale = n;
                        valide = true;
                    }
                }
            }
            Some((tpa, tpb, false)) => {
                if axe_pen.length2() > 0.0 {
                    let d2 = (tpa - tpb).length() - marge;
                    if !valide || d2 < distance {
                        distance = d2;
                        point_a = tpa - axe_pen * marge_a;
                        point_b = tpb + axe_pen * marge_b;
                        normale = axe_pen.normalise();
                        valide = true;
                    }
                }
            }
            None => {}
        }
    }
    let _ = point_a;
    if valide && (distance < 0.0 || distance * distance < distance_max2) {
        // m_fixContactNormalDirection : la normale va de B vers A
        let (amin, amax) = coque.boite(&la);
        let pos_a = (amax + amin) * 0.5;
        let (bmin, bmax) = boite_triangle(s, marge_b, &lb);
        let pos_b = (bmin + bmax) * 0.5;
        if (pos_a - pos_b).dot(normale) < 0.0 {
            normale *= -1.0;
        }
        return Some((normale, point_b + decalage, distance));
    }
    None
}

/// `btGjkEpaPenetrationDepthSolver::calcPenDepth` : `Some((témoin A, témoin B, vrai))` si EPA a
/// trouvé une pénétration, `Some((…, faux))` si seul le GJK de distance a réussi, `None` sinon.
/// `axe` reçoit la normale du résultat (`v`).
#[cfg(not(feature = "penetration-sat"))]
fn profondeur(coque: &Coque, la: &Transform, s: &[V3; 3], lb: &Transform, marge_b: f32, axe: &mut V3) -> Option<(V3, V3, bool)> {
    let devine = lb.origine - la.origine;
    if let Some(r) = gjk_epa::penetration(coque, la, s, marge_b, lb, devine) {
        *axe = r.normale;
        return Some((r.temoins[0], r.temoins[1], true));
    }
    if let Some(r) = gjk_epa::distance(coque, la, s, marge_b, lb, devine) {
        *axe = r.normale;
        return Some((r.temoins[0], r.temoins[1], false));
    }
    None
}

/// Variante de comparaison : pénétration par axes séparateurs (faces de la coque, normale du
/// triangle, produits d'arêtes). Même profondeur minimale qu'EPA, point témoin différent.
#[cfg(feature = "penetration-sat")]
fn profondeur(coque: &Coque, la: &Transform, s: &[V3; 3], lb: &Transform, marge_b: f32, axe: &mut V3) -> Option<(V3, V3, bool)> {
    let tri = [lb.applique(s[0]), lb.applique(s[1]), lb.applique(s[2])];
    let points_a: Vec<V3> = coque.points.iter().map(|p| la.applique(*p)).collect();
    let marge = coque.marge + marge_b;
    let mut axes: Vec<V3> = Vec::with_capacity(4 + coque.normales.len() + 3 * coque.aretes.len());
    axes.push((tri[1] - tri[0]).cross(tri[2] - tri[0]));
    for n in &coque.normales {
        axes.push(la.base.mul_v(*n));
    }
    let aretes_tri = [tri[1] - tri[0], tri[2] - tri[1], tri[0] - tri[2]];
    for e in &coque.aretes {
        let e = la.base.mul_v(*e);
        for f in &aretes_tri {
            axes.push(e.cross(*f));
        }
    }
    let intervalle = |points: &[V3], n: V3| {
        let mut a = f32::MAX;
        let mut b = f32::MIN;
        for p in points {
            let d = p.dot(n);
            a = a.min(d);
            b = b.max(d);
        }
        (a, b)
    };
    let mut meilleur: Option<(f32, V3)> = None;
    for a in axes {
        let l2 = a.length2();
        if l2 < 1e-12 {
            continue;
        }
        let n = a * (1.0 / l2.sqrt());
        let (amin, amax) = intervalle(&points_a, n);
        let (bmin, bmax) = intervalle(&tri, n);
        for (rec, dir) in [(bmax - amin, n), (amax - bmin, -n)] {
            let p = rec + marge;
            if p <= 0.0 {
                return None;
            }
            if meilleur.is_none_or(|(m, _)| p < m) {
                meilleur = Some((p, dir));
            }
        }
    }
    let (prof, n) = meilleur?;
    let mut pa = points_a[0];
    let mut mini = f32::MAX;
    for p in &points_a {
        let d = p.dot(n);
        if d < mini {
            mini = d;
            pa = *p;
        }
    }
    let pa = pa - n * coque.marge;
    let pb = pa + n * prof;
    *axe = n;
    Some((pa, pb, true))
}

/// `btVoronoiSimplexSolver` (seuil d'égalité des sommets 1e-4, tétraèdres dégénérés détectés).
struct Simplexe {
    w: [V3; 4],
    p: [V3; 4],
    q: [V3; 4],
    n: usize,
    dernier_w: V3,
    a_recalculer: bool,
    valide: bool,
    p1: V3,
    p2: V3,
    v: V3,
}

#[derive(Clone, Copy, Default)]
struct Barycentre {
    utilises: [bool; 4],
    coords: [f32; 4],
    degenere: bool,
    point: V3,
}

impl Barycentre {
    fn valide(&self) -> bool {
        self.coords.iter().all(|c| *c >= 0.0)
    }
    fn coords(&mut self, a: f32, b: f32, c: f32, d: f32) {
        self.coords = [a, b, c, d];
    }
}

const SEUIL_EGALITE: f32 = 0.0001;

impl Simplexe {
    fn nouveau() -> Simplexe {
        Simplexe {
            w: [V3::ZERO; 4],
            p: [V3::ZERO; 4],
            q: [V3::ZERO; 4],
            n: 0,
            dernier_w: v3(GRAND, GRAND, GRAND),
            a_recalculer: true,
            valide: false,
            p1: V3::ZERO,
            p2: V3::ZERO,
            v: V3::ZERO,
        }
    }

    fn plein(&self) -> bool {
        self.n == 4
    }

    fn ajouter(&mut self, w: V3, p: V3, q: V3) {
        self.dernier_w = w;
        self.a_recalculer = true;
        self.w[self.n] = w;
        self.p[self.n] = p;
        self.q[self.n] = q;
        self.n += 1;
    }

    fn contient(&self, w: V3) -> bool {
        let mut trouve = false;
        for i in 0..self.n {
            let d = w - self.w[i];
            if d.length2() <= SEUIL_EGALITE {
                trouve = true;
            }
        }
        if w == self.dernier_w {
            return true;
        }
        trouve
    }

    fn retirer(&mut self, i: usize) {
        self.n -= 1;
        self.w[i] = self.w[self.n];
        self.p[i] = self.p[self.n];
        self.q[i] = self.q[self.n];
    }

    fn reduire(&mut self, u: [bool; 4]) {
        if self.n >= 4 && !u[3] {
            self.retirer(3);
        }
        if self.n >= 3 && !u[2] {
            self.retirer(2);
        }
        if self.n >= 2 && !u[1] {
            self.retirer(1);
        }
        if self.n >= 1 && !u[0] {
            self.retirer(0);
        }
    }

    fn mettre_a_jour(&mut self) -> bool {
        if self.a_recalculer {
            self.a_recalculer = false;
            match self.n {
                0 => self.valide = false,
                1 => {
                    self.p1 = self.p[0];
                    self.p2 = self.q[0];
                    self.v = self.p1 - self.p2;
                    self.valide = true;
                }
                2 => {
                    let de = self.w[0];
                    let a = self.w[1];
                    let diff = V3::ZERO - de;
                    let v = a - de;
                    let mut t = v.dot(diff);
                    let mut u = [false; 4];
                    if t > 0.0 {
                        let vv = v.dot(v);
                        if t < vv {
                            t /= vv;
                            u[0] = true;
                            u[1] = true;
                        } else {
                            t = 1.0;
                            u[1] = true;
                        }
                    } else {
                        t = 0.0;
                        u[0] = true;
                    }
                    let coords = [1.0 - t, t, 0.0, 0.0];
                    self.p1 = self.p[0] + (self.p[1] - self.p[0]) * t;
                    self.p2 = self.q[0] + (self.q[1] - self.q[0]) * t;
                    self.v = self.p1 - self.p2;
                    self.reduire(u);
                    self.valide = coords.iter().all(|c| *c >= 0.0);
                }
                3 => {
                    let mut b = Barycentre::default();
                    point_triangle(V3::ZERO, self.w[0], self.w[1], self.w[2], &mut b);
                    let c = b.coords;
                    self.p1 = self.p[0] * c[0] + self.p[1] * c[1] + self.p[2] * c[2];
                    self.p2 = self.q[0] * c[0] + self.q[1] * c[1] + self.q[2] * c[2];
                    self.v = self.p1 - self.p2;
                    self.reduire(b.utilises);
                    self.valide = b.valide();
                }
                4 => {
                    let mut b = Barycentre::default();
                    let separe = point_tetraedre(V3::ZERO, self.w[0], self.w[1], self.w[2], self.w[3], &mut b);
                    if separe {
                        let c = b.coords;
                        self.p1 = self.p[0] * c[0] + self.p[1] * c[1] + self.p[2] * c[2] + self.p[3] * c[3];
                        self.p2 = self.q[0] * c[0] + self.q[1] * c[1] + self.q[2] * c[2] + self.q[3] * c[3];
                        self.v = self.p1 - self.p2;
                        self.reduire(b.utilises);
                        self.valide = b.valide();
                    } else if b.degenere {
                        self.valide = false;
                    } else {
                        self.valide = true;
                        self.v = V3::ZERO;
                    }
                }
                _ => self.valide = false,
            }
        }
        self.valide
    }

    fn plus_proche(&mut self) -> (bool, V3) {
        let ok = self.mettre_a_jour();
        (ok, self.v)
    }

    fn points(&mut self) -> (V3, V3) {
        self.mettre_a_jour();
        (self.p1, self.p2)
    }
}

/// `closestPtPointTriangle` (Ericson).
fn point_triangle(p: V3, a: V3, b: V3, c: V3, r: &mut Barycentre) {
    r.utilises = [false; 4];
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        r.point = a;
        r.utilises[0] = true;
        r.coords(1.0, 0.0, 0.0, 0.0);
        return;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        r.point = b;
        r.utilises[1] = true;
        r.coords(0.0, 1.0, 0.0, 0.0);
        return;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        r.point = a + ab * v;
        r.utilises[0] = true;
        r.utilises[1] = true;
        r.coords(1.0 - v, v, 0.0, 0.0);
        return;
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        r.point = c;
        r.utilises[2] = true;
        r.coords(0.0, 0.0, 1.0, 0.0);
        return;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        r.point = a + ac * w;
        r.utilises[0] = true;
        r.utilises[2] = true;
        r.coords(1.0 - w, 0.0, w, 0.0);
        return;
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        r.point = b + (c - b) * w;
        r.utilises[1] = true;
        r.utilises[2] = true;
        r.coords(0.0, 1.0 - w, w, 0.0);
        return;
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    r.point = a + ab * v + ac * w;
    r.utilises[0] = true;
    r.utilises[1] = true;
    r.utilises[2] = true;
    r.coords(1.0 - v - w, v, w, 0.0);
}

/// `pointOutsideOfPlane` : 1 dehors, 0 dedans, −1 dégénéré.
fn hors_du_plan(p: V3, a: V3, b: V3, c: V3, d: V3) -> i32 {
    let normale = (b - a).cross(c - a);
    let signe_p = (p - a).dot(normale);
    let signe_d = (d - a).dot(normale);
    if signe_d * signe_d < 1e-4 * 1e-4 {
        return -1;
    }
    (signe_p * signe_d < 0.0) as i32
}

/// `closestPtPointTetrahedron`.
fn point_tetraedre(p: V3, a: V3, b: V3, c: V3, d: V3, r: &mut Barycentre) -> bool {
    r.point = p;
    r.utilises = [true; 4];
    let abc = hors_du_plan(p, a, b, c, d);
    let acd = hors_du_plan(p, a, c, d, b);
    let adb = hors_du_plan(p, a, d, b, c);
    let bdc = hors_du_plan(p, b, d, c, a);
    if abc < 0 || acd < 0 || adb < 0 || bdc < 0 {
        r.degenere = true;
        return false;
    }
    if abc == 0 && acd == 0 && adb == 0 && bdc == 0 {
        return false;
    }
    let mut meilleur = f32::MAX;
    let mut t = Barycentre::default();
    let mut essai = |r: &mut Barycentre, x: V3, y: V3, z: V3, places: [usize; 3]| {
        point_triangle(p, x, y, z, &mut t);
        let q = t.point;
        let d2 = (q - p).dot(q - p);
        if d2 < meilleur {
            meilleur = d2;
            r.point = q;
            r.utilises = [false; 4];
            r.coords = [0.0; 4];
            for k in 0..3 {
                r.utilises[places[k]] = t.utilises[k];
                r.coords[places[k]] = t.coords[k];
            }
        }
    };
    if abc != 0 {
        essai(r, a, b, c, [0, 1, 2]);
    }
    if acd != 0 {
        essai(r, a, c, d, [0, 2, 3]);
    }
    if adb != 0 {
        essai(r, a, d, b, [0, 3, 1]);
    }
    if bdc != 0 {
        essai(r, b, d, c, [1, 3, 2]);
    }
    true
}

/// GJK et EPA de `btGjkEpa2.cpp` (Bullet 2.82), entre la coque (forme 0) et un triangle (forme 1).
/// Les pointeurs du C++ deviennent des indices ; l'ordre des opérations est conservé.
#[cfg(not(feature = "penetration-sat"))]
mod gjk_epa {
    use super::{Coque, Transform, V3, appui_triangle, v3};
    use crate::maths::Mat3;
    use crate::maths::EPSILON;

    const GJK_MAX_ITERATIONS: u32 = 128;
    const GJK_ACCURARY: f32 = 0.0001;
    const GJK_MIN_DISTANCE: f32 = 0.0001;
    const GJK_DUPLICATED_EPS: f32 = 0.0001;
    const GJK_SIMPLEX2_EPS: f32 = 0.0;
    const GJK_SIMPLEX3_EPS: f32 = 0.0;
    const GJK_SIMPLEX4_EPS: f32 = 0.0;
    const EPA_MAX_VERTICES: usize = 64;
    const EPA_MAX_FACES: usize = EPA_MAX_VERTICES * 2;
    const EPA_MAX_ITERATIONS: u32 = 255;
    const EPA_ACCURACY: f32 = 0.0001;
    const EPA_PLANE_EPS: f32 = 0.00001;
    /// Pointeur nul.
    const NUL: usize = usize::MAX;

    /// `btGjkEpaSolver2::sResults` (utile ici).
    pub struct Resultat {
        pub temoins: [V3; 2],
        pub normale: V3,
    }

    /// `MinkowskiDiff`.
    struct Minkowski<'a> {
        coque: &'a Coque,
        tri: &'a [V3; 3],
        marge_tri: f32,
        vers1: Mat3,
        vers0: Transform,
        marges: bool,
    }

    /// `btConvexShape::localGetSupportVertexNonVirtual` : direction normalisée d'abord.
    fn appui_avec_marge(appui: impl Fn(V3) -> V3, dir: V3, marge: f32) -> V3 {
        let mut n = dir;
        if n.length2() < EPSILON * EPSILON {
            n = v3(-1.0, -1.0, -1.0);
        }
        let n = n.normalise();
        appui(n) + n * marge
    }

    impl Minkowski<'_> {
        fn appui0(&self, d: V3) -> V3 {
            if self.marges { appui_avec_marge(|n| self.coque.appui_sans_marge(n), d, self.coque.marge) } else { self.coque.appui_sans_marge(d) }
        }
        fn appui1(&self, d: V3) -> V3 {
            let dl = self.vers1.mul_v(d);
            let p = if self.marges { appui_avec_marge(|n| appui_triangle(self.tri, n), dl, self.marge_tri) } else { appui_triangle(self.tri, dl) };
            self.vers0.applique(p)
        }
        fn appui(&self, d: V3) -> V3 {
            self.appui0(d) - self.appui1(-d)
        }
        fn appui_indice(&self, d: V3, i: usize) -> V3 {
            if i != 0 { self.appui1(d) } else { self.appui0(d) }
        }
    }

    #[derive(Clone, Copy, Default)]
    struct Sv {
        d: V3,
        w: V3,
    }

    #[derive(Clone, Copy, Default)]
    struct SimplexeEpa {
        c: [usize; 4],
        p: [f32; 4],
        rang: usize,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum StatutGjk {
        Valide,
        Dedans,
        Echec,
    }

    /// `GJK` ; `sv[0..4]` = `m_store`, `sv[4..]` = sommets d'EPA (`m_sv_store`).
    struct Gjk<'a> {
        forme: Minkowski<'a>,
        rayon: V3,
        simplexes: [SimplexeEpa; 2],
        sv: [Sv; 4 + EPA_MAX_VERTICES],
        libres: [usize; 4],
        nlibres: usize,
        courant: usize,
    }

    impl<'a> Gjk<'a> {
        fn nouveau(forme: Minkowski<'a>) -> Gjk<'a> {
            Gjk {
                forme,
                rayon: V3::ZERO,
                simplexes: [SimplexeEpa::default(); 2],
                sv: [Sv::default(); 4 + EPA_MAX_VERTICES],
                libres: [0; 4],
                nlibres: 0,
                courant: 0,
            }
        }

        fn support(&mut self, d: V3, i: usize) {
            let dn = d * (1.0 / d.length());
            self.sv[i].d = dn;
            self.sv[i].w = self.forme.appui(dn);
        }

        fn retirer_sommet(&mut self, s: usize) {
            self.simplexes[s].rang -= 1;
            let r = self.simplexes[s].rang;
            self.libres[self.nlibres] = self.simplexes[s].c[r];
            self.nlibres += 1;
        }

        fn ajouter_sommet(&mut self, s: usize, v: V3) {
            let r = self.simplexes[s].rang;
            self.simplexes[s].p[r] = 0.0;
            self.nlibres -= 1;
            let c = self.libres[self.nlibres];
            self.simplexes[s].c[r] = c;
            self.support(v, c);
            self.simplexes[s].rang += 1;
        }

        fn evaluer(&mut self, devine: V3) -> StatutGjk {
            let mut iterations = 0u32;
            let mut carre;
            let mut alpha = 0.0f32;
                        let mut cdernier = 0usize;
            self.libres = [0, 1, 2, 3];
            self.nlibres = 4;
            self.courant = 0;
            let mut statut = StatutGjk::Valide;
            self.simplexes[0].rang = 0;
            self.rayon = devine;
            let sqrl = self.rayon.length2();
            self.ajouter_sommet(0, if sqrl > 0.0 { -self.rayon } else { v3(1.0, 0.0, 0.0) });
            self.simplexes[0].p[0] = 1.0;
            self.rayon = self.sv[self.simplexes[0].c[0]].w;
            carre = sqrl;
            let mut dernier_w = [self.rayon; 4];
            loop {
                let suivant = 1 - self.courant;
                let cs = self.courant;
                let rl = self.rayon.length();
                if rl < GJK_MIN_DISTANCE {
                    statut = StatutGjk::Dedans;
                    break;
                }
                self.ajouter_sommet(cs, -self.rayon);
                let w = self.sv[self.simplexes[cs].c[self.simplexes[cs].rang - 1]].w;
                let mut trouve = false;
                for dw in &dernier_w {
                    if (w - *dw).length2() < GJK_DUPLICATED_EPS {
                        trouve = true;
                        break;
                    }
                }
                if trouve {
                    self.retirer_sommet(self.courant);
                    break;
                }
                cdernier = (cdernier + 1) & 3;
                dernier_w[cdernier] = w;
                let omega = self.rayon.dot(w) / rl;
                alpha = if omega > alpha { omega } else { alpha };
                if (rl - alpha) - (GJK_ACCURARY * rl) <= 0.0 {
                    self.retirer_sommet(self.courant);
                    break;
                }
                let mut poids = [0.0f32; 4];
                let mut masque = 0u32;
                let s = self.simplexes[cs];
                let wv = |k: usize| self.sv[s.c[k]].w;
                match s.rang {
                    2 => carre = projeter2(wv(0), wv(1), &mut poids, &mut masque),
                    3 => carre = projeter3(wv(0), wv(1), wv(2), &mut poids, &mut masque),
                    4 => carre = projeter4(wv(0), wv(1), wv(2), wv(3), &mut poids, &mut masque),
                    _ => {}
                }
                if carre >= 0.0 {
                    self.simplexes[suivant].rang = 0;
                    self.rayon = V3::ZERO;
                    self.courant = suivant;
                    for i in 0..s.rang {
                        if masque & (1 << i) != 0 {
                            let r = self.simplexes[suivant].rang;
                            self.simplexes[suivant].c[r] = s.c[i];
                            self.simplexes[suivant].p[r] = poids[i];
                            self.simplexes[suivant].rang += 1;
                            self.rayon += self.sv[s.c[i]].w * poids[i];
                        } else {
                            self.libres[self.nlibres] = s.c[i];
                            self.nlibres += 1;
                        }
                    }
                    if masque == 15 {
                        statut = StatutGjk::Dedans;
                    }
                } else {
                    self.retirer_sommet(self.courant);
                    break;
                }
                iterations += 1;
                if iterations >= GJK_MAX_ITERATIONS {
                    statut = StatutGjk::Echec;
                }
                if statut != StatutGjk::Valide {
                    break;
                }
            }
            statut
        }

        /// `EncloseOrigin` sur le simplexe courant.
        fn entourer_origine(&mut self) -> bool {
            let s = self.courant;
            match self.simplexes[s].rang {
                1 => {
                    for i in 0..3 {
                        let mut axe = V3::ZERO;
                        axe.set(i, 1.0);
                        self.ajouter_sommet(s, axe);
                        if self.entourer_origine() {
                            return true;
                        }
                        self.retirer_sommet(s);
                        self.ajouter_sommet(s, -axe);
                        if self.entourer_origine() {
                            return true;
                        }
                        self.retirer_sommet(s);
                    }
                }
                2 => {
                    let c = self.simplexes[s].c;
                    let d = self.sv[c[1]].w - self.sv[c[0]].w;
                    for i in 0..3 {
                        let mut axe = V3::ZERO;
                        axe.set(i, 1.0);
                        let p = d.cross(axe);
                        if p.length2() > 0.0 {
                            self.ajouter_sommet(s, p);
                            if self.entourer_origine() {
                                return true;
                            }
                            self.retirer_sommet(s);
                            self.ajouter_sommet(s, -p);
                            if self.entourer_origine() {
                                return true;
                            }
                            self.retirer_sommet(s);
                        }
                    }
                }
                3 => {
                    let c = self.simplexes[s].c;
                    let n = (self.sv[c[1]].w - self.sv[c[0]].w).cross(self.sv[c[2]].w - self.sv[c[0]].w);
                    if n.length2() > 0.0 {
                        self.ajouter_sommet(s, n);
                        if self.entourer_origine() {
                            return true;
                        }
                        self.retirer_sommet(s);
                        self.ajouter_sommet(s, -n);
                        if self.entourer_origine() {
                            return true;
                        }
                        self.retirer_sommet(s);
                    }
                }
                4 => {
                    let c = self.simplexes[s].c;
                    let w = |k: usize| self.sv[c[k]].w;
                    if det(w(0) - w(3), w(1) - w(3), w(2) - w(3)).abs() > 0.0 {
                        return true;
                    }
                }
                _ => {}
            }
            false
        }
    }

    fn det(a: V3, b: V3, c: V3) -> f32 {
        a.y * b.z * c.x + a.z * b.x * c.y - a.x * b.z * c.y - a.y * b.x * c.z + a.x * b.y * c.z - a.z * b.y * c.x
    }

    fn projeter2(a: V3, b: V3, w: &mut [f32], m: &mut u32) -> f32 {
        let d = b - a;
        let l = d.length2();
        if l > GJK_SIMPLEX2_EPS {
            let t = if l > 0.0 { -a.dot(d) / l } else { 0.0 };
            if t >= 1.0 {
                w[0] = 0.0;
                w[1] = 1.0;
                *m = 2;
                return b.length2();
            } else if t <= 0.0 {
                w[0] = 1.0;
                w[1] = 0.0;
                *m = 1;
                return a.length2();
            } else {
                w[1] = t;
                w[0] = 1.0 - t;
                *m = 3;
                return (a + d * t).length2();
            }
        }
        -1.0
    }

    fn projeter3(a: V3, b: V3, c: V3, w: &mut [f32], m: &mut u32) -> f32 {
        const IMD3: [usize; 3] = [1, 2, 0];
        let vt = [a, b, c];
        let dl = [a - b, b - c, c - a];
        let n = dl[0].cross(dl[1]);
        let l = n.length2();
        if l > GJK_SIMPLEX3_EPS {
            let mut mindist = -1.0f32;
            let mut subw = [0.0f32; 2];
            let mut subm = 0u32;
            for i in 0..3 {
                if vt[i].dot(dl[i].cross(n)) > 0.0 {
                    let j = IMD3[i];
                    let subd = projeter2(vt[i], vt[j], &mut subw, &mut subm);
                    if mindist < 0.0 || subd < mindist {
                        mindist = subd;
                        *m = (if subm & 1 != 0 { 1 << i } else { 0 }) + (if subm & 2 != 0 { 1 << j } else { 0 });
                        w[i] = subw[0];
                        w[j] = subw[1];
                        w[IMD3[j]] = 0.0;
                    }
                }
            }
            if mindist < 0.0 {
                let d = a.dot(n);
                let s = l.sqrt();
                let p = n * (d / l);
                mindist = p.length2();
                *m = 7;
                w[0] = (dl[1].cross(b - p)).length() / s;
                w[1] = (dl[2].cross(c - p)).length() / s;
                w[2] = 1.0 - (w[0] + w[1]);
            }
            return mindist;
        }
        -1.0
    }

    fn projeter4(a: V3, b: V3, c: V3, d: V3, w: &mut [f32], m: &mut u32) -> f32 {
        const IMD3: [usize; 3] = [1, 2, 0];
        let vt = [a, b, c, d];
        let dl = [a - d, b - d, c - d];
        let vl = det(dl[0], dl[1], dl[2]);
        let ng = (vl * a.dot((b - c).cross(a - b))) <= 0.0;
        if ng && vl.abs() > GJK_SIMPLEX4_EPS {
            let mut mindist = -1.0f32;
            let mut subw = [0.0f32; 3];
            let mut subm = 0u32;
            for i in 0..3 {
                let j = IMD3[i];
                let s = vl * d.dot(dl[i].cross(dl[j]));
                if s > 0.0 {
                    let subd = projeter3(vt[i], vt[j], d, &mut subw, &mut subm);
                    if mindist < 0.0 || subd < mindist {
                        mindist = subd;
                        *m = (if subm & 1 != 0 { 1 << i } else { 0 }) + (if subm & 2 != 0 { 1 << j } else { 0 }) + (if subm & 4 != 0 { 8 } else { 0 });
                        w[i] = subw[0];
                        w[j] = subw[1];
                        w[IMD3[j]] = 0.0;
                        w[3] = subw[2];
                    }
                }
            }
            if mindist < 0.0 {
                mindist = 0.0;
                *m = 15;
                w[0] = det(c, b, d) / vl;
                w[1] = det(a, c, d) / vl;
                w[2] = det(b, a, d) / vl;
                w[3] = 1.0 - (w[0] + w[1] + w[2]);
            }
            return mindist;
        }
        -1.0
    }

    /// `sFace`.
    #[derive(Clone, Copy)]
    struct Face {
        n: V3,
        d: f32,
        c: [usize; 3],
        f: [usize; 3],
        l: [usize; 2],
        e: [u8; 3],
        passe: u8,
    }

    impl Default for Face {
        fn default() -> Face {
            Face { n: V3::ZERO, d: 0.0, c: [NUL; 3], f: [NUL; 3], l: [NUL; 2], e: [0; 3], passe: 0 }
        }
    }

    #[derive(Clone, Copy)]
    struct Liste {
        racine: usize,
        nombre: u32,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum StatutEpa {
        Valide,
        Degenere,
        NonConvexe,
        EnveloppeInvalide,
        PlusDeFaces,
        PlusDeSommets,
        PrecisionAtteinte,
        Repli,
    }

    struct Horizon {
        cf: usize,
        ff: usize,
        nf: u32,
    }

    /// `EPA`.
    struct Epa {
        statut: StatutEpa,
        resultat: SimplexeEpa,
        normale: V3,
        profondeur: f32,
        faces: Vec<Face>,
        prochain_sv: usize,
        enveloppe: Liste,
        reserve: Liste,
    }

    impl Epa {
        fn nouveau() -> Epa {
            let mut e = Epa {
                statut: StatutEpa::Valide,
                resultat: SimplexeEpa::default(),
                normale: V3::ZERO,
                profondeur: 0.0,
                faces: vec![Face::default(); EPA_MAX_FACES],
                prochain_sv: 0,
                enveloppe: Liste { racine: NUL, nombre: 0 },
                reserve: Liste { racine: NUL, nombre: 0 },
            };
            for i in 0..EPA_MAX_FACES {
                e.ajouter_reserve(EPA_MAX_FACES - i - 1);
            }
            e
        }

        fn lier(&mut self, fa: usize, ea: usize, fb: usize, eb: usize) {
            self.faces[fa].e[ea] = eb as u8;
            self.faces[fa].f[ea] = fb;
            self.faces[fb].e[eb] = ea as u8;
            self.faces[fb].f[eb] = fa;
        }

        fn ajouter(&mut self, enveloppe: bool, face: usize) {
            let racine = if enveloppe { self.enveloppe.racine } else { self.reserve.racine };
            self.faces[face].l[0] = NUL;
            self.faces[face].l[1] = racine;
            if racine != NUL {
                self.faces[racine].l[0] = face;
            }
            let liste = if enveloppe { &mut self.enveloppe } else { &mut self.reserve };
            liste.racine = face;
            liste.nombre += 1;
        }

        fn ajouter_reserve(&mut self, face: usize) {
            self.ajouter(false, face);
        }

        fn retirer(&mut self, enveloppe: bool, face: usize) {
            let [l0, l1] = self.faces[face].l;
            if l1 != NUL {
                self.faces[l1].l[0] = l0;
            }
            if l0 != NUL {
                self.faces[l0].l[1] = l1;
            }
            let liste = if enveloppe { &mut self.enveloppe } else { &mut self.reserve };
            if face == liste.racine {
                liste.racine = l1;
            }
            liste.nombre -= 1;
        }

        fn evaluer(&mut self, gjk: &mut Gjk, devine: V3) -> StatutEpa {
            let s = gjk.courant;
            if gjk.simplexes[s].rang > 1 && gjk.entourer_origine() {
                while self.enveloppe.racine != NUL {
                    let f = self.enveloppe.racine;
                    self.retirer(true, f);
                    self.ajouter(false, f);
                }
                self.statut = StatutEpa::Valide;
                self.prochain_sv = 0;
                {
                    let c = gjk.simplexes[s].c;
                    let w = |k: usize| gjk.sv[c[k]].w;
                    if det(w(0) - w(3), w(1) - w(3), w(2) - w(3)) < 0.0 {
                        gjk.simplexes[s].c.swap(0, 1);
                        gjk.simplexes[s].p.swap(0, 1);
                    }
                }
                let c = gjk.simplexes[s].c;
                let tetra = [
                    self.nouvelle_face(gjk, c[0], c[1], c[2], true),
                    self.nouvelle_face(gjk, c[1], c[0], c[3], true),
                    self.nouvelle_face(gjk, c[2], c[1], c[3], true),
                    self.nouvelle_face(gjk, c[0], c[2], c[3], true),
                ];
                if self.enveloppe.nombre == 4 {
                    let mut meilleure = self.meilleure();
                    let mut exterieure = self.faces[meilleure];
                    let mut passe = 0u32;
                    let mut iterations = 0u32;
                    self.lier(tetra[0], 0, tetra[1], 0);
                    self.lier(tetra[0], 1, tetra[2], 0);
                    self.lier(tetra[0], 2, tetra[3], 0);
                    self.lier(tetra[1], 1, tetra[3], 2);
                    self.lier(tetra[1], 2, tetra[2], 1);
                    self.lier(tetra[2], 2, tetra[3], 1);
                    self.statut = StatutEpa::Valide;
                    while iterations < EPA_MAX_ITERATIONS {
                        if self.prochain_sv < EPA_MAX_VERTICES {
                            let mut horizon = Horizon { cf: NUL, ff: NUL, nf: 0 };
                            let w = 4 + self.prochain_sv;
                            self.prochain_sv += 1;
                            let mut valide = true;
                            passe += 1;
                            self.faces[meilleure].passe = passe as u8;
                            gjk.support(self.faces[meilleure].n, w);
                            let wdist = self.faces[meilleure].n.dot(gjk.sv[w].w) - self.faces[meilleure].d;
                            if wdist > EPA_ACCURACY {
                                let mut j = 0;
                                while j < 3 && valide {
                                    let (f, e) = (self.faces[meilleure].f[j], self.faces[meilleure].e[j] as usize);
                                    valide &= self.etendre(gjk, passe, w, f, e, &mut horizon);
                                    j += 1;
                                }
                                if valide && horizon.nf >= 3 {
                                    self.lier(horizon.cf, 1, horizon.ff, 2);
                                    self.retirer(true, meilleure);
                                    self.ajouter(false, meilleure);
                                    meilleure = self.meilleure();
                                    exterieure = self.faces[meilleure];
                                } else {
                                    self.statut = StatutEpa::EnveloppeInvalide;
                                    break;
                                }
                            } else {
                                self.statut = StatutEpa::PrecisionAtteinte;
                                break;
                            }
                        } else {
                            self.statut = StatutEpa::PlusDeSommets;
                            break;
                        }
                        iterations += 1;
                    }
                    let projection = exterieure.n * exterieure.d;
                    self.normale = exterieure.n;
                    self.profondeur = exterieure.d;
                    self.resultat.rang = 3;
                    self.resultat.c[0] = exterieure.c[0];
                    self.resultat.c[1] = exterieure.c[1];
                    self.resultat.c[2] = exterieure.c[2];
                    let w = |k: usize| gjk.sv[exterieure.c[k]].w;
                    self.resultat.p[0] = (w(1) - projection).cross(w(2) - projection).length();
                    self.resultat.p[1] = (w(2) - projection).cross(w(0) - projection).length();
                    self.resultat.p[2] = (w(0) - projection).cross(w(1) - projection).length();
                    let somme = self.resultat.p[0] + self.resultat.p[1] + self.resultat.p[2];
                    self.resultat.p[0] /= somme;
                    self.resultat.p[1] /= somme;
                    self.resultat.p[2] /= somme;
                    return self.statut;
                }
            }
            // repli
            self.statut = StatutEpa::Repli;
            self.normale = -devine;
            let nl = self.normale.length();
            if nl > 0.0 {
                self.normale *= 1.0 / nl;
            } else {
                self.normale = v3(1.0, 0.0, 0.0);
            }
            self.profondeur = 0.0;
            self.resultat.rang = 1;
            self.resultat.c[0] = gjk.simplexes[s].c[0];
            self.resultat.p[0] = 1.0;
            self.statut
        }

        /// `getedgedist`.
        fn distance_arete(&self, gjk: &Gjk, face: usize, a: usize, b: usize, dist: &mut f32) -> bool {
            let (aw, bw) = (gjk.sv[a].w, gjk.sv[b].w);
            let ba = bw - aw;
            let n_ab = ba.cross(self.faces[face].n);
            let a_dot_nab = aw.dot(n_ab);
            if a_dot_nab < 0.0 {
                let ba_l2 = ba.length2();
                let a_dot_ba = aw.dot(ba);
                let b_dot_ba = bw.dot(ba);
                if a_dot_ba > 0.0 {
                    *dist = aw.length();
                } else if b_dot_ba < 0.0 {
                    *dist = bw.length();
                } else {
                    let a_dot_b = aw.dot(bw);
                    let x = (aw.length2() * bw.length2() - a_dot_b * a_dot_b) / ba_l2;
                    *dist = (if x > 0.0 { x } else { 0.0 }).sqrt();
                }
                return true;
            }
            false
        }

        /// `newface`.
        fn nouvelle_face(&mut self, gjk: &Gjk, a: usize, b: usize, c: usize, forcee: bool) -> usize {
            if self.reserve.racine != NUL {
                let face = self.reserve.racine;
                self.retirer(false, face);
                self.ajouter(true, face);
                self.faces[face].passe = 0;
                self.faces[face].c = [a, b, c];
                self.faces[face].n = (gjk.sv[b].w - gjk.sv[a].w).cross(gjk.sv[c].w - gjk.sv[a].w);
                let l = self.faces[face].n.length();
                let v = l > EPA_ACCURACY;
                if v {
                    let mut d = self.faces[face].d;
                    if !(self.distance_arete(gjk, face, a, b, &mut d) || self.distance_arete(gjk, face, b, c, &mut d) || self.distance_arete(gjk, face, c, a, &mut d)) {
                        d = gjk.sv[a].w.dot(self.faces[face].n) / l;
                    }
                    self.faces[face].d = d;
                    self.faces[face].n *= 1.0 / l;
                    if forcee || self.faces[face].d >= -EPA_PLANE_EPS {
                        return face;
                    } else {
                        self.statut = StatutEpa::NonConvexe;
                    }
                } else {
                    self.statut = StatutEpa::Degenere;
                }
                self.retirer(true, face);
                self.ajouter(false, face);
                return NUL;
            }
            self.statut = if self.reserve.racine != NUL { StatutEpa::PlusDeSommets } else { StatutEpa::PlusDeFaces };
            NUL
        }

        /// `findbest`.
        fn meilleure(&self) -> usize {
            let mut minf = self.enveloppe.racine;
            let mut mind = self.faces[minf].d * self.faces[minf].d;
            let mut f = self.faces[minf].l[1];
            while f != NUL {
                let sqd = self.faces[f].d * self.faces[f].d;
                if sqd < mind {
                    minf = f;
                    mind = sqd;
                }
                f = self.faces[f].l[1];
            }
            minf
        }

        /// `expand`.
        fn etendre(&mut self, gjk: &Gjk, passe: u32, w: usize, f: usize, e: usize, horizon: &mut Horizon) -> bool {
            const I1M3: [usize; 3] = [1, 2, 0];
            const I2M3: [usize; 3] = [2, 0, 1];
            if u32::from(self.faces[f].passe) != passe {
                let e1 = I1M3[e];
                if self.faces[f].n.dot(gjk.sv[w].w) - self.faces[f].d < -EPA_PLANE_EPS {
                    let nf = self.nouvelle_face(gjk, self.faces[f].c[e1], self.faces[f].c[e], w, false);
                    if nf != NUL {
                        self.lier(nf, 0, f, e);
                        if horizon.cf != NUL {
                            self.lier(horizon.cf, 1, nf, 2);
                        } else {
                            horizon.ff = nf;
                        }
                        horizon.cf = nf;
                        horizon.nf += 1;
                        return true;
                    }
                } else {
                    let e2 = I2M3[e];
                    self.faces[f].passe = passe as u8;
                    let (f1, ee1) = (self.faces[f].f[e1], self.faces[f].e[e1] as usize);
                    if self.etendre(gjk, passe, w, f1, ee1, horizon) {
                        let (f2, ee2) = (self.faces[f].f[e2], self.faces[f].e[e2] as usize);
                        if self.etendre(gjk, passe, w, f2, ee2, horizon) {
                            self.retirer(true, f);
                            self.ajouter(false, f);
                            return true;
                        }
                    }
                }
            }
            false
        }
    }

    /// `Initialize` : formes et changements de repère.
    fn minkowski<'a>(coque: &'a Coque, t0: &Transform, tri: &'a [V3; 3], marge_tri: f32, t1: &Transform, marges: bool) -> Minkowski<'a> {
        Minkowski { coque, tri, marge_tri, vers1: t1.base.transposee_fois(&t0.base), vers0: t0.inverse_fois(t1), marges }
    }

    /// `btGjkEpaSolver2::Penetration` (marges comprises).
    pub fn penetration(coque: &Coque, t0: &Transform, tri: &[V3; 3], marge_tri: f32, t1: &Transform, devine: V3) -> Option<Resultat> {
        let mut gjk = Gjk::nouveau(minkowski(coque, t0, tri, marge_tri, t1, true));
        let statut = gjk.evaluer(-devine);
        if statut != StatutGjk::Dedans {
            return None;
        }
        let mut epa = Epa::nouveau();
        epa.evaluer(&mut gjk, -devine);
        let mut w0 = V3::ZERO;
        for i in 0..epa.resultat.rang {
            w0 += gjk.forme.appui_indice(gjk.sv[epa.resultat.c[i]].d, 0) * epa.resultat.p[i];
        }
        Some(Resultat { temoins: [t0.applique(w0), t0.applique(w0 - epa.normale * epa.profondeur)], normale: -epa.normale })
    }

    /// `btGjkEpaSolver2::Distance` (sans marges).
    pub fn distance(coque: &Coque, t0: &Transform, tri: &[V3; 3], marge_tri: f32, t1: &Transform, devine: V3) -> Option<Resultat> {
        let mut gjk = Gjk::nouveau(minkowski(coque, t0, tri, marge_tri, t1, false));
        if gjk.evaluer(devine) != StatutGjk::Valide {
            return None;
        }
        let mut w0 = V3::ZERO;
        let mut w1 = V3::ZERO;
        let s = gjk.simplexes[gjk.courant];
        for i in 0..s.rang {
            let p = s.p[i];
            let d = gjk.sv[s.c[i]].d;
            w0 += gjk.forme.appui_indice(d, 0) * p;
            w1 += gjk.forme.appui_indice(-d, 1) * p;
        }
        let mut normale = w0 - w1;
        let distance = normale.length();
        normale *= 1.0 / if distance > GJK_MIN_DISTANCE { distance } else { 1.0 };
        Some(Resultat { temoins: [t0.applique(w0), t0.applique(w1)], normale })
    }
}

/// Phase large : les boîtes (déjà élargies) se recoupent-elles ? (`TestAabbAgainstAabb2`)
pub fn boites_se_recoupent(amin: V3, amax: V3, bmin: V3, bmax: V3) -> bool {
    !(amin.x > bmax.x || amax.x < bmin.x || amin.z > bmax.z || amax.z < bmin.z || amin.y > bmax.y || amax.y < bmin.y)
}

/// Direction de frottement par défaut quand la vitesse relative est nulle (réexport).
pub fn directions_tangentes(n: V3) -> (V3, V3) {
    espace_plan(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coque::{MARGE_COQUE, POINTS_COQUE};
    use crate::maths::Quaternion;

    fn coque() -> Coque {
        Coque::nouvelle(&POINTS_COQUE, MARGE_COQUE)
    }

    #[test]
    fn plan_sous_la_coque() {
        let c = coque();
        let mut m = Manifold::nouveau(c.seuil_rupture, 0.0);
        // bas de la coque (avec marge) à y = 0,05 au-dessus du sol
        let ta = Transform::new(Quaternion::IDENTITE, v3(0.0, -0.25400135 + 0.02 + 0.05, 0.0));
        contact_plan(&c, &ta, 0.0, 1.0, &mut m);
        assert_eq!(m.nombre, 1);
        assert!((m.points[0].distance - 0.05).abs() < 1e-5);
        let ta = Transform::new(Quaternion::IDENTITE, v3(0.0, -0.25400135 + 0.02 - 0.01, 0.0));
        contact_plan(&c, &ta, 0.0, 1.0, &mut m);
        assert!(m.nombre >= 1);
        assert!(m.points.iter().take(m.nombre).any(|p| (p.distance + 0.01).abs() < 1e-5));
    }

    #[test]
    fn gjk_triangle_separe() {
        let c = coque();
        let ta = Transform::new(Quaternion::IDENTITE, v3(0.0, 0.0, 0.0));
        // grand triangle horizontal à 0,1 m sous le bas de la coque (sans marge)
        let y = 0.25400135 - 0.1;
        let s = [v3(-10.0, y, -10.0), v3(-10.0, y, 10.0), v3(10.0, y, 0.0)];
        let (n, pb, d) = plus_proches(&c, &ta, &Transform::IDENTITE, &s, 0.01, 1.0).expect("contact");
        assert!((n.y - 1.0).abs() < 1e-4, "{n:?}");
        assert!((d - (0.1 - 0.03)).abs() < 1e-4, "{d}");
        assert!((pb.y - (y + 0.01)).abs() < 1e-4);
    }

    #[test]
    fn penetration_profonde() {
        let c = coque();
        let ta = Transform::new(Quaternion::IDENTITE, v3(0.0, 0.0, 0.0));
        let y = 0.25400135 + 0.05; // le triangle traverse le bas de la coque
        let s = [v3(-10.0, y, -10.0), v3(-10.0, y, 10.0), v3(10.0, y, 0.0)];
        let (n, _, d) = plus_proches(&c, &ta, &Transform::IDENTITE, &s, 0.01, 1.0).expect("contact");
        assert!((n.y - 1.0).abs() < 1e-4, "{n:?}");
        assert!((d + 0.08).abs() < 1e-3, "{d}");
    }

    #[test]
    fn meme_contact_en_repere_local_et_monde() {
        // la même géométrie décrite dans le repère d'une pièce décalée donne le même contact
        let c = coque();
        let ta = Transform::new(Quaternion::IDENTITE, v3(30.0, 5.0, -20.0));
        let y = 5.0 + 0.25400135 - 0.03;
        let monde = [v3(20.0, y, -30.0), v3(20.0, y, -10.0), v3(40.0, y, -20.0)];
        let tb = Transform::new(Quaternion::IDENTITE, v3(20.0, 5.0, -20.0));
        let local = monde.map(|p| p - tb.origine);
        let (n1, p1, d1) = plus_proches(&c, &ta, &Transform::IDENTITE, &monde, 0.01, 1.0).expect("contact");
        let (n2, p2, d2) = plus_proches(&c, &ta, &tb, &local, 0.01, 1.0).expect("contact");
        assert!((n1 - n2).length() < 1e-4 && (p1 - p2).length() < 1e-4 && (d1 - d2).abs() < 1e-4);
    }

    #[test]
    fn manifold_garde_quatre_points() {
        let mut m = Manifold::nouveau(0.05, 0.0);
        let t = Transform::IDENTITE;
        for (i, x) in [0.0f32, 1.0, 2.0, 3.0, 4.0, 5.0].iter().enumerate() {
            m.ajouter_contact(&t, &t, v3(0.0, 1.0, 0.0), v3(*x, 0.0, (i % 2) as f32), -0.01, 1.0, 0.0);
        }
        assert_eq!(m.nombre, 4);
    }

    #[test]
    fn tri_rapide_de_bullet_a_cles_egales() {
        let mut a = [0, 1];
        tri_rapide_cles_egales(&mut a, 0, 1);
        assert_eq!(a, [1, 0]);
        let mut a = [0, 1, 2];
        tri_rapide_cles_egales(&mut a, 0, 2);
        assert_eq!(a, [2, 1, 0]);
        let mut a = [0, 1, 2, 3];
        tri_rapide_cles_egales(&mut a, 0, 3);
        assert_eq!(a, [2, 3, 0, 1]);
    }
}
