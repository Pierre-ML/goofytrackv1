//! Solveur de contraintes par impulsions séquentielles (`btSequentialImpulseConstraintSolver`
//! de Bullet 2.82, mode SIMD + démarrage à chaud, une direction de frottement par contact,
//! frottement résolu après les contacts, impulsion séparée pour les pénétrations profondes).
//!
//! Un seul corps dynamique (le châssis) ; la piste est le corps fixe du solveur.
//! Le solveur tourne à chaque pas même sans contact : c'est lui qui ajoute gravité et forces.

use crate::collision::{Manifold, directions_tangentes};
use crate::corps::Corps;
use crate::maths::{EPSILON, Transform, V3, integre_transform};
use crate::reglages::Reglages;

/// Corps du solveur (`btSolverBody`) du châssis.
struct CorpsSolveur {
    transform: Transform,
    vitesse: V3,
    vitesse_angulaire: V3,
    impulsion_force_ext: V3,
    impulsion_couple_ext: V3,
    dv: V3,
    dw: V3,
    poussee: V3,
    rotation: V3,
    masse_inverse: f32,
}

impl CorpsSolveur {
    #[inline]
    fn appliquer(&mut self, lineaire: V3, angulaire: V3, valeur: f32) {
        self.dv += lineaire * valeur;
        self.dw += angulaire * valeur;
    }

    #[inline]
    fn appliquer_poussee(&mut self, lineaire: V3, angulaire: V3, valeur: f32) {
        self.poussee += lineaire * valeur;
        self.rotation += angulaire * valeur;
    }
}

/// Ligne de contrainte (`btSolverConstraint`), côté B (piste fixe) nul.
#[derive(Clone, Copy, Default)]
struct Ligne {
    normale: V3,
    rel_x_normale: V3,
    angulaire: V3,
    jac_inv: f32,
    rhs: f32,
    rhs_penetration: f32,
    inf: f32,
    sup: f32,
    frottement: f32,
    appliquee: f32,
    appliquee_poussee: f32,
    indice_frottement: usize,
    manifold: usize,
    point: usize,
}

impl Ligne {
    /// `resolveSingleConstraintRowLowerLimit` / `Generic`.
    fn resoudre(&mut self, c: &mut CorpsSolveur, borne_haute: bool) {
        let mut delta = self.rhs - self.appliquee * 0.0;
        let dv1 = self.normale.dot(c.dv) + self.rel_x_normale.dot(c.dw);
        let dv2 = 0.0f32;
        delta -= dv1 * self.jac_inv;
        delta -= dv2 * self.jac_inv;
        let somme = self.appliquee + delta;
        if somme < self.inf {
            delta = self.inf - self.appliquee;
            self.appliquee = self.inf;
        } else if borne_haute && somme > self.sup {
            delta = self.sup - self.appliquee;
            self.appliquee = self.sup;
        } else {
            self.appliquee = somme;
        }
        c.appliquer(self.normale * c.masse_inverse, self.angulaire, delta);
    }

    /// `resolveSplitPenetrationImpulseCacheFriendly`.
    fn resoudre_penetration(&mut self, c: &mut CorpsSolveur) {
        if self.rhs_penetration == 0.0 {
            return;
        }
        let mut delta = self.rhs_penetration - self.appliquee_poussee * 0.0;
        let dv1 = self.normale.dot(c.poussee) + self.rel_x_normale.dot(c.rotation);
        delta -= dv1 * self.jac_inv;
        delta -= 0.0 * self.jac_inv;
        let somme = self.appliquee_poussee + delta;
        if somme < self.inf {
            delta = self.inf - self.appliquee_poussee;
            self.appliquee_poussee = self.inf;
        } else {
            self.appliquee_poussee = somme;
        }
        c.appliquer_poussee(self.normale * c.masse_inverse, self.angulaire, delta);
    }
}

/// Résout un pas : intègre les forces dans les vitesses et applique les contacts des manifolds
/// (dans l'ordre donné). Met à jour vitesses, transform (impulsion séparée) et impulsions de
/// démarrage à chaud des points de contact.
pub fn resoudre(corps: &mut Corps, manifolds: &mut [&mut Manifold], r: &Reglages) {
    let dt = r.pas_de_temps;
    let mut c = CorpsSolveur {
        transform: corps.transform,
        vitesse: corps.vitesse,
        vitesse_angulaire: corps.vitesse_angulaire,
        impulsion_force_ext: corps.force * corps.masse_inverse * dt,
        impulsion_couple_ext: corps.inertie_inverse_monde.v_mul(corps.couple) * dt,
        dv: V3::ZERO,
        dw: V3::ZERO,
        poussee: V3::ZERO,
        rotation: V3::ZERO,
        masse_inverse: corps.masse_inverse,
    };
    let mut contacts: Vec<Ligne> = Vec::new();
    let mut frottements: Vec<Ligne> = Vec::new();
    let origine = corps.origine();

    for (im, m) in manifolds.iter_mut().enumerate() {
        for ip in 0..m.nombre {
            let cp = m.points[ip];
            if cp.distance > m.seuil_traitement {
                continue;
            }
            let n = cp.normale;
            let rel1 = cp.monde_a - origine;
            // vitesse sans delta (avec impulsions externes) pour la direction de frottement
            let vel = c.vitesse + c.impulsion_force_ext + (c.vitesse_angulaire + c.impulsion_couple_ext).cross(rel1);
            let rel_vel = n.dot(vel);

            // --- contrainte de contact (setupContactConstraint) ---
            let mut l = Ligne { manifold: im, point: ip, ..Default::default() };
            let axe0 = rel1.cross(n);
            l.angulaire = corps.inertie_inverse_monde.mul_v(axe0);
            let denom0 = corps.masse_inverse + n.dot(l.angulaire.cross(rel1));
            l.jac_inv = 1.0 / (denom0 + 0.0);
            l.normale = n;
            l.rel_x_normale = axe0;
            let penetration = cp.distance + r.marge_lineaire;
            let v_orig = corps.vitesse_point(rel1);
            let mut restitution = cp.restitution * -n.dot(v_orig);
            if restitution <= 0.0 {
                restitution = 0.0;
            }
            l.frottement = cp.frottement;
            if r.demarrage_a_chaud {
                l.appliquee = cp.impulsion * r.facteur_demarrage_a_chaud;
                c.appliquer(l.normale * c.masse_inverse, l.angulaire, l.appliquee);
            }
            let vel1 = l.normale.dot(c.vitesse + c.impulsion_force_ext) + l.rel_x_normale.dot(c.vitesse_angulaire + c.impulsion_couple_ext);
            let rel = vel1 + 0.0;
            let mut erreur_vitesse = restitution - rel;
            let combine = !r.impulsion_separee || penetration > r.seuil_impulsion_separee;
            let erp = if combine { r.erp } else { r.erp2 };
            let erreur_position = if penetration > 0.0 {
                erreur_vitesse -= penetration / dt;
                0.0
            } else {
                -penetration * erp / dt
            };
            let imp_pen = erreur_position * l.jac_inv;
            let imp_vit = erreur_vitesse * l.jac_inv;
            if combine {
                l.rhs = imp_pen + imp_vit;
                l.rhs_penetration = 0.0;
            } else {
                l.rhs = imp_vit;
                l.rhs_penetration = imp_pen;
            }
            l.inf = 0.0;
            l.sup = 1e10;
            l.indice_frottement = frottements.len();
            let indice_contact = contacts.len();

            // --- frottement (une direction, selon la vitesse relative) ---
            let mut dir = vel - n * rel_vel;
            let lat = dir.length2();
            if lat > EPSILON {
                dir *= 1.0 / lat.sqrt();
            } else {
                dir = directions_tangentes(n).0;
            }
            let mut f = Ligne { manifold: im, point: ip, indice_frottement: indice_contact, ..Default::default() };
            f.normale = dir;
            f.rel_x_normale = rel1.cross(dir);
            f.angulaire = corps.inertie_inverse_monde.mul_v(f.rel_x_normale);
            let d0 = corps.masse_inverse + dir.dot(f.angulaire.cross(rel1));
            f.jac_inv = 1.0 / (d0 + 0.0);
            f.frottement = cp.frottement;
            let rv = f.normale.dot(c.vitesse + c.impulsion_force_ext) + f.rel_x_normale.dot(c.vitesse_angulaire);
            f.rhs = (0.0 - rv) * f.jac_inv;
            f.inf = -f.frottement;
            f.sup = f.frottement;
            contacts.push(l);
            if r.demarrage_a_chaud {
                f.appliquee = cp.impulsion_laterale * r.facteur_demarrage_a_chaud;
                c.appliquer(f.normale * corps.masse_inverse, f.angulaire, f.appliquee);
            }
            frottements.push(f);
        }
    }

    // impulsion séparée d'abord, puis les itérations normales
    if r.impulsion_separee {
        for _ in 0..r.iterations {
            for l in contacts.iter_mut() {
                l.resoudre_penetration(&mut c);
            }
        }
    }
    for _ in 0..r.iterations {
        for l in contacts.iter_mut() {
            l.resoudre(&mut c, false);
        }
        for f in frottements.iter_mut() {
            let total = contacts[f.indice_frottement].appliquee;
            if total > 0.0 {
                f.inf = -(f.frottement * total);
                f.sup = f.frottement * total;
                f.resoudre(&mut c, true);
            }
        }
    }

    // fin : impulsions gardées pour le pas suivant, vitesses et transform écrites
    for l in &contacts {
        let p = &mut manifolds[l.manifold].points[l.point];
        p.impulsion = l.appliquee;
        p.impulsion_laterale = frottements[l.indice_frottement].appliquee;
    }
    c.vitesse += c.dv;
    c.vitesse_angulaire += c.dw;
    if r.impulsion_separee && !(c.poussee.est_nul() && c.rotation.est_nul()) {
        c.transform = integre_transform(&c.transform, c.poussee, c.rotation * r.erp_rotation_impulsion_separee, dt);
    }
    corps.vitesse = c.vitesse + c.impulsion_force_ext;
    corps.vitesse_angulaire = c.vitesse_angulaire + c.impulsion_couple_ext;
    if r.impulsion_separee {
        corps.transform = c.transform;
    }
}
