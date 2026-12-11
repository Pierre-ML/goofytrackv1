//! Le châssis, corps rigide (`btRigidBody` de Bullet 2.82, facteurs linéaire et angulaire à 1).

use crate::maths::{Mat3, Transform, V3, integre_transform, musl};

/// Corps rigide du châssis.
#[derive(Clone, Debug)]
pub struct Corps {
    /// `m_worldTransform` : origine = centre de masse.
    pub transform: Transform,
    /// `m_interpolationWorldTransform` (copié dans l'état de mouvement à chaque pas).
    pub transform_interpolation: Transform,
    pub vitesse: V3,
    pub vitesse_angulaire: V3,
    pub masse_inverse: f32,
    pub inertie_inverse_locale: V3,
    pub inertie_inverse_monde: Mat3,
    /// `m_totalForce`, `m_totalTorque` (remis à zéro après chaque pas).
    pub force: V3,
    pub couple: V3,
    /// `m_gravity` = accélération × masse.
    pub force_gravite: V3,
    pub amortissement_lineaire: f32,
    pub amortissement_angulaire: f32,
}

impl Corps {
    pub fn nouveau(transform: Transform, masse: f32, inertie_inverse_locale: V3, gravite: V3, amort_lin: f32, amort_ang: f32) -> Corps {
        let masse_inverse = if masse != 0.0 { 1.0 / masse } else { 0.0 };
        // btRigidBody::setGravity : accélération × (1 / masse inverse)
        let force_gravite = if masse_inverse != 0.0 { gravite * (1.0 / masse_inverse) } else { V3::ZERO };
        let mut c = Corps {
            transform,
            transform_interpolation: transform,
            vitesse: V3::ZERO,
            vitesse_angulaire: V3::ZERO,
            masse_inverse,
            inertie_inverse_locale,
            inertie_inverse_monde: Mat3::ZERO,
            force: V3::ZERO,
            couple: V3::ZERO,
            force_gravite,
            amortissement_lineaire: amort_lin,
            amortissement_angulaire: amort_ang,
        };
        c.maj_inertie();
        c
    }

    /// `updateInertiaTensor`.
    pub fn maj_inertie(&mut self) {
        let b = self.transform.base;
        self.inertie_inverse_monde = b.echelle(self.inertie_inverse_locale).mul_m(&b.transposee());
    }

    #[inline]
    pub fn origine(&self) -> V3 {
        self.transform.origine
    }

    /// `getVelocityInLocalPoint`.
    #[inline]
    pub fn vitesse_point(&self, rel: V3) -> V3 {
        self.vitesse + self.vitesse_angulaire.cross(rel)
    }

    /// `applyImpulse`.
    pub fn impulsion(&mut self, impulsion: V3, rel: V3) {
        if self.masse_inverse != 0.0 {
            self.vitesse += impulsion * self.masse_inverse;
            self.vitesse_angulaire += self.inertie_inverse_monde.mul_v(rel.cross(impulsion));
        }
    }

    /// `applyCentralForce`.
    pub fn force_centrale(&mut self, f: V3) {
        self.force += f;
    }

    /// `applyDamping` (nouvelle méthode de Bullet : v·(1 − amortissement)^dt, `btPow` = `powf` de musl).
    pub fn amortir(&mut self, dt: f32) {
        self.vitesse *= musl::powf(1.0 - self.amortissement_lineaire, dt);
        self.vitesse_angulaire *= musl::powf(1.0 - self.amortissement_angulaire, dt);
    }

    /// `computeImpulseDenominator`.
    pub fn denominateur_impulsion(&self, pos: V3, n: V3) -> f32 {
        let r0 = pos - self.origine();
        let c0 = r0.cross(n);
        let v = self.inertie_inverse_monde.v_mul(c0).cross(r0);
        self.masse_inverse + n.dot(v)
    }

    /// `predictIntegratedTransform` puis `proceedToTransform`.
    pub fn integrer(&mut self, dt: f32) {
        let t = integre_transform(&self.transform, self.vitesse, self.vitesse_angulaire, dt);
        self.transform_interpolation = t;
        self.transform = t;
        self.maj_inertie();
    }

    /// `clearForces`.
    pub fn effacer_forces(&mut self) {
        self.force = V3::ZERO;
        self.couple = V3::ZERO;
    }
}
