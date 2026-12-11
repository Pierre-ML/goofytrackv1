//! Grandeurs dérivées (vitesse, accélération, vitesse angulaire), CSV et résumé d'une course.

use std::fmt::Write;

use crate::{Commandes, DT, EtatDecode};

/// Une ligne de la course : commandes, état décodé et grandeurs dérivées.
pub struct Ligne {
    pub pas: u32,
    pub commandes: Commandes,
    pub etat: EtatDecode,
    pub v: [f64; 3],
    pub a: [f64; 3],
    pub w: [f64; 3],
}

/// Une course complète d'un scénario.
pub struct Course {
    pub scenario: &'static str,
    pub lignes: Vec<Ligne>,
}

impl Course {
    pub fn nouvelle(scenario: &'static str) -> Self {
        Self { scenario, lignes: Vec::new() }
    }

    /// Ajoute un pas et calcule v, a, w par différences avec le pas précédent.
    /// Pas 0 : v = a = w = 0 ; pas 1 : a = 0 (il faut deux différences pour une accélération).
    pub fn ajouter(&mut self, pas: u32, commandes: Commandes, etat: EtatDecode) {
        let (mut v, mut a, mut w) = ([0.0; 3], [0.0; 3], [0.0; 3]);
        if let Some(p) = self.lignes.last() {
            for i in 0..3 {
                v[i] = (etat.position[i] as f64 - p.etat.position[i] as f64) / DT;
            }
            if pas >= 2 {
                for i in 0..3 {
                    a[i] = (v[i] - p.v[i]) / DT;
                }
            }
            w = vitesse_angulaire(p.etat.quaternion, etat.quaternion);
        }
        self.lignes.push(Ligne { pas, commandes, etat, v, a, w });
    }

    /// Écrit le CSV (séparateur virgule, point décimal, flottants sans perte avec `{:?}`).
    pub fn csv(&self) -> String {
        let mut s = String::from(
            "pas,t,up,right,down,left,reset,x,y,z,qx,qy,qz,qw,vitesse_kmh,vx,vy,vz,ax,ay,az,wx,wy,wz,\
contact0,contact1,contact2,contact3,susp0,susp1,susp2,susp3,vsusp0,vsusp1,vsusp2,vsusp3,\
rot0,rot1,rot2,rot3,glisse0,glisse1,glisse2,glisse3,braquage,fini,checkpoint\n",
        );
        for l in &self.lignes {
            let e = &l.etat;
            let c = l.commandes;
            // t = temps simulé écoulé après ce pas : (pas + 1) ms
            let t = (l.pas as f64 + 1.0) * DT;
            let _ = write!(s, "{},{:?},{},{},{},{},{}", l.pas, t, c.up as u8, c.right as u8, c.down as u8, c.left as u8, c.reset as u8);
            for x in e.position.iter().chain(e.quaternion.iter()) {
                let _ = write!(s, ",{x:?}");
            }
            let _ = write!(s, ",{:?}", e.speed_kmh);
            for x in l.v.iter().chain(l.a.iter()).chain(l.w.iter()) {
                let _ = write!(s, ",{x:?}");
            }
            for j in 0..4 {
                let _ = write!(s, ",{}", e.wheel_contacts[j].is_some() as u8);
            }
            for x in e
                .wheel_suspension_lengths
                .iter()
                .chain(&e.wheel_suspension_velocities)
                .chain(&e.wheel_delta_rotations)
                .chain(&e.wheel_skid_info)
            {
                let _ = write!(s, ",{x:?}");
            }
            let _ = writeln!(s, ",{:?},{},{}", e.steering, e.finish_frames.is_some() as u8, e.next_checkpoint_index);
        }
        s
    }

    /// Texte de résumé de la course (une section par scénario).
    pub fn resume(&self) -> String {
        let mut s = format!("== {} ({} pas)\n", self.scenario, self.lignes.len());
        let vit: Vec<f64> = self.lignes.iter().map(|l| l.etat.speed_kmh as f64).collect();
        let vmax = vit.iter().cloned().fold(f64::MIN, f64::max);
        let vmin = vit.iter().cloned().fold(f64::MAX, f64::min);
        let _ = writeln!(s, "  vitesse max : {vmax:.2} km/h ; vitesse min : {vmin:.2} km/h ; finale : {:.2} km/h", vit.last().copied().unwrap_or(0.0));

        let debut_up = self.lignes.iter().position(|l| l.commandes.up);
        if let Some(d0) = debut_up {
            match self.lignes[d0..].iter().position(|l| l.etat.speed_kmh >= 100.0) {
                Some(k) => {
                    let _ = writeln!(s, "  0 -> 100 km/h : {:.3} s (depuis le premier pas avec up)", k as f64 * DT);
                }
                None => {
                    let _ = writeln!(s, "  0 -> 100 km/h : non atteint");
                }
            }
        }

        // Freinage : depuis le premier pas avec down (hors marche arrière depuis l'arrêt).
        let debut_down = self.lignes.iter().position(|l| l.commandes.down);
        if let (Some(d0), Some(_)) = (debut_down, debut_up) {
            if d0 > 0 && self.lignes[d0].etat.speed_kmh > 1.0 {
                let v0 = self.lignes[d0].etat.speed_kmh;
                // départ : premier pas où la vitesse passe sous 100 km/h (ou le début du freinage)
                let dep = if v0 > 100.0 {
                    d0 + self.lignes[d0..].iter().position(|l| l.etat.speed_kmh <= 100.0).unwrap_or(0)
                } else {
                    d0
                };
                let de = self.lignes[dep].etat.speed_kmh;
                if let Some(fin) = self.lignes[dep..].iter().position(|l| l.etat.speed_kmh <= 0.5) {
                    let fin = dep + fin;
                    let dist: f64 = (dep + 1..=fin)
                        .map(|i| {
                            let (p, q) = (&self.lignes[i - 1].etat.position, &self.lignes[i].etat.position);
                            let (dx, dy, dz) = ((q[0] - p[0]) as f64, (q[1] - p[1]) as f64, (q[2] - p[2]) as f64);
                            (dx * dx + dy * dy + dz * dz).sqrt()
                        })
                        .sum();
                    let _ = writeln!(
                        s,
                        "  freinage {de:.1} -> 0 km/h : {dist:.2} m en {:.3} s (vitesse au début du freinage : {v0:.1} km/h)",
                        (fin - dep) as f64 * DT
                    );
                } else {
                    let _ = writeln!(s, "  freinage : l'arrêt n'est pas atteint (vitesse au début : {v0:.1} km/h)");
                }
            }
        }

        // Rayon de virage en régime établi : moyenne sur les 2 dernières secondes de v_horizontale / |w_y|.
        if self.scenario.starts_with("virage_") {
            let n = self.lignes.len();
            let fin = &self.lignes[n.saturating_sub(2000)..];
            let vh: f64 = fin.iter().map(|l| (l.v[0] * l.v[0] + l.v[2] * l.v[2]).sqrt()).sum::<f64>() / fin.len() as f64;
            let wy: f64 = fin.iter().map(|l| l.w[1].abs()).sum::<f64>() / fin.len() as f64;
            if wy > 1e-6 {
                let _ = writeln!(s, "  rayon de virage (2 dernières s) : {:.2} m (vitesse horizontale {:.2} m/s, lacet {:.4} rad/s)", vh / wy, vh, wy);
            } else {
                let _ = writeln!(s, "  rayon de virage : lacet nul");
            }
        }

        // Braquage max et temps pour l'atteindre depuis la première commande latérale.
        let bmax = self.lignes.iter().map(|l| l.etat.steering.abs()).fold(0.0f32, f32::max);
        let lat = self.lignes.iter().position(|l| l.commandes.left || l.commandes.right);
        if let Some(l0) = lat {
            if bmax > 0.0 {
                let k = self.lignes[l0..].iter().position(|l| l.etat.steering.abs() >= bmax * 0.99).unwrap_or(0);
                let _ = writeln!(
                    s,
                    "  braquage max : {bmax:?} rad ({:.2} deg), atteint (99 %) {:.3} s après la première commande latérale",
                    (bmax as f64).to_degrees(),
                    k as f64 * DT
                );
            } else {
                let _ = writeln!(s, "  braquage max : 0 (aucun braquage mesuré)");
            }
        }
        s
    }
}

/// Vitesse angulaire (repère monde, rad/s) entre deux quaternions [x, y, z, w] successifs.
fn vitesse_angulaire(q0: [f32; 4], q1: [f32; 4]) -> [f64; 3] {
    let a = q0.map(|x| x as f64);
    let b = q1.map(|x| x as f64);
    // rotation relative monde : r = q1 * conj(q0)
    let (ax, ay, az, aw) = (-a[0], -a[1], -a[2], a[3]);
    let (bx, by, bz, bw) = (b[0], b[1], b[2], b[3]);
    let mut r = [
        bw * ax + bx * aw + by * az - bz * ay,
        bw * ay - bx * az + by * aw + bz * ax,
        bw * az + bx * ay - by * ax + bz * aw,
        bw * aw - bx * ax - by * ay - bz * az,
    ];
    if r[3] < 0.0 {
        r = r.map(|x| -x);
    }
    let sin_demi = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
    if sin_demi < 1e-15 {
        return [0.0; 3];
    }
    let angle = 2.0 * sin_demi.atan2(r[3]);
    let k = angle / sin_demi / DT;
    [r[0] * k, r[1] * k, r[2] * k]
}
