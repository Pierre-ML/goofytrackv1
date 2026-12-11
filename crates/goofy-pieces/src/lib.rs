//! Pièces standard de Killer Loop refaites pour Godot : mêmes dimensions que les pièces d'origine
//! (grille de 5 m, dalles de 20 m, dessus roulant à 0,21 m, bords jusqu'à 0,94 m, mêmes raccords),
//! mais géométrie écrite ici : dalles, profil de bord et portique sont décrits à la main
//! (voir `geometrie.rs`). Les chiffres viennent de mesures au rayon sur les pièces d'origine
//! (test `strox/ref/tests/pieces_standard.rs`) ; aucun triangle n'est copié.
//!
//! Repère d'une pièce : origine au centre de la dalle de 20 m (x et z de -10 à 10), dessus roulant à
//! y = 0,21 m, dessous à y = -0,00067 m ; les pièces larges (65, 74, 91) s'étendent jusqu'à x = 26,57 m.

pub mod familles;
pub mod geometrie;
pub mod glb;

pub use geometrie::{Materiau, Triangle};

/// Une pièce : collision, détecteur, décalage de départ et nom du maillage d'affichage.
#[derive(Clone, Debug)]
pub struct Piece {
    /// Triangles de collision, repère de la pièce.
    pub triangles: Vec<[[f32; 3]; 3]>,
    /// Genre (0 point de passage, 1 arrivée), centre, taille (côtés entiers), repère de la pièce.
    pub detecteur: Option<(i32, [f32; 3], [f32; 3])>,
    /// Décalage de départ de la voiture (repère de la pièce).
    pub depart: Option<[f32; 3]>,
    /// `"pieces/pieces.glb#<NomDuMaillage>"`.
    pub affichage: String,
}

/// Pièces de Killer Loop (geometrie.rs).
pub const IDENTIFIANTS_KILLER_LOOP: [u32; 6] = [10, 11, 12, 65, 74, 91];

/// Identifiants de toutes les pièces refaites : Killer Loop puis les familles des pistes officielles.
pub fn identifiants() -> Vec<u32> {
    let mut v = IDENTIFIANTS_KILLER_LOOP.to_vec();
    for f in &familles::FAMILLES {
        for &id in f.ids {
            if !v.contains(&id) {
                v.push(id);
            }
        }
    }
    v
}

/// Nom du maillage d'affichage d'une pièce.
pub fn nom(id: u32) -> Option<&'static str> {
    if !IDENTIFIANTS_KILLER_LOOP.contains(&id) {
        return familles::famille(id).and_then(|f| (f.nom)(id));
    }
    Some(match id {
        10 => "Route",
        11 => "TuilePleine",
        12 => "Angle",
        65 => "PointDePassage",
        74 => "Arrivee",
        91 => "DepartLarge",
        _ => return None,
    })
}

/// La pièce standard `id` (10, 11, 12, 65, 74 ou 91) ; `None` pour un autre identifiant.
pub fn piece(id: u32) -> Option<Piece> {
    if !IDENTIFIANTS_KILLER_LOOP.contains(&id) {
        let f = familles::famille(id)?;
        let nom = (f.nom)(id)?;
        let solide = (f.solide)(id)?;
        return Some(Piece { triangles: solide.iter().map(|(_, t)| *t).collect(), detecteur: (f.detecteur)(id), depart: (f.depart)(id), affichage: format!("pieces/pieces.glb#{nom}") });
    }
    let nom = nom(id)?;
    let solide = geometrie::solide(id)?;
    let detecteur = match id {
        65 => Some((0, [10.0, 2.2, 0.0], [30.6, 3.8, 1.0])),
        74 => Some((1, [10.0, 2.2, 0.0], [30.6, 3.8, 2.0])),
        _ => None,
    };
    let depart = (id == 91).then_some([-10.0, 0.35, 1.35]);
    Some(Piece { triangles: solide.iter().map(|(_, t)| *t).collect(), detecteur, depart, affichage: format!("pieces/pieces.glb#{nom}") })
}

/// Maillage d'affichage : la collision et des décors (ligne de départ, d'arrivée), groupés par matériau.
pub fn affichage(id: u32) -> Option<Vec<(Materiau, Vec<Triangle>)>> {
    let tout = if IDENTIFIANTS_KILLER_LOOP.contains(&id) {
        let mut t = geometrie::solide(id)?;
        t.extend(geometrie::decor(id));
        t
    } else {
        let f = familles::famille(id)?;
        let mut t = (f.solide)(id)?;
        t.extend((f.decor)(id));
        t
    };
    let mut groupes: Vec<(Materiau, Vec<Triangle>)> = Vec::new();
    for (m, t) in tout {
        match groupes.iter_mut().find(|g| g.0 == m) {
            Some(g) => g.1.push(t),
            None => groupes.push((m, vec![t])),
        }
    }
    Some(groupes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_pieces() {
        for id in identifiants() {
            let p = piece(id).unwrap();
            assert!(!p.triangles.is_empty());
            assert!(p.affichage.starts_with("pieces/pieces.glb#"));
        }
        assert!(piece(1).is_none());
    }

    #[test]
    fn boites_et_dessus() {
        let attendu: [(u32, [f32; 3], [f32; 3]); 6] = [
            (10, [-10.0, 0.0, -10.0], [6.5667, 0.942, 10.0]),
            (11, [-10.0, 0.0, -10.0], [10.0, 0.942, 10.0]),
            (12, [-6.5667, 0.0, -6.5667], [10.0, 0.942, 10.0]),
            (65, [-6.5667, 0.0, -10.0], [26.5667, 4.9149, 10.0]),
            (74, [-6.5667, 0.0, -10.0], [26.5667, 4.9149, 10.0]),
            (91, [-6.5667, 0.0, -10.0], [26.5667, 0.942, 10.0]),
        ];
        for (id, mn, mx) in attendu {
            let p = piece(id).unwrap();
            let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]);
            for t in &p.triangles {
                for v in t {
                    for k in 0..3 {
                        a[k] = a[k].min(v[k]);
                        b[k] = b[k].max(v[k]);
                    }
                }
            }
            for k in 0..3 {
                assert!((a[k] - mn[k]).abs() < 0.01 + if k == 1 { 0.01 } else { 0.0 }, "pièce {id} min {k} : {}", a[k]);
                assert!((b[k] - mx[k]).abs() < 0.01, "pièce {id} max {k} : {}", b[k]);
            }
        }
    }

    #[test]
    fn detecteurs_et_depart() {
        assert_eq!(piece(65).unwrap().detecteur, Some((0, [10.0, 2.2, 0.0], [30.6, 3.8, 1.0])));
        assert_eq!(piece(74).unwrap().detecteur.unwrap().0, 1);
        assert_eq!(piece(91).unwrap().depart, Some([-10.0, 0.35, 1.35]));
        assert!(piece(10).unwrap().detecteur.is_none());
    }
}
