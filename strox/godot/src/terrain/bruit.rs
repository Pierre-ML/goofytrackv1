//! Bruit déterministe, écrit ici : un bruit de valeur sur un réseau d'entiers dont chaque nœud est une fonction de
//! hachage de ses coordonnées et de la graine. Aucune horloge, aucune source aléatoire du système : mêmes entrées,
//! mêmes nombres, à chaque chargement.

/// Hachage de trois entiers (mélange de bits de type « murmur »).
pub fn hache(a: i32, b: i32, graine: u32) -> u32 {
    let mut h = graine.wrapping_mul(0x9E37_79B1) ^ (a as u32).wrapping_mul(0x27D4_EB2D) ^ (b as u32).wrapping_mul(0x1656_67B1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^ (h >> 16)
}

/// Un générateur de nombres pseudo-aléatoires (xorshift) amorcé par le hachage d'une cellule : le tirage d'une cellule
/// ne dépend pas de l'ordre dans lequel on visite les cellules.
pub struct Hasard(u32);

impl Hasard {
    pub fn nouveau(graine: u32, a: i32, b: i32) -> Hasard {
        let h = hache(a, b, graine);
        Hasard(if h == 0 { 0x1234_5678 } else { h })
    }

    /// Un nombre dans [0, 1[.
    pub fn suivant(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / 16_777_216.0
    }

    /// Un nombre dans [a, b[.
    pub fn entre(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.suivant()
    }
}

/// Un bruit de valeur (une graine = un bruit différent).
#[derive(Clone, Copy, Debug)]
pub struct Bruit {
    graine: u32,
}

impl Bruit {
    pub fn nouveau(graine: u32) -> Bruit {
        Bruit { graine }
    }

    fn noeud(&self, ix: i32, iz: i32) -> f32 {
        hache(ix, iz, self.graine) as f32 / 2_147_483_648.0 - 1.0
    }

    /// Bruit de valeur lissé (courbe de degré cinq), dans [-1, 1].
    pub fn valeur(&self, x: f32, z: f32) -> f32 {
        let (fx, fz) = (x.floor(), z.floor());
        let (ix, iz) = (fx as i32, fz as i32);
        let (tx, tz) = (x - fx, z - fz);
        let lisse = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let (u, v) = (lisse(tx), lisse(tz));
        let (a, b) = (self.noeud(ix, iz), self.noeud(ix + 1, iz));
        let (c, d) = (self.noeud(ix, iz + 1), self.noeud(ix + 1, iz + 1));
        let bas = a + (b - a) * u;
        let haut = c + (d - c) * u;
        bas + (haut - bas) * v
    }

    /// Les coordonnées de l'octave `k` : pivotées et décalées pour que les octaves ne s'alignent pas sur le réseau.
    fn octave(x: f32, z: f32, k: u32) -> (f32, f32) {
        let f = 2.0f32.powi(k as i32);
        let (x, z) = (x * f, z * f);
        (0.8 * x - 0.6 * z + 37.1 * k as f32, 0.6 * x + 0.8 * z - 11.7 * k as f32)
    }

    /// Somme d'octaves (chacune de moitié moins d'amplitude, de fréquence double), normalisée dans [-1, 1].
    pub fn fbm(&self, x: f32, z: f32, octaves: u32) -> f32 {
        let (mut somme, mut amplitude, mut total) = (0.0, 1.0, 0.0);
        for k in 0..octaves {
            let (ox, oz) = Self::octave(x, z, k);
            somme += amplitude * self.valeur(ox, oz);
            total += amplitude;
            amplitude *= 0.5;
        }
        somme / total
    }

    /// Bruit « à crêtes » dans [0, 1] : des arêtes vives (1 - |bruit|, chaque octave pesée par la précédente), pour
    /// les chaînes de montagnes.
    pub fn crete(&self, x: f32, z: f32, octaves: u32) -> f32 {
        let (mut somme, mut amplitude, mut total, mut poids) = (0.0, 1.0, 0.0, 1.0);
        for k in 0..octaves {
            let (ox, oz) = Self::octave(x, z, k);
            let n = 1.0 - self.valeur(ox, oz).abs();
            let n = n * n;
            somme += amplitude * n * poids;
            total += amplitude;
            poids = (n * 1.6).clamp(0.2, 1.0);
            amplitude *= 0.5;
        }
        somme / total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valeurs_fixes_et_bornees() {
        let b = Bruit::nouveau(7);
        for i in 0..2000 {
            let (x, z) = (i as f32 * 3.7 - 3000.0, i as f32 * -1.3 + 500.0);
            assert_eq!(b.fbm(x, z, 5), b.fbm(x, z, 5));
            assert!((-1.0..=1.0).contains(&b.valeur(x, z)));
            assert!((-1.0..=1.0).contains(&b.fbm(x, z, 5)));
            assert!((0.0..=1.0).contains(&b.crete(x, z, 6)), "crête {}", b.crete(x, z, 6));
        }
        assert_ne!(Bruit::nouveau(1).valeur(3.3, 4.4), Bruit::nouveau(2).valeur(3.3, 4.4));
    }

    #[test]
    fn hasard_reproductible() {
        let (mut a, mut b) = (Hasard::nouveau(5, 3, -4), Hasard::nouveau(5, 3, -4));
        for _ in 0..100 {
            let v = a.suivant();
            assert_eq!(v, b.suivant());
            assert!((0.0..1.0).contains(&v));
        }
    }
}
