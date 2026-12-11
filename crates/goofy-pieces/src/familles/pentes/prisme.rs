//! Solides « dessus en triangles » : un maillage plan en (x, z) dont chaque sommet porte une hauteur, fermé
//! par un dessous plat et des flancs verticaux sur le contour. Sert aux rampes, coins et triangles.

use super::dalle::{EP, Fond, Sortie, Tri};
use crate::Materiau;

/// Sommet du dessus : (x, hauteur, z).
pub type Sommet = [f64; 3];

/// Clé d'arête en plan (x, z), arrondie au micromètre.
fn cle(a: Sommet, b: Sommet) -> ((i64, i64), (i64, i64)) {
    let k = |p: Sommet| ((p[0] * 1e6).round() as i64, (p[2] * 1e6).round() as i64);
    let (ka, kb) = (k(a), k(b));
    if ka <= kb { (ka, kb) } else { (kb, ka) }
}

/// Extrude des triangles de dessus : le dessous est plat (`Fond::Plein`) ou parallèle au dessus, à `EP` en dessous (`Fond::Dalle`).
pub fn extruder(dessus: &[[Sommet; 3]], fond: &Fond, m: Materiau) -> Vec<Tri> {
    let bas = |p: Sommet| -> Sommet {
        match fond {
            Fond::Dalle => [p[0], p[1] - EP, p[2]],
            Fond::Plein(y) => [p[0], *y, p[2]],
        }
    };
    let mut s = Sortie::new();
    let mut aretes: Vec<(((i64, i64), (i64, i64)), usize, [Sommet; 2])> = Vec::new();
    for t in dessus {
        s.tri(m, t[0], t[1], t[2], [0.0, 1.0, 0.0]);
        s.tri(m, bas(t[0]), bas(t[1]), bas(t[2]), [0.0, -1.0, 0.0]);
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let c = cle(a, b);
            match aretes.iter_mut().find(|e| e.0 == c) {
                Some(e) => e.1 += 1,
                None => aretes.push((c, 1, [a, b])),
            }
        }
    }
    // flancs : arêtes qui n'appartiennent qu'à un triangle, normale vers l'extérieur du triangle
    for (_, n, [a, b]) in aretes {
        if n != 1 {
            continue;
        }
        let t = dessus.iter().find(|t| (0..3).any(|k| cle(t[k], t[(k + 1) % 3]) == cle(a, b))).unwrap();
        let centre = [(t[0][0] + t[1][0] + t[2][0]) / 3.0, (t[0][2] + t[1][2] + t[2][2]) / 3.0];
        let milieu = [(a[0] + b[0]) / 2.0, (a[2] + b[2]) / 2.0];
        let vers = [milieu[0] - centre[0], 0.0, milieu[1] - centre[1]];
        s.quad(Materiau::Route, bas(a), bas(b), b, a, vers);
    }
    s.tris
}
