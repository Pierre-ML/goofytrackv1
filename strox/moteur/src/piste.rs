//! La piste statique : des maillages de triangles (chaque maillage = un objet de collision, comme
//! une pièce de piste `btBvhTriangleMeshShape` du jeu) et des plans horizontaux infinis
//! (`btStaticPlaneShape`).
//!
//! Comme dans le moteur d'origine, un maillage garde ses triangles dans **son repère local** et
//! l'objet porte une transform (origine = bloc × 5 m, rotation de la pièce) : les calculs de
//! collision et de lancer de rayon se font dans les mêmes repères que Bullet, donc avec les mêmes
//! arrondis.
//!
//! Les triangles sont rangés dans une grille horizontale locale (cases de [`TAILLE_CASE`] m) pour
//! ne tester que les triangles proches. Le résultat ne dépend pas de la grille : les triangles
//! retenus sont ensuite parcourus dans l'ordre des feuilles de la BVH de Bullet
//! (`btQuantizedBvh::buildTree`, non quantifiée comme dans le jeu), l'ordre dans lequel
//! `processAllTriangles` les présente à la collision.

use std::collections::HashMap;
use std::sync::Arc;

use crate::maths::{Mat3, Transform, V3, boite_transformee, espace_plan, v3};
use crate::{Quat, Vec3};

/// Côté d'une case de la grille, en mètres.
pub const TAILLE_CASE: f32 = 8.0;
/// Au-delà de ce nombre de cases couvertes, un triangle est rangé à part (testé à chaque fois).
const CASES_MAX_PAR_TRIANGLE: i64 = 1024;
/// Marge de collision des maillages de piste (`btBvhTriangleMeshShape`, lue : 0,01).
pub const MARGE_TRIANGLES: f32 = 0.01;
/// Marge de la montagne (`btBvhTriangleMeshShape`, lue : 0,02).
pub const MARGE_MONTAGNE: f32 = 0.02;

/// Un triangle de piste, repère local de son objet.
#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub s: [V3; 3],
    pub min: V3,
    pub max: V3,
}

/// Maillage d'un objet (`btBvhTriangleMeshShape`), repère local.
#[derive(Clone, Debug)]
pub(crate) struct Maillage {
    pub triangles: Vec<Triangle>,
    /// Rang de chaque triangle dans l'ordre des feuilles de la BVH (ordre de parcours de Bullet).
    pub rang: Vec<u32>,
    pub grille: HashMap<(i32, i32), Vec<u32>>,
    pub grands: Vec<u32>,
    /// `m_localAabbMin` / `m_localAabbMax` : boîte exacte des sommets (marge nulle à la construction).
    pub min: V3,
    pub max: V3,
}

#[derive(Clone, Debug)]
pub(crate) enum Forme {
    /// Maillage de triangles.
    Triangles(Arc<Maillage>),
    /// Plan horizontal y = hauteur, normale +y (transform identité).
    Sol { hauteur: f32 },
}

/// Un objet de collision statique de la piste.
#[derive(Clone, Debug)]
pub(crate) struct Objet {
    pub forme: Forme,
    pub frottement: f32,
    /// Marge de collision des triangles de l'objet.
    pub marge: f32,
    /// `m_worldTransform` de l'objet (identité pour les triangles donnés en repère monde).
    pub transform: Transform,
}

/// Résultat d'un lancer de rayon (`ClosestRayResultCallback`).
#[derive(Clone, Copy, Debug)]
pub struct Impact {
    /// Fraction du rayon (0 = départ, 1 = arrivée).
    pub fraction: f32,
    pub point: V3,
    pub normale: V3,
}

/// La piste : triangles et sols, statiques.
#[derive(Clone, Debug, Default)]
pub struct Piste {
    pub(crate) objets: Vec<Objet>,
}

fn case(x: f32) -> i32 {
    (x / TAILLE_CASE).floor() as i32
}

/// Base d'une rotation de pièce. Le jeu pose ses pièces avec des rotations exactes (multiples de
/// 90°) : les bases lues dans la mémoire du moteur d'origine ne contiennent que 0 et ±1. Le calcul
/// se fait en double, puis les valeurs à moins de 1e-6 de 0 ou de ±1 sont arrondies à ces valeurs.
fn base_de_rotation(q: Quat) -> Mat3 {
    let [x, y, z, w] = q.map(f64::from);
    let d = x * x + y * y + z * z + w * w;
    let s = 2.0 / d;
    let (xs, ys, zs) = (x * s, y * s, z * s);
    let (wx, wy, wz) = (w * xs, w * ys, w * zs);
    let (xx, xy, xz) = (x * xs, x * ys, x * zs);
    let (yy, yz, zz) = (y * ys, y * zs, z * zs);
    let m = [[1.0 - (yy + zz), xy - wz, xz + wy], [xy + wz, 1.0 - (xx + zz), yz - wx], [xz - wy, yz + wx, 1.0 - (xx + yy)]];
    let arrondi = |a: f64| -> f32 {
        for c in [0.0, 1.0, -1.0] {
            if (a - c).abs() < 1e-6 {
                return c as f32;
            }
        }
        a as f32
    };
    let l = |r: [f64; 3]| v3(arrondi(r[0]), arrondi(r[1]), arrondi(r[2]));
    Mat3::new(l(m[0]), l(m[1]), l(m[2]))
}

impl Piste {
    /// Piste vide.
    pub fn nouvelle() -> Piste {
        Piste { objets: Vec::new() }
    }

    /// Ajoute un lot de triangles (repère monde) formant un objet de collision.
    ///
    /// Pour imiter le moteur d'origine au plus près, préférez [`Piste::ajouter_piece`] (triangles
    /// en repère local de la pièce + pose de la pièce) : c'est ainsi que le jeu crée ses objets, et
    /// les arrondis des calculs de collision en dépendent. À défaut, ajoutez une pièce par appel : le
    /// jeu crée un objet Bullet par pièce, et chaque objet a son propre jeu de 4 points de contact
    /// avec la coque. `frottement` vaut 1 pour toutes les pièces mesurées.
    pub fn ajouter_triangles(&mut self, triangles: &[[Vec3; 3]], frottement: f32) {
        self.ajouter_triangles_avec_marge(triangles, frottement, MARGE_TRIANGLES);
    }

    /// Comme [`Piste::ajouter_triangles`], avec une marge de collision choisie (0,01 pour les
    /// pièces de piste, [`MARGE_MONTAGNE`] = 0,02 pour la montagne du jeu).
    pub fn ajouter_triangles_avec_marge(&mut self, triangles: &[[Vec3; 3]], frottement: f32, marge: f32) {
        self.ajouter_objet(triangles, Transform::IDENTITE, frottement, marge);
    }

    /// Ajoute une pièce comme le moteur d'origine : `triangles` dans le repère local de la pièce
    /// (sommets du modèle, tels que `addTrackPartConfiguration` les reçoit), `position` = bloc × 5 m,
    /// `rotation` = quaternion (x, y, z, w) de la pièce. Marge 0,01.
    pub fn ajouter_piece(&mut self, triangles: &[[Vec3; 3]], position: Vec3, rotation: Quat, frottement: f32) {
        self.ajouter_piece_avec_marge(triangles, position, rotation, frottement, MARGE_TRIANGLES);
    }

    /// Comme [`Piste::ajouter_piece`], avec une marge choisie (la montagne : repère local, position
    /// = `mountainOffset`, rotation identité, marge [`MARGE_MONTAGNE`]).
    pub fn ajouter_piece_avec_marge(&mut self, triangles: &[[Vec3; 3]], position: Vec3, rotation: Quat, frottement: f32, marge: f32) {
        let transform = Transform { base: base_de_rotation(rotation), origine: V3::de(position) };
        self.ajouter_objet(triangles, transform, frottement, marge);
    }

    /// Comme [`Piste::ajouter_piece_avec_marge`], avec un maillage déjà préparé : toutes les pièces d'un
    /// même type partagent alors leur maillage (triangles, grille, ordre de la BVH), comme les formes de
    /// Bullet partagées entre objets. Même résultat, au bit près, que `ajouter_piece_avec_marge`.
    pub fn ajouter_maillage(&mut self, maillage: &MaillagePiece, position: Vec3, rotation: Quat, frottement: f32, marge: f32) {
        let Some(m) = &maillage.0 else { return };
        let transform = Transform { base: base_de_rotation(rotation), origine: V3::de(position) };
        self.objets.push(Objet { forme: Forme::Triangles(m.clone()), frottement, marge, transform });
    }

    fn ajouter_objet(&mut self, triangles: &[[Vec3; 3]], transform: Transform, frottement: f32, marge: f32) {
        if let Some(maillage) = preparer_maillage(triangles) {
            self.objets.push(Objet { forme: Forme::Triangles(Arc::new(maillage)), frottement, marge, transform });
        }
    }

    /// Ajoute un plan horizontal infini à la hauteur `y` (normale vers le haut), comme le sol
    /// `btStaticPlaneShape` du jeu (y = 0, frottement 1).
    pub fn ajouter_sol(&mut self, y: f32, frottement: f32) {
        self.objets.push(Objet { forme: Forme::Sol { hauteur: y }, frottement, marge: 0.01, transform: Transform::IDENTITE });
    }

    /// Nombre d'objets de collision.
    pub fn nombre_objets(&self) -> usize {
        self.objets.len()
    }

    /// Lance un rayon de `depart` à `arrivee` et renvoie l'impact le plus proche, comme
    /// `btCollisionWorld::rayTest` avec `ClosestRayResultCallback` (la coque de la voiture n'est
    /// pas touchée : les rayons des roues partent de l'intérieur de la coque, ce que Bullet ignore).
    /// Le rayon est ramené dans le repère local de chaque maillage (`rayTestSingle`), la normale
    /// est renvoyée en repère monde.
    pub fn lancer_rayon(&self, depart: V3, arrivee: V3) -> Option<Impact> {
        let mut meilleure = 1.0f32;
        let mut resultat: Option<(f32, V3)> = None;
        let mut vus = Vec::new();
        for objet in &self.objets {
            match &objet.forme {
                Forme::Sol { hauteur } => {
                    if let Some((f, n)) = rayon_plan(depart, arrivee, *hauteur, meilleure) {
                        meilleure = f;
                        // normale ramenée en repère monde par la base (identité) de l'objet, comme
                        // `BridgeTriangleRaycastCallback::reportHit` : les zéros négatifs deviennent +0
                        resultat = Some((f, objet.transform.base.mul_v(n)));
                    }
                }
                Forme::Triangles(m) => {
                    let inverse = objet.transform.inverse();
                    let de = inverse.applique(depart);
                    let a = inverse.applique(arrivee);
                    let rmin = de.min_comp(a);
                    let rmax = de.max_comp(a);
                    if rmax.x < m.min.x || rmin.x > m.max.x || rmax.y < m.min.y || rmin.y > m.max.y || rmax.z < m.min.z || rmin.z > m.max.z {
                        continue;
                    }
                    candidats(&m.grille, &m.grands, rmin, rmax, &mut vus);
                    // Ordre de parcours de la BVH (`performRaycast`) : à fraction égale (rayon le long
                    // d'une arête commune), le premier triangle rencontré l'emporte (`distance <
                    // m_hitFraction`, inégalité stricte). Écart au pas 1569 de Monaco (pilote) sinon.
                    vus.sort_unstable_by_key(|&k| m.rang[k as usize]);
                    for &i in &vus {
                        let t = &m.triangles[i as usize];
                        if t.max.x < rmin.x || t.min.x > rmax.x || t.max.y < rmin.y || t.min.y > rmax.y || t.max.z < rmin.z || t.min.z > rmax.z {
                            continue;
                        }
                        if let Some((f, n)) = rayon_triangle(de, a, &t.s, meilleure) {
                            meilleure = f;
                            resultat = Some((f, objet.transform.base.mul_v(n)));
                        }
                    }
                }
            }
        }
        resultat.map(|(fraction, normale)| Impact {
            fraction,
            point: V3::interpole(depart, arrivee, fraction),
            // btDefaultVehicleRaycaster normalise la normale
            normale: normale.normalise(),
        })
    }
}

/// Un maillage de pièce préparé une fois (triangles en repère local, grille, ordre de la BVH), à poser
/// autant de fois que nécessaire avec [`Piste::ajouter_maillage`]. Vide si aucun triangle n'est valable.
#[derive(Clone, Debug, Default)]
pub struct MaillagePiece(Option<Arc<Maillage>>);

impl MaillagePiece {
    /// Prépare les triangles d'un type de pièce (repère local), comme `addTrackPartConfiguration`.
    pub fn nouveau(triangles: &[[Vec3; 3]]) -> MaillagePiece {
        MaillagePiece(preparer_maillage(triangles).map(Arc::new))
    }

    /// Nombre de triangles retenus.
    pub fn nombre_triangles(&self) -> usize {
        self.0.as_ref().map_or(0, |m| m.triangles.len())
    }
}

/// Range les triangles (repère local) : boîtes, grille horizontale, rang dans l'ordre de la BVH.
/// Les triangles dont un sommet n'est pas fini sont ignorés ; `None` s'il n'en reste aucun.
fn preparer_maillage(triangles: &[[Vec3; 3]]) -> Option<Maillage> {
    let mut liste = Vec::with_capacity(triangles.len());
    let mut min = v3(f32::MAX, f32::MAX, f32::MAX);
    let mut max = v3(f32::MIN, f32::MIN, f32::MIN);
    for t in triangles {
        let s = [V3::de(t[0]), V3::de(t[1]), V3::de(t[2])];
        if s.iter().any(|p| !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite())) {
            continue;
        }
        let tmin = s[0].min_comp(s[1]).min_comp(s[2]);
        let tmax = s[0].max_comp(s[1]).max_comp(s[2]);
        min = min.min_comp(tmin);
        max = max.max_comp(tmax);
        liste.push(Triangle { s, min: tmin, max: tmax });
    }
    if liste.is_empty() {
        return None;
    }
    let mut grille: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
    let mut grands = Vec::new();
    for (i, t) in liste.iter().enumerate() {
        let (x0, x1, z0, z1) = (case(t.min.x), case(t.max.x), case(t.min.z), case(t.max.z));
        let nb = (x1 as i64 - x0 as i64 + 1) * (z1 as i64 - z0 as i64 + 1);
        if nb > CASES_MAX_PAR_TRIANGLE {
            grands.push(i as u32);
            continue;
        }
        for cx in x0..=x1 {
            for cz in z0..=z1 {
                grille.entry((cx, cz)).or_default().push(i as u32);
            }
        }
    }
    let mut rang = vec![0u32; liste.len()];
    for (r, i) in ordre_feuilles(&liste).into_iter().enumerate() {
        rang[i as usize] = r as u32;
    }
    Some(Maillage { triangles: liste, rang, grille, grands, min, max })
}

impl Objet {
    /// Boîte englobante monde de l'objet dans la phase large : `getAabb` (marge comprise) élargie
    /// de `gContactBreakingThreshold` (`updateSingleAabb`). `None` pour un plan (boîte infinie).
    pub(crate) fn boite_phase_large(&self, seuil: f32) -> Option<(V3, V3)> {
        match &self.forme {
            Forme::Sol { .. } => None,
            Forme::Triangles(m) => {
                let (min, max) = boite_transformee(m.min, m.max, self.marge, &self.transform);
                let e = v3(seuil, seuil, seuil);
                Some((min - e, max + e))
            }
        }
    }
}

/// Triangles d'un maillage qui touchent la boîte [min, max] (projection horizontale, repère local),
/// sans doublon, par indices croissants.
pub(crate) fn candidats(grille: &HashMap<(i32, i32), Vec<u32>>, grands: &[u32], min: V3, max: V3, sortie: &mut Vec<u32>) {
    sortie.clear();
    let (x0, x1, z0, z1) = (case(min.x), case(max.x), case(min.z), case(max.z));
    for cx in x0..=x1 {
        for cz in z0..=z1 {
            if let Some(l) = grille.get(&(cx, cz)) {
                sortie.extend_from_slice(l);
            }
        }
    }
    sortie.extend_from_slice(grands);
    sortie.sort_unstable();
    sortie.dedup();
}

/// Ordre des feuilles de la BVH que Bullet 2.82 construit pour un maillage (`btOptimizedBvh::build`
/// sans quantification, puis `btQuantizedBvh::buildTree`) : c'est l'ordre dans lequel
/// `processAllTriangles` présente les triangles (parcours sans pile, nœuds dans l'ordre préfixe).
/// Vérifié identique, feuille par feuille, aux BVH lues dans la mémoire du moteur d'origine.
pub fn ordre_bvh(triangles: &[[Vec3; 3]]) -> Vec<u32> {
    let liste: Vec<Triangle> = triangles
        .iter()
        .map(|t| {
            let s = [V3::de(t[0]), V3::de(t[1]), V3::de(t[2])];
            Triangle { s, min: s[0].min_comp(s[1]).min_comp(s[2]), max: s[0].max_comp(s[1]).max_comp(s[2]) }
        })
        .collect();
    ordre_feuilles(&liste)
}

fn ordre_feuilles(triangles: &[Triangle]) -> Vec<u32> {
    // feuilles : (boîte min, boîte max, indice du triangle) ; `setMin`/`setMax` depuis ±1e18
    let mut feuilles: Vec<(V3, V3, u32)> = triangles.iter().enumerate().map(|(i, t)| (t.min, t.max, i as u32)).collect();
    let n = feuilles.len();
    if n > 0 {
        construire_arbre(&mut feuilles, 0, n);
    }
    feuilles.into_iter().map(|f| f.2).collect()
}

/// `buildTree` : seul l'ordre final des feuilles compte (les nœuds internes ne changent pas l'ordre
/// de parcours, ils ne font qu'élaguer).
fn construire_arbre(f: &mut [(V3, V3, u32)], debut: usize, fin: usize) {
    if fin - debut <= 1 {
        return;
    }
    let axe = axe_de_coupe(f, debut, fin);
    let coupe = trier_et_couper(f, debut, fin, axe);
    construire_arbre(f, debut, coupe);
    construire_arbre(f, coupe, fin);
}

#[inline]
fn centre(f: &(V3, V3, u32)) -> V3 {
    (f.1 + f.0) * 0.5
}

fn moyenne(f: &[(V3, V3, u32)], debut: usize, fin: usize) -> V3 {
    let mut moyenne = V3::ZERO;
    for x in &f[debut..fin] {
        moyenne += centre(x);
    }
    moyenne * (1.0 / (fin - debut) as f32)
}

/// `calcSplittingAxis` : axe de plus grande variance des centres.
fn axe_de_coupe(f: &[(V3, V3, u32)], debut: usize, fin: usize) -> usize {
    let n = fin - debut;
    let m = moyenne(f, debut, fin);
    let mut variance = V3::ZERO;
    for x in &f[debut..fin] {
        let d = centre(x) - m;
        variance += d.mul_comp(d);
    }
    variance *= 1.0 / (n as f32 - 1.0);
    variance.axe_max()
}

/// `sortAndCalcSplittingIndex` : partition autour de la moyenne, rééquilibrée au milieu si besoin.
fn trier_et_couper(f: &mut [(V3, V3, u32)], debut: usize, fin: usize, axe: usize) -> usize {
    let n = fin - debut;
    let valeur = moyenne(f, debut, fin).get(axe);
    let mut coupe = debut;
    for i in debut..fin {
        if centre(&f[i]).get(axe) > valeur {
            f.swap(i, coupe);
            coupe += 1;
        }
    }
    let equilibre = n / 3;
    if coupe <= debut + equilibre || coupe >= fin - 1 - equilibre {
        coupe = debut + (n >> 1);
    }
    coupe
}

/// `btTriangleRaycastCallback::processTriangle` (sans filtre de faces arrière) : renvoie la
/// fraction et la normale (non normalisée, retournée vers le départ du rayon).
pub(crate) fn rayon_triangle(de: V3, a: V3, s: &[V3; 3], fraction_max: f32) -> Option<(f32, V3)> {
    let (v0, v1, v2) = (s[0], s[1], s[2]);
    let v10 = v1 - v0;
    let v20 = v2 - v0;
    let normale = v10.cross(v20);
    let dist = v0.dot(normale);
    let dist_a = normale.dot(de) - dist;
    let dist_b = normale.dot(a) - dist;
    if dist_a * dist_b >= 0.0 {
        return None;
    }
    let proj = dist_a - dist_b;
    let distance = dist_a / proj;
    if distance >= fraction_max {
        return None;
    }
    let tolerance = normale.length2() * -0.0001;
    let point = V3::interpole(de, a, distance);
    let v0p = v0 - point;
    let v1p = v1 - point;
    let cp0 = v0p.cross(v1p);
    if cp0.dot(normale) < tolerance {
        return None;
    }
    let v2p = v2 - point;
    let cp1 = v1p.cross(v2p);
    if cp1.dot(normale) < tolerance {
        return None;
    }
    let cp2 = v2p.cross(v0p);
    if cp2.dot(normale) < tolerance {
        return None;
    }
    let n = normale.normalise();
    Some((distance, if dist_a <= 0.0 { -n } else { n }))
}

/// Rayon contre le plan y = hauteur (normale +y), comme Bullet : `rayTestSingle` traite le
/// `btStaticPlaneShape` comme une forme concave dont `processAllTriangles` fabrique deux grands
/// triangles autour de la boîte du rayon, passés un à un à `btTriangleRaycastCallback`. La
/// fraction vient donc du calcul sur triangle (normale non unitaire), pas d'une simple division :
/// un ulp d'écart sinon sur le point de contact (summer1, marche arrière, pas 5363).
fn rayon_plan(de: V3, a: V3, hauteur: f32, fraction_max: f32) -> Option<(f32, V3)> {
    let normale = v3(0.0, 1.0, 0.0);
    let (bmin, bmax) = (de.min_comp(a), de.max_comp(a));
    let demi = (bmax - bmin) * 0.5;
    let rayon = demi.length();
    let centre = (bmax + bmin) * 0.5;
    let (t0, t1) = espace_plan(normale);
    let projete = centre - normale * (normale.dot(centre) - hauteur);
    let triangles = [
        [projete + t0 * rayon + t1 * rayon, projete + t0 * rayon - t1 * rayon, projete - t0 * rayon - t1 * rayon],
        [projete - t0 * rayon - t1 * rayon, projete - t0 * rayon + t1 * rayon, projete + t0 * rayon + t1 * rayon],
    ];
    let mut meilleure = fraction_max;
    let mut resultat = None;
    for t in &triangles {
        if let Some((f, n)) = rayon_triangle(de, a, t, meilleure) {
            meilleure = f;
            resultat = Some((f, n));
        }
    }
    resultat
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dalle(y: f32) -> Vec<[Vec3; 3]> {
        vec![
            [[-10.0, y, -10.0], [-10.0, y, 10.0], [10.0, y, 10.0]],
            [[-10.0, y, -10.0], [10.0, y, 10.0], [10.0, y, -10.0]],
        ]
    }

    #[test]
    fn rayon_sur_dalle() {
        let mut p = Piste::nouvelle();
        p.ajouter_triangles(&dalle(0.21), 1.0);
        let i = p.lancer_rayon(v3(1.0, 0.62, 2.0), v3(1.0, 0.169, 2.0)).expect("impact");
        assert!((i.point.y - 0.21).abs() < 1e-6);
        assert!((i.normale.y - 1.0).abs() < 1e-6);
        assert!(p.lancer_rayon(v3(30.0, 0.62, 2.0), v3(30.0, 0.169, 2.0)).is_none());
    }

    #[test]
    fn rayon_sur_sol_et_le_plus_proche_gagne() {
        let mut p = Piste::nouvelle();
        p.ajouter_sol(0.0, 1.0);
        p.ajouter_triangles(&dalle(0.21), 1.0);
        let i = p.lancer_rayon(v3(0.0, 0.5, 0.0), v3(0.0, -0.5, 0.0)).expect("impact");
        assert!((i.point.y - 0.21).abs() < 1e-6);
        let j = p.lancer_rayon(v3(50.0, 0.5, 0.0), v3(50.0, -0.5, 0.0)).expect("impact");
        assert!(j.point.y.abs() < 1e-6);
    }

    #[test]
    fn rayon_sur_piece_tournee() {
        // dalle locale posée en (100, 5, 0), tournée de 90° autour de y
        let mut p = Piste::nouvelle();
        let r = core::f32::consts::FRAC_1_SQRT_2;
        p.ajouter_piece(&dalle(0.21), [100.0, 5.0, 0.0], [0.0, r, 0.0, r], 1.0);
        let i = p.lancer_rayon(v3(105.0, 5.62, 3.0), v3(105.0, 5.169, 3.0)).expect("impact");
        assert!((i.point.y - 5.21).abs() < 1e-5);
        assert!((i.normale.y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn base_de_rotation_exacte() {
        let r = core::f32::consts::FRAC_1_SQRT_2;
        let b = base_de_rotation([0.0, r, 0.0, -r]);
        // lue dans la mémoire du moteur d'origine pour cette rotation
        assert_eq!(b, Mat3::new(v3(0.0, 0.0, -1.0), v3(0.0, 1.0, 0.0), v3(1.0, 0.0, 0.0)));
    }

    #[test]
    fn bvh_ordre_des_feuilles() {
        // 4 triangles le long de x : la moyenne coupe en deux, les plus grands x d'abord
        let t = |x: f32| [[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0], [x, 0.0, 1.0]];
        let ordre = ordre_bvh(&[t(0.0), t(10.0), t(20.0), t(30.0)]);
        assert_eq!(ordre, vec![3, 2, 1, 0]);
    }
}
