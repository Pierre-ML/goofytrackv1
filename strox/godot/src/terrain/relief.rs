//! Le relief et les couleurs du terrain : des collines, puis un anneau de montagnes, puis un second massif plus
//! loin, tout cela au-delà de l'emprise de la piste. Le relief est une fonction `hauteur(x, z)` du plan (mètres) :
//! le sol, les arbres et les rochers l'interrogent tous.
//!
//! Le style s'inspire de celui du mod (herbe, roche et neige selon la pente et l'altitude ; neige en hiver ; sable
//! et roche rouge rayée dans le désert ; garrigue et calcaire à la Riviera) mais la géométrie est la nôtre.

use super::bruit::Bruit;

/// Distance minimale entre la piste et tout ce que dessine le terrain, en mètres.
pub const MARGE: f32 = 30.0;
/// Le relief commence à cette distance de l'emprise (il vaut exactement 0 en deçà).
const DEBUT_RELIEF: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environnement {
    Ete,
    Hiver,
    Desert,
    Riviera,
}

impl Environnement {
    pub fn depuis_nom(nom: &str) -> Option<Environnement> {
        match nom.trim().to_lowercase().as_str() {
            "ete" | "été" | "summer" => Some(Environnement::Ete),
            "hiver" | "winter" => Some(Environnement::Hiver),
            "desert" | "désert" => Some(Environnement::Desert),
            "riviera" => Some(Environnement::Riviera),
            _ => None,
        }
    }
}

/// Le rectangle de la piste vu de dessus (plan xz), en mètres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emprise {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl Emprise {
    /// Distance du point (x, z) au rectangle (0 dedans).
    pub fn distance(&self, x: f32, z: f32) -> f32 {
        let dx = (self.min[0] - x).max(x - self.max[0]).max(0.0);
        let dz = (self.min[1] - z).max(z - self.max[1]).max(0.0);
        dx.hypot(dz)
    }

    pub fn agrandie(&self, marge: f32) -> Emprise {
        Emprise { min: [self.min[0] - marge, self.min[1] - marge], max: [self.max[0] + marge, self.max[1] + marge] }
    }
}

pub fn lisse(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn melange(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Une couleur d'affichage (sRGB) en couleur linéaire de sommet.
pub fn lineaire(c: [f32; 3]) -> [f32; 3] {
    let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    [f(c[0]), f(c[1]), f(c[2])]
}

/// Les grandeurs qui changent d'un environnement à l'autre.
struct Reglages {
    collines: f32,
    montagnes: f32,
    massif: f32,
    /// Altitude de la neige (très grande : pas de neige).
    neige: f32,
    /// Montagnes en buttes à sommet plat (désert).
    terrasses: bool,
}

impl Reglages {
    fn de(env: Environnement) -> Reglages {
        match env {
            Environnement::Ete => Reglages { collines: 18.0, montagnes: 460.0, massif: 780.0, neige: 560.0, terrasses: false },
            Environnement::Hiver => Reglages { collines: 14.0, montagnes: 500.0, massif: 820.0, neige: -1000.0, terrasses: false },
            Environnement::Desert => Reglages { collines: 12.0, montagnes: 300.0, massif: 520.0, neige: 1.0e9, terrasses: true },
            Environnement::Riviera => Reglages { collines: 24.0, montagnes: 380.0, massif: 620.0, neige: 1.0e9, terrasses: false },
        }
    }
}

pub struct Relief {
    pub env: Environnement,
    pub emprise: Emprise,
    reglages: Reglages,
    collines: Bruit,
    detail: Bruit,
    large: Bruit,
    chaine: Bruit,
    massif: Bruit,
    taches: Bruit,
}

impl Relief {
    pub fn nouveau(env: Environnement, emprise: Emprise, graine: u32) -> Relief {
        let g = |k: u32| Bruit::nouveau(graine.wrapping_add(k.wrapping_mul(0x632B_E5AB)));
        Relief {
            env,
            emprise,
            reglages: Reglages::de(env),
            collines: g(1),
            detail: g(2),
            large: g(3),
            chaine: g(4),
            massif: g(5),
            taches: g(6),
        }
    }

    /// La hauteur du terrain en (x, z), en mètres au-dessus du sol plat (y = 0). Toujours >= 0, et exactement 0 à
    /// moins de `DEBUT_RELIEF` mètres de l'emprise de la piste.
    pub fn hauteur(&self, x: f32, z: f32) -> f32 {
        let d = self.emprise.distance(x, z);
        if d <= DEBUT_RELIEF {
            return 0.0;
        }
        let r = &self.reglages;
        // des collines douces tout autour
        let e1 = lisse(DEBUT_RELIEF, 300.0, d);
        let c = 0.5 + 0.5 * self.collines.fbm(x / 260.0, z / 260.0, 4);
        let mut h = (r.collines * e1 * (c * c * 1.3 + 0.12 * self.detail.fbm(x / 35.0, z / 35.0, 3) * e1)).max(0.0);
        if self.env == Environnement::Desert {
            // dunes allongées : des ondulations d'une même direction, modulées par un bruit lent
            let onde = 0.5 + 0.5 * ((0.8 * x + 0.6 * z) / 38.0 + 5.0 * self.collines.valeur(x / 300.0, z / 300.0)).sin();
            h += 5.0 * e1 * onde;
        }
        // l'anneau de montagnes : il commence plus ou moins loin selon l'endroit (le bruit lent y ouvre des vallées)
        let lent = self.large.fbm(x / 1500.0, z / 1500.0, 2);
        let e2 = lisse(420.0, 1150.0, d + 320.0 * lent);
        if e2 > 0.0 {
            let k = self.chaine.crete(x / 1000.0, z / 1000.0, 6);
            let masse = 0.5 + 0.5 * self.collines.fbm(x / 700.0 + 9.0, z / 700.0, 3);
            let mut m = (0.3 * masse + 0.7 * k) * e2.powf(1.3);
            if r.terrasses {
                m = terrasse(m, 5.0);
            }
            h += r.montagnes * m;
        }
        // un second massif, plus haut, derrière (la ligne d'horizon)
        let lent2 = self.large.fbm(x / 2600.0 + 40.0, z / 2600.0, 2);
        let e3 = lisse(1500.0, 2700.0, d + 600.0 * lent2);
        if e3 > 0.0 {
            let k = self.massif.crete(x / 2200.0, z / 2200.0, 5);
            let mut m = (0.2 + 0.8 * k) * e3;
            if r.terrasses {
                m = terrasse(m, 4.0);
            }
            h += r.massif * m;
        }
        // loin de tout, le relief retombe doucement
        h * (1.0 - 0.85 * lisse(3000.0, 3700.0, d))
    }

    /// La normale du terrain en (x, z) par différences finies.
    pub fn normale(&self, x: f32, z: f32) -> [f32; 3] {
        let e = 3.0;
        let dx = self.hauteur(x + e, z) - self.hauteur(x - e, z);
        let dz = self.hauteur(x, z + e) - self.hauteur(x, z - e);
        let n = (dx * dx + dz * dz + 4.0 * e * e).sqrt();
        [-dx / n, 2.0 * e / n, -dz / n]
    }

    /// La couleur linéaire du sol en (x, z), d'après l'altitude `alt` (m) et la pente `pente` (0 plat, 1 vertical).
    pub fn couleur(&self, x: f32, z: f32, alt: f32, pente: f32) -> [f32; 3] {
        let patch = 0.5 + 0.5 * self.taches.fbm(x / 60.0, z / 60.0, 3);
        let grain = self.taches.valeur(x / 7.0 + 100.0, z / 7.0);
        let bruit_alt = 60.0 * self.taches.fbm(x / 180.0 + 50.0, z / 180.0, 2);
        let roche_pente = lisse(0.12, 0.36, pente + 0.03 * grain);
        let c = match self.env {
            Environnement::Ete => {
                let herbe = melange([0.20, 0.40, 0.14], [0.28, 0.47, 0.17], patch);
                let herbe = melange(herbe, [0.37, 0.43, 0.24], lisse(150.0, 480.0, alt + bruit_alt));
                let roche = melange([0.47, 0.45, 0.40], [0.60, 0.59, 0.56], lisse(350.0, 800.0, alt));
                let roche_alt = 0.7 * lisse(450.0, 750.0, alt + bruit_alt);
                let c = melange(herbe, roche, roche_pente.max(roche_alt));
                let neige = lisse(self.reglages.neige - 70.0, self.reglages.neige + 70.0, alt + bruit_alt) * (1.0 - lisse(0.4, 0.75, pente));
                melange(c, [0.93, 0.95, 0.98], neige)
            }
            Environnement::Hiver => {
                let neige = melange([0.92, 0.95, 0.99], [0.84, 0.90, 0.97], patch * 0.8);
                let roche = melange([0.40, 0.45, 0.55], [0.62, 0.68, 0.76], lisse(200.0, 700.0, alt));
                melange(neige, roche, lisse(0.28, 0.55, pente + 0.04 * grain) * 0.9)
            }
            Environnement::Desert => {
                let sable = melange([0.80, 0.66, 0.44], [0.73, 0.57, 0.37], patch);
                // bandes de roche par altitude
                let bande = (alt / 24.0 + 0.5 * self.taches.fbm(x / 400.0, z / 400.0, 2)).rem_euclid(3.0);
                let strates = [[0.74, 0.44, 0.27], [0.62, 0.34, 0.22], [0.80, 0.52, 0.32]];
                let (i, t) = (bande.floor() as usize % 3, lisse(0.35, 0.65, bande.fract()));
                let roche = melange(strates[i], strates[(i + 1) % 3], t);
                let roche = melange(roche, [0.84, 0.62, 0.42], lisse(250.0, 600.0, alt));
                melange(sable, roche, roche_pente.max(0.8 * lisse(30.0, 110.0, alt + bruit_alt * 0.4)))
            }
            Environnement::Riviera => {
                let garrigue = melange([0.38, 0.42, 0.22], [0.46, 0.47, 0.27], patch);
                let roche = melange([0.72, 0.69, 0.62], [0.60, 0.48, 0.36], lisse(0.2, 0.6, pente + 0.1 * grain));
                melange(garrigue, roche, roche_pente.max(0.8 * lisse(300.0, 600.0, alt + bruit_alt)))
            }
        };
        // un grain très fin pour casser les aplats
        let g = 1.0 + 0.05 * grain;
        lineaire([c[0] * g, c[1] * g, c[2] * g])
    }

    /// La limite des arbres : altitude (m) au-dessus de laquelle il n'y en a plus.
    pub fn limite_arbres(&self) -> f32 {
        match self.env {
            Environnement::Ete => 420.0,
            Environnement::Hiver => 360.0,
            Environnement::Desert => 0.0,
            Environnement::Riviera => 380.0,
        }
    }

    /// Bruit de densité des forêts (-1 à 1) : des bosquets de quelques centaines de mètres.
    pub fn bosquet(&self, x: f32, z: f32) -> f32 {
        self.taches.fbm(x / 150.0 + 300.0, z / 150.0 - 80.0, 3)
    }
}

/// Palier en escalier adouci : `n` marches sur [0, 1], pour les buttes du désert.
fn terrasse(m: f32, n: f32) -> f32 {
    let s = m * n;
    let (e, f) = (s.floor(), s - s.floor());
    (e + lisse(0.55, 0.9, f)) / n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plat_pres_de_la_piste_et_positif_ailleurs() {
        let emprise = Emprise { min: [-150.0, -150.0], max: [150.0, 150.0] };
        for env in [Environnement::Ete, Environnement::Hiver, Environnement::Desert, Environnement::Riviera] {
            let r = Relief::nouveau(env, emprise, 42);
            let mut haut: f32 = 0.0;
            for i in 0..4000 {
                let (x, z) = ((i % 80) as f32 * 90.0 - 3600.0, (i / 80) as f32 * 140.0 - 3500.0);
                let h = r.hauteur(x, z);
                assert!(h >= 0.0 && h.is_finite());
                if emprise.distance(x, z) <= DEBUT_RELIEF {
                    assert_eq!(h, 0.0);
                }
                haut = haut.max(h);
            }
            assert!(haut > 150.0, "{env:?} : relief trop plat ({haut} m)");
        }
    }
}
