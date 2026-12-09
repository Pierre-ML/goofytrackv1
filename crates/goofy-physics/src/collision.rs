//! Détection des contacts entre la coque du châssis et la piste, comme Bullet 2.82 :
//!
//! - coque / plan : `btConvexPlaneCollisionAlgorithm` (point d'appui le plus bas, sans
//!   perturbation, car `m_minimumPointsPerturbationThreshold` = 0) ;
//! - coque / triangle : `btConvexConcaveCollisionAlgorithm` + `btConvexConvexAlgorithm`, c'est-à-dire
//!   GJK (`btGjkPairDetector` + `btVoronoiSimplexSolver`, portés tels quels) sur les formes sans
//!   marge, puis marges ajoutées. L'enveloppe du jeu n'a pas de « polyhedral features »
//!   (`m_polyhedron` = 0, lu en mémoire) : pas de découpage de faces.
//! - pénétration profonde (les formes sans marge se recoupent) : Bullet appelle EPA
//!   (`btGjkEpaPenetrationDepthSolver`). Ici, un test des axes séparateurs (faces de la coque,
//!   normale du triangle, produits d'arêtes) donne la même pénétration minimale ; seul le point
//!   témoin peut différer. C'est le seul écart volontaire à Bullet dans ce module.
//! - points de contact persistants : `btPersistentManifold` (4 points, réduction par aire,
//!   rafraîchissement, démarrage à chaud).

use crate::coque::Coque;
use crate::maths::{EPSILON, GRAND, Transform, V3, espace_plan, v3};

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
}

/// Jeu de 4 points de contact au plus entre le châssis et un objet (`btPersistentManifold`).
#[derive(Clone, Debug)]
pub struct Manifold {
    pub points: [PointContact; 4],
    pub nombre: usize,
    pub seuil_rupture: f32,
    pub seuil_traitement: f32,
}

impl Manifold {
    pub fn nouveau(seuil_rupture: f32, seuil_traitement: f32) -> Manifold {
        Manifold { points: [PointContact::default(); 4], nombre: 0, seuil_rupture, seuil_traitement }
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

    /// `sortCachedPoints` : garde le plus profond et maximise l'aire.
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

    fn ajouter_point(&mut self, p: PointContact) {
        let i = if self.nombre == 4 {
            self.indice_a_remplacer(&p)
        } else {
            self.nombre += 1;
            self.nombre - 1
        };
        self.points[i] = p;
    }

    fn remplacer_point(&mut self, p: PointContact, i: usize) {
        let ancien = self.points[i];
        self.points[i] = p;
        self.points[i].impulsion = ancien.impulsion;
        self.points[i].impulsion_laterale = ancien.impulsion_laterale;
        self.points[i].duree = ancien.duree;
    }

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
    pub fn ajouter_contact(&mut self, ta: &Transform, tb: &Transform, normale_b: V3, point_b: V3, profondeur: f32, frottement: f32, restitution: f32) {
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

/// Coque contre un triangle (marge `marge_b`) : ajoute au plus un point au manifold.
pub fn contact_triangle(coque: &Coque, ta: &Transform, s: &[V3; 3], marge_b: f32, frottement: f32, m: &mut Manifold) {
    let marge_a = coque.marge;
    let distance_max = marge_a + marge_b + m.seuil_rupture;
    if let Some((normale, point_b, distance)) = plus_proches(coque, ta, s, marge_b, distance_max * distance_max) {
        m.ajouter_contact(ta, &Transform::IDENTITE, normale, point_b, distance, frottement, 0.0);
    }
}

const ERREUR_REL2: f32 = 1.0e-6;

/// Appui d'un triangle sans marge (`btTriangleShape::localGetSupportingVertexWithoutMargin`).
fn appui_triangle(s: &[V3; 3], dir: V3) -> V3 {
    let d = v3(dir.dot(s[0]), dir.dot(s[1]), dir.dot(s[2]));
    s[d.axe_max()]
}

/// `btGjkPairDetector::getClosestPointsNonVirtual` pour (coque, triangle repère monde).
/// Renvoie (normale sur B, point sur B, distance) si le contact est à retenir.
fn plus_proches(coque: &Coque, ta: &Transform, s: &[V3; 3], marge_b: f32, distance_max2: f32) -> Option<(V3, V3, f32)> {
    let decalage = (ta.origine + V3::ZERO) * 0.5;
    let mut la = *ta;
    la.origine = la.origine - decalage;
    let origine_b = V3::ZERO - decalage;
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
        let sep_b = Transform::IDENTITE.base.v_mul(axe);
        let p_a = coque.appui_sans_marge(sep_a);
        let q_b = appui_triangle(s, sep_b);
        let p_monde = la.applique(p_a);
        let q_monde = q_b + origine_b;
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
        iterations += 1;
        if iterations > 1000 {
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
            normale = normale * rlen;
            let sq = carre.sqrt();
            point_a -= axe * (marge_a / sq);
            point_b += axe * (marge_b / sq);
            distance = (1.0 / rlen) - marge;
            valide = true;
        }
    }
    let cas_degenere = degenere != 0 && (distance + marge) < 0.01;
    if !valide || cas_degenere {
        if let Some((pa, pb)) = penetration(coque, &la, s, origine_b, marge_b) {
            let n = pb - pa;
            let l2 = n.length2();
            if l2 > EPSILON * EPSILON {
                let d2 = -(pa - pb).length();
                if !valide || d2 < distance {
                    distance = d2;
                    point_a = pa;
                    point_b = pb;
                    normale = n * (1.0 / l2.sqrt());
                    valide = true;
                }
            }
        }
    }
    let _ = point_a;
    if valide && (distance < 0.0 || distance * distance < distance_max2) {
        // m_fixContactNormalDirection : la normale va de B vers A
        let (amin, amax) = coque.boite(&la);
        let pos_a = (amax + amin) * 0.5;
        let tmin = s[0].min_comp(s[1]).min_comp(s[2]) + origine_b;
        let tmax = s[0].max_comp(s[1]).max_comp(s[2]) + origine_b;
        let pos_b = (tmin + tmax) * 0.5;
        if (pos_a - pos_b).dot(normale) < 0.0 {
            normale = normale * -1.0;
        }
        return Some((normale, point_b + decalage, distance));
    }
    None
}

/// Pénétration profonde par axes séparateurs (remplace EPA). Renvoie (point sur A, point sur B),
/// marges comprises, ou `None` si les formes (avec marges) sont séparées.
fn penetration(coque: &Coque, la: &Transform, s: &[V3; 3], origine_b: V3, marge_b: f32) -> Option<(V3, V3)> {
    let tri = [s[0] + origine_b, s[1] + origine_b, s[2] + origine_b];
    let points_a: Vec<V3> = coque.points.iter().map(|p| la.applique(*p)).collect();
    let marge = coque.marge + marge_b;
    let mut axes: Vec<V3> = Vec::with_capacity(4 + coque.normales.len() + 3 * coque.aretes.len());
    let n_tri = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
    axes.push(n_tri);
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
    let mut meilleur: Option<(f32, V3)> = None;
    for a in axes {
        let l2 = a.length2();
        if l2 < 1e-12 {
            continue;
        }
        let n = a * (1.0 / l2.sqrt());
        let (amin, amax) = intervalle(&points_a, n);
        let (bmin, bmax) = intervalle(&tri, n);
        // n orientée de B vers A : recouvrement = bmax − amin ; dans l'autre sens : amax − bmin
        for (rec, dir) in [(bmax - amin, n), (amax - bmin, -n)] {
            let p = rec + marge;
            if p <= 0.0 {
                return None; // axe séparateur : pas de pénétration
            }
            if meilleur.is_none_or(|(m, _)| p < m) {
                meilleur = Some((p, dir));
            }
        }
    }
    let (profondeur, n) = meilleur?;
    // point de A le plus enfoncé vers B, sur la surface avec marge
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
    let pb = pa + n * profondeur;
    Some((pa, pb))
}

fn intervalle(points: &[V3], n: V3) -> (f32, f32) {
    let mut a = f32::MAX;
    let mut b = f32::MIN;
    for p in points {
        let d = p.dot(n);
        a = a.min(d);
        b = b.max(d);
    }
    (a, b)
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
            let d = self.w[i] - w;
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
                    let mut diff = V3::ZERO - de;
                    let v = a - de;
                    let mut t = v.dot(diff);
                    let mut u = [false; 4];
                    if t > 0.0 {
                        let vv = v.dot(v);
                        if t < vv {
                            t /= vv;
                            diff -= v * t;
                            u[0] = true;
                            u[1] = true;
                        } else {
                            t = 1.0;
                            diff -= v;
                            u[1] = true;
                        }
                    } else {
                        t = 0.0;
                        u[0] = true;
                    }
                    let _ = diff;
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

/// Un objet du monde n'a de contacts avec le châssis que si leurs boîtes (élargies de 0,02 comme
/// dans la phase large de Bullet) se recoupent.
pub fn boites_se_recoupent(amin: V3, amax: V3, bmin: V3, bmax: V3) -> bool {
    let e = v3(0.02, 0.02, 0.02);
    let (amin, amax, bmin, bmax) = (amin - e, amax + e, bmin - e, bmax + e);
    !(amin.x > bmax.x || amax.x < bmin.x || amin.y > bmax.y || amax.y < bmin.y || amin.z > bmax.z || amax.z < bmin.z)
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
        let (n, pb, d) = plus_proches(&c, &ta, &s, 0.01, 1.0).expect("contact");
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
        let (n, _, d) = plus_proches(&c, &ta, &s, 0.01, 1.0).expect("contact");
        assert!((n.y - 1.0).abs() < 1e-4, "{n:?}");
        assert!((d + 0.08).abs() < 1e-3, "{d}");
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
}
