//! Le véhicule à rayons (`btRaycastVehicle` de Bullet 2.82, `ROLLING_INFLUENCE_FIX` actif,
//! axes droite/haut/avant = x/y/z) : suspension par lancer de rayon, frottement latéral par
//! contrainte bilatérale, moteur et frein par impulsions, appliqués directement aux vitesses
//! du châssis après l'intégration.

use crate::corps::Corps;
use crate::maths::{Mat3, Quaternion, Transform, V3, musl};
use crate::piste::Piste;
use crate::reglages::ReglagesRoue;

/// `sideFrictionStiffness2`.
const RAIDEUR_LATERALE: f32 = 1.0;

/// Une roue (`btWheelInfo`) : réglages et état.
#[derive(Clone, Debug)]
pub struct Roue {
    pub attache: V3,
    pub direction: V3,
    pub essieu: V3,
    pub r: ReglagesRoue,
    // --- RaycastInfo ---
    pub normale_contact: V3,
    pub point_contact: V3,
    pub longueur_suspension: f32,
    pub point_dur: V3,
    pub direction_monde: V3,
    pub essieu_monde: V3,
    pub en_contact: bool,
    // --- état ---
    pub base_monde: Mat3,
    pub braquage: f32,
    pub rotation: f32,
    pub delta_rotation: f32,
    pub force_moteur: f32,
    pub frein: f32,
    pub vitesse_suspension: f32,
    pub inv_contact_suspension: f32,
    pub force_suspension: f32,
    pub glissement: f32,
}

impl Roue {
    pub fn nouvelle(r: ReglagesRoue) -> Roue {
        Roue {
            attache: V3::de(r.attache),
            direction: V3::de(r.direction),
            essieu: V3::de(r.essieu),
            r,
            normale_contact: V3::ZERO,
            point_contact: V3::ZERO,
            longueur_suspension: 0.0,
            point_dur: V3::ZERO,
            direction_monde: V3::ZERO,
            essieu_monde: V3::ZERO,
            en_contact: false,
            base_monde: Mat3::IDENTITE,
            braquage: 0.0,
            rotation: 0.0,
            delta_rotation: 0.0,
            force_moteur: 0.0,
            frein: 0.0,
            vitesse_suspension: 0.0,
            inv_contact_suspension: 1.0,
            force_suspension: 0.0,
            glissement: 1.0,
        }
    }

    /// `updateWheelTransformsWS`.
    fn maj_monde(&mut self, t: &Transform) {
        self.en_contact = false;
        self.point_dur = t.applique(self.attache);
        self.direction_monde = t.base.mul_v(self.direction);
        self.essieu_monde = t.base.mul_v(self.essieu);
    }

    /// `updateWheelTransform` (seule la base sert à la physique : son axe x = essieu braqué).
    fn maj_transform(&mut self, t: &Transform) {
        self.maj_monde(t);
        let haut = -self.direction_monde;
        let droite = self.essieu_monde;
        let avant = haut.cross(droite).normalise();
        let braquage = Mat3::depuis_quaternion(axe_angle(haut, self.braquage));
        let rotation = Mat3::depuis_quaternion(axe_angle(droite, -self.rotation));
        let base2 = Mat3::new(
            V3 { x: droite.x, y: avant.x, z: haut.x },
            V3 { x: droite.y, y: avant.y, z: haut.y },
            V3 { x: droite.z, y: avant.z, z: haut.z },
        );
        self.base_monde = braquage.mul_m(&rotation).mul_m(&base2);
    }
}

/// `btQuaternion(axis, angle)` avec le `sinf`/`cosf` de musl, comme le wasm d'origine : la
/// rotation de la roue (`m_rotation`) grandit sans cesse, et la libm de la plateforme s'écarte
/// alors d'un ulp de celle de musl (écart mesuré sur la direction des roues).
fn axe_angle(axe: V3, angle: f32) -> Quaternion {
    let d = axe.length();
    let s = musl::sinf(angle * 0.5) / d;
    Quaternion::new(axe.x * s, axe.y * s, axe.z * s, musl::cosf(angle * 0.5))
}

/// Le véhicule : 4 roues et les tableaux de travail du frottement.
#[derive(Clone, Debug)]
pub struct Vehicule {
    pub roues: Vec<Roue>,
    /// `m_currentVehicleSpeedKmHour` (signée).
    pub vitesse_kmh: f32,
    pub essieux: Vec<V3>,
    pub avants: Vec<V3>,
    pub impulsions_avant: Vec<f32>,
    pub impulsions_cote: Vec<f32>,
}

impl Vehicule {
    pub fn nouveau(roues: &[ReglagesRoue], t: &Transform) -> Vehicule {
        let mut v = Vehicule {
            roues: roues.iter().map(|r| Roue::nouvelle(*r)).collect(),
            vitesse_kmh: 0.0,
            essieux: vec![V3::ZERO; roues.len()],
            avants: vec![V3::ZERO; roues.len()],
            impulsions_avant: vec![0.0; roues.len()],
            impulsions_cote: vec![0.0; roues.len()],
        };
        for r in &mut v.roues {
            r.maj_transform(t);
        }
        v
    }

    /// `rayCast` d'une roue.
    fn lancer(roue: &mut Roue, corps: &Corps, piste: &Piste) {
        roue.maj_monde(&corps.transform);
        let longueur = roue.r.longueur_repos + roue.r.rayon;
        let vecteur = roue.direction_monde * longueur;
        let depart = roue.point_dur;
        roue.point_contact = depart + vecteur;
        let arrivee = roue.point_contact;
        match piste.lancer_rayon(depart, arrivee) {
            Some(impact) => {
                roue.normale_contact = impact.normale;
                roue.en_contact = true;
                let distance = impact.fraction * longueur;
                roue.longueur_suspension = distance - roue.r.rayon;
                let min = roue.r.longueur_repos - roue.r.course_max_cm * 0.01;
                let max = roue.r.longueur_repos + roue.r.course_max_cm * 0.01;
                if roue.longueur_suspension < min {
                    roue.longueur_suspension = min;
                }
                if roue.longueur_suspension > max {
                    roue.longueur_suspension = max;
                }
                roue.point_contact = impact.point;
                let denominateur = roue.normale_contact.dot(roue.direction_monde);
                let rel = roue.point_contact - corps.origine();
                let v = corps.vitesse_point(rel);
                let proj = roue.normale_contact.dot(v);
                if denominateur >= -0.1 {
                    roue.vitesse_suspension = 0.0;
                    roue.inv_contact_suspension = 1.0 / 0.1;
                } else {
                    let inv = -1.0 / denominateur;
                    roue.vitesse_suspension = proj * inv;
                    roue.inv_contact_suspension = inv;
                }
            }
            None => {
                roue.longueur_suspension = roue.r.longueur_repos;
                roue.vitesse_suspension = 0.0;
                roue.normale_contact = -roue.direction_monde;
                roue.inv_contact_suspension = 1.0;
            }
        }
    }

    /// `updateVehicle(pas)`.
    pub fn mettre_a_jour(&mut self, corps: &mut Corps, piste: &Piste, pas: f32) {
        let t = corps.transform;
        for r in &mut self.roues {
            r.maj_transform(&t);
        }
        self.vitesse_kmh = 3.6 * corps.vitesse.length();
        let avant = t.base.colonne(2);
        if avant.dot(corps.vitesse) < 0.0 {
            self.vitesse_kmh *= -1.0;
        }
        for r in &mut self.roues {
            Self::lancer(r, corps, piste);
        }
        // updateSuspension
        let masse = 1.0 / corps.masse_inverse;
        for r in &mut self.roues {
            if r.en_contact {
                let ecart = r.r.longueur_repos - r.longueur_suspension;
                let mut force = r.r.raideur * ecart * r.inv_contact_suspension;
                let v = r.vitesse_suspension;
                let amort = if v < 0.0 { r.r.amortissement_compression } else { r.r.amortissement_detente };
                force -= amort * v;
                r.force_suspension = force * masse;
                if r.force_suspension < 0.0 {
                    r.force_suspension = 0.0;
                }
            } else {
                r.force_suspension = 0.0;
            }
        }
        for r in &self.roues {
            let mut f = r.force_suspension;
            if f > r.r.force_suspension_max {
                f = r.r.force_suspension_max;
            }
            let impulsion = r.normale_contact * f * pas;
            let rel = r.point_contact - corps.origine();
            corps.impulsion(impulsion, rel);
        }
        self.frottement(corps, pas);
        for r in &mut self.roues {
            let rel = r.point_dur - corps.origine();
            let v = corps.vitesse_point(rel);
            if r.en_contact {
                let mut fwd = corps.transform.base.colonne(2);
                let proj = fwd.dot(r.normale_contact);
                fwd -= r.normale_contact * proj;
                let proj2 = fwd.dot(v);
                r.delta_rotation = (proj2 * pas) / r.r.rayon;
                r.rotation += r.delta_rotation;
            } else {
                r.rotation += r.delta_rotation;
            }
            r.delta_rotation *= 0.99;
        }
    }

    /// `updateFriction`.
    fn frottement(&mut self, corps: &mut Corps, pas: f32) {
        let n = self.roues.len();
        for i in 0..n {
            self.impulsions_cote[i] = 0.0;
            self.impulsions_avant[i] = 0.0;
        }
        for i in 0..n {
            let r = &self.roues[i];
            if r.en_contact {
                let mut essieu = r.base_monde.colonne(0);
                let normale = r.normale_contact;
                let proj = essieu.dot(normale);
                essieu -= normale * proj;
                essieu = essieu.normalise();
                let avant = normale.cross(essieu).normalise();
                self.essieux[i] = essieu;
                self.avants[i] = avant;
                self.impulsions_cote[i] = bilateral(corps, r.point_contact, essieu) * RAIDEUR_LATERALE;
            }
        }
        let facteur_cote = 1.0f32;
        let facteur_avant = 0.5f32;
        let mut glisse = false;
        for i in 0..n {
            let r = &self.roues[i];
            let mut roulement = 0.0f32;
            if r.en_contact {
                if r.force_moteur != 0.0 {
                    roulement = r.force_moteur * pas;
                } else {
                    let max = if r.frein != 0.0 { r.frein } else { 0.0 };
                    roulement = frottement_roulement(corps, r.point_contact, self.avants[i], max);
                }
            }
            self.impulsions_avant[i] = 0.0;
            self.roues[i].glissement = 1.0;
            if self.roues[i].en_contact {
                let r = &self.roues[i];
                let maximp = r.force_suspension * pas * r.r.adherence;
                let maximp_cote = maximp;
                let maximp2 = maximp * maximp_cote;
                self.impulsions_avant[i] = roulement;
                let x = self.impulsions_avant[i] * facteur_avant;
                let y = self.impulsions_cote[i] * facteur_cote;
                let carre = x * x + y * y;
                if carre > maximp2 {
                    glisse = true;
                    let facteur = maximp / carre.sqrt();
                    self.roues[i].glissement *= facteur;
                }
            }
        }
        if glisse {
            for i in 0..n {
                if self.impulsions_cote[i] != 0.0 && self.roues[i].glissement < 1.0 {
                    self.impulsions_avant[i] *= self.roues[i].glissement;
                    self.impulsions_cote[i] *= self.roues[i].glissement;
                }
            }
        }
        for i in 0..n {
            let r = &self.roues[i];
            let mut rel = r.point_contact - corps.origine();
            if self.impulsions_avant[i] != 0.0 {
                corps.impulsion(self.avants[i] * self.impulsions_avant[i], rel);
            }
            if self.impulsions_cote[i] != 0.0 {
                let imp = self.essieux[i] * self.impulsions_cote[i];
                let haut = corps.transform.base.colonne(1);
                rel -= haut * (haut.dot(rel) * (1.0 - r.r.influence_roulis));
                corps.impulsion(imp, rel);
            }
        }
    }
}

/// `resolveSingleBilateral` contre le corps fixe (masse et inertie nulles, à l'origine).
fn bilateral(corps: &Corps, pos: V3, normale: V3) -> f32 {
    if normale.length2() > 1.1 {
        return 0.0;
    }
    let rel1 = pos - corps.origine();
    let vel = corps.vitesse_point(rel1) - V3::ZERO;
    let monde_vers_a = corps.transform.base.transposee();
    let a_j = monde_vers_a.mul_v(rel1.cross(normale));
    let m_a = corps.inertie_inverse_locale.mul_comp(a_j);
    let diag = corps.masse_inverse + m_a.dot(a_j) + 0.0 + 0.0;
    let jac_inv = 1.0 / diag;
    let rel_vel = normale.dot(vel);
    -0.2 * rel_vel * jac_inv
}

/// `calcRollingFriction` (avec `btWheelContactPoint`).
fn frottement_roulement(corps: &Corps, pos: V3, direction: V3, max: f32) -> f32 {
    let d0 = corps.denominateur_impulsion(pos, direction);
    let jac_inv = 1.0 / (d0 + 0.0);
    let rel1 = pos - corps.origine();
    let vel = corps.vitesse_point(rel1) - V3::ZERO;
    let vrel = direction.dot(vel);
    let mut j = -vrel * jac_inv;
    if max < j {
        j = max;
    }
    if j < -max {
        j = -max;
    }
    j
}
