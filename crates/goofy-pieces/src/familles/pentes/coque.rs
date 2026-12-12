//! Pentes en coque courbe (98, 142, 143, 144, 156) : un profil en facettes plates dans le plan (z, hauteur),
//! balayé sur la largeur de la route. Chaque sommet du profil porte sa normale (vers l'air), le décalage des
//! murs de bord par mètre de surélévation (le long de la normale dans les courbes : leur hauteur verticale
//! grandit avec la pente, comme dans l'original) et son point du dessous.

use super::dalle::{Fond, Pente, Sortie, Tri};
use crate::Materiau;

pub struct Coque {
    pub x0: f64,
    pub x1: f64,
    pub mur_g: bool,
    pub mur_d: bool,
    /// Sommets du dessus de la route au centre : (z, hauteur), du bout plat (z = 10) vers le bout raide.
    pub sommets: Vec<[f64; 2]>,
    /// Normale unitaire (z, hauteur) de chaque sommet, orientée vers l'air.
    pub normales: Vec<[f64; 2]>,
    /// Décalage (z, hauteur) du dessus du mur par mètre de surélévation du profil de mur, à chaque sommet.
    pub murs: Vec<[f64; 2]>,
    /// Point (z, hauteur) du dessous sous chaque sommet.
    pub dessous: Vec<[f64; 2]>,
    /// Dessous plat (144) : faces du dessous tournées vers le bas.
    pub plein: bool,
    /// Largeur des bandes de bord (matériau de bord) le long de x0 et x1, 0 sans bandes (142).
    pub bandes: f64,
}

impl Coque {
    pub fn solide(&self) -> Vec<Tri> {
        let forme = Pente { x0: self.x0, x1: self.x1, mur_g: self.mur_g, mur_d: self.mur_d, profil: Vec::new(), fond: Fond::Dalle };
        let mut xs = forme.coupes();
        if self.bandes > 0.0 {
            xs.insert(1, self.x0 + self.bandes);
            xs.insert(xs.len() - 1, self.x1 - self.bandes);
        }
        let n = self.sommets.len();
        let (s, nm, mu, de) = (&self.sommets, &self.normales, &self.murs, &self.dessous);
        let haut = |k: usize, x: f64| -> [f64; 3] {
            let w = forme.mur(x);
            [x, s[k][1] + w * mu[k][1], s[k][0] + w * mu[k][0]]
        };
        let bas = |k: usize, x: f64| -> [f64; 3] { [x, de[k][1], de[k][0]] };
        let bande = |xa: f64, xb: f64| self.bandes > 0.0 && (xb <= self.x0 + self.bandes + 1e-9 || xa >= self.x1 - self.bandes - 1e-9);
        let mut o = Sortie::new();
        let vers = |a: usize, b: usize, signe: f64| [0.0, signe * (nm[a][1] + nm[b][1]), signe * (nm[a][0] + nm[b][0])];
        for k in 0..n - 1 {
            for c in xs.windows(2) {
                let (xa, xb) = (c[0], c[1]);
                let m = if forme.mur(xa) > 0.0 || forme.mur(xb) > 0.0 || bande(xa, xb) { Materiau::Bord } else { Materiau::Route };
                o.quad(m, haut(k, xa), haut(k, xb), haut(k + 1, xb), haut(k + 1, xa), vers(k, k + 1, 1.0));
            }
            let m = Materiau::Route;
            let dessous = if self.plein { [0.0, -1.0, 0.0] } else { vers(k, k + 1, -1.0) };
            o.quad(m, bas(k, self.x0), bas(k, self.x1), bas(k + 1, self.x1), bas(k + 1, self.x0), dessous);
            for (x, v) in [(self.x0, -1.0), (self.x1, 1.0)] {
                o.quad(m, bas(k, x), bas(k + 1, x), haut(k + 1, x), haut(k, x), [v, 0.0, 0.0]);
            }
        }
        // extrémités : du point du dessous au dessus (et au dessus des murs) du sommet
        for (k, signe) in [(0, -1.0), (n - 1, 1.0)] {
            let (a, b) = if k == 0 { (0, 1) } else { (n - 2, n - 1) };
            let (dz, dh) = (s[b][0] - s[a][0], s[b][1] - s[a][1]);
            for c in xs.windows(2) {
                o.quad(Materiau::Route, bas(k, c[0]), bas(k, c[1]), haut(k, c[1]), haut(k, c[0]), [0.0, signe * dh, signe * dz]);
            }
        }
        o.tris
    }
}
