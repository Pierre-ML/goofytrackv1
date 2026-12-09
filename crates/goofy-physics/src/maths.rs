//! Vecteurs, matrices 3x3, quaternions et transformations en f32, avec le même ordre
//! d'opérations que `btVector3`, `btMatrix3x3`, `btQuaternion`, `btTransform` et
//! `btTransformUtil` de Bullet 2.82 (compilé sans SIMD, comme dans le wasm d'origine).
//!
//! Rust ne fusionne jamais `a * b + c` en FMA de lui-même : les arrondis sont donc ceux d'un
//! calcul f32 opération par opération, comme dans le wasm.

use core::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// `SIMD_EPSILON` de Bullet (= `FLT_EPSILON`).
pub const EPSILON: f32 = f32::EPSILON;
/// `SIMD_PI`.
pub const PI: f32 = core::f32::consts::PI;
/// `SIMDSQRT12` (racine de 1/2).
pub const RACINE_DEMI: f32 = core::f32::consts::FRAC_1_SQRT_2;
/// `ANGULAR_MOTION_THRESHOLD` = 0,5 · `SIMD_HALF_PI`.
pub const SEUIL_MOUVEMENT_ANGULAIRE: f32 = 0.5 * core::f32::consts::FRAC_PI_2;
/// `BT_LARGE_FLOAT`.
pub const GRAND: f32 = 1e18;

/// Vecteur 3D (`btVector3`, sans la 4e composante de remplissage).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Raccourci de construction.
#[inline]
pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub const ZERO: V3 = v3(0.0, 0.0, 0.0);

    #[inline]
    pub const fn de(a: [f32; 3]) -> V3 {
        v3(a[0], a[1], a[2])
    }

    #[inline]
    pub const fn tab(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    #[inline]
    pub fn get(self, i: usize) -> f32 {
        match i {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }

    #[inline]
    pub fn set(&mut self, i: usize, valeur: f32) {
        match i {
            0 => self.x = valeur,
            1 => self.y = valeur,
            _ => self.z = valeur,
        }
    }

    /// `btVector3::dot` : x·x' + y·y' + z·z', de gauche à droite.
    #[inline]
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    /// `btVector3::cross`.
    #[inline]
    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    #[inline]
    pub fn length2(self) -> f32 {
        self.dot(self)
    }

    #[inline]
    pub fn length(self) -> f32 {
        self.length2().sqrt()
    }

    /// `btVector3::normalize` : multiplie par l'inverse de la longueur (`*this /= length()`).
    #[inline]
    pub fn normalise(self) -> V3 {
        self * (1.0 / self.length())
    }

    /// Produit composante par composante (`btVector3 * btVector3`).
    #[inline]
    pub fn mul_comp(self, o: V3) -> V3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }

    #[inline]
    pub fn abs(self) -> V3 {
        v3(self.x.abs(), self.y.abs(), self.z.abs())
    }

    /// `btVector3::maxAxis` (en cas d'égalité, même choix que Bullet).
    #[inline]
    pub fn axe_max(self) -> usize {
        if self.x < self.y {
            if self.y < self.z { 2 } else { 1 }
        } else if self.x < self.z {
            2
        } else {
            0
        }
    }

    /// `btVector3::setInterpolate3(v0, v1, rt)` : v0·(1−rt) + v1·rt.
    #[inline]
    pub fn interpole(v0: V3, v1: V3, rt: f32) -> V3 {
        let s = 1.0 - rt;
        v3(s * v0.x + rt * v1.x, s * v0.y + rt * v1.y, s * v0.z + rt * v1.z)
    }

    #[inline]
    pub fn min_comp(self, o: V3) -> V3 {
        v3(if o.x < self.x { o.x } else { self.x }, if o.y < self.y { o.y } else { self.y }, if o.z < self.z { o.z } else { self.z })
    }

    #[inline]
    pub fn max_comp(self, o: V3) -> V3 {
        v3(if self.x < o.x { o.x } else { self.x }, if self.y < o.y { o.y } else { self.y }, if self.z < o.z { o.z } else { self.z })
    }

    #[inline]
    pub fn est_nul(self) -> bool {
        self.x == 0.0 && self.y == 0.0 && self.z == 0.0
    }
}

impl Add for V3 {
    type Output = V3;
    #[inline]
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    #[inline]
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Neg for V3 {
    type Output = V3;
    #[inline]
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    #[inline]
    fn mul(self, s: f32) -> V3 {
        v3(self.x * s, self.y * s, self.z * s)
    }
}
impl Mul<V3> for f32 {
    type Output = V3;
    #[inline]
    fn mul(self, v: V3) -> V3 {
        v * self
    }
}
impl AddAssign for V3 {
    #[inline]
    fn add_assign(&mut self, o: V3) {
        *self = *self + o;
    }
}
impl SubAssign for V3 {
    #[inline]
    fn sub_assign(&mut self, o: V3) {
        *self = *self - o;
    }
}
impl MulAssign<f32> for V3 {
    #[inline]
    fn mul_assign(&mut self, s: f32) {
        *self = *self * s;
    }
}

/// `btPlaneSpace1` : deux vecteurs orthogonaux à `n`.
pub fn espace_plan(n: V3) -> (V3, V3) {
    if n.z.abs() > RACINE_DEMI {
        let a = n.y * n.y + n.z * n.z;
        let k = 1.0 / a.sqrt();
        let p = v3(0.0, -n.z * k, n.y * k);
        let q = v3(a * k, -n.x * p.z, n.x * p.y);
        (p, q)
    } else {
        let a = n.x * n.x + n.y * n.y;
        let k = 1.0 / a.sqrt();
        let p = v3(-n.y * k, n.x * k, 0.0);
        let q = v3(-n.z * p.y, n.z * p.x, a * k);
        (p, q)
    }
}

/// Quaternion (x, y, z, w), `btQuaternion`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quaternion {
    pub const IDENTITE: Quaternion = Quaternion { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    #[inline]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Quaternion {
        Quaternion { x, y, z, w }
    }

    /// `btQuaternion(axis, angle)` (`setRotation`).
    pub fn axe_angle(axe: V3, angle: f32) -> Quaternion {
        let d = axe.length();
        let s = (angle * 0.5).sin() / d;
        Quaternion::new(axe.x * s, axe.y * s, axe.z * s, (angle * 0.5).cos())
    }

    #[inline]
    pub fn length2(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w
    }

    /// `btQuaternion::normalize` : `*this /= length()`, soit un produit par l'inverse.
    #[inline]
    pub fn normalise(self) -> Quaternion {
        let s = 1.0 / self.length2().sqrt();
        Quaternion::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }

    #[inline]
    pub fn inverse(self) -> Quaternion {
        Quaternion::new(-self.x, -self.y, -self.z, self.w)
    }

    #[inline]
    pub fn tab(self) -> [f32; 4] {
        [self.x, self.y, self.z, self.w]
    }
}

impl Mul for Quaternion {
    type Output = Quaternion;
    /// `operator*(q1, q2)` de Bullet.
    #[inline]
    fn mul(self, q2: Quaternion) -> Quaternion {
        let q1 = self;
        Quaternion::new(
            q1.w * q2.x + q1.x * q2.w + q1.y * q2.z - q1.z * q2.y,
            q1.w * q2.y + q1.y * q2.w + q1.z * q2.x - q1.x * q2.z,
            q1.w * q2.z + q1.z * q2.w + q1.x * q2.y - q1.y * q2.x,
            q1.w * q2.w - q1.x * q2.x - q1.y * q2.y - q1.z * q2.z,
        )
    }
}

/// Matrice 3x3 stockée par lignes (`btMatrix3x3::m_el`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub l: [V3; 3],
}

impl Mat3 {
    pub const IDENTITE: Mat3 = Mat3 { l: [v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0)] };
    pub const ZERO: Mat3 = Mat3 { l: [V3::ZERO; 3] };

    #[inline]
    pub fn new(l0: V3, l1: V3, l2: V3) -> Mat3 {
        Mat3 { l: [l0, l1, l2] }
    }

    /// `btMatrix3x3::setRotation(q)`.
    pub fn depuis_quaternion(q: Quaternion) -> Mat3 {
        let d = q.length2();
        let s = 2.0 / d;
        let xs = q.x * s;
        let ys = q.y * s;
        let zs = q.z * s;
        let wx = q.w * xs;
        let wy = q.w * ys;
        let wz = q.w * zs;
        let xx = q.x * xs;
        let xy = q.x * ys;
        let xz = q.x * zs;
        let yy = q.y * ys;
        let yz = q.y * zs;
        let zz = q.z * zs;
        Mat3::new(
            v3(1.0 - (yy + zz), xy - wz, xz + wy),
            v3(xy + wz, 1.0 - (xx + zz), yz - wx),
            v3(xz - wy, yz + wx, 1.0 - (xx + yy)),
        )
    }

    /// `btMatrix3x3::getRotation`.
    pub fn rotation(&self) -> Quaternion {
        let m = &self.l;
        let trace = m[0].x + m[1].y + m[2].z;
        let mut t = [0.0f32; 4];
        if trace > 0.0 {
            let mut s = (trace + 1.0).sqrt();
            t[3] = s * 0.5;
            s = 0.5 / s;
            t[0] = (m[2].y - m[1].z) * s;
            t[1] = (m[0].z - m[2].x) * s;
            t[2] = (m[1].x - m[0].y) * s;
        } else {
            let i = if m[0].x < m[1].y {
                if m[1].y < m[2].z { 2 } else { 1 }
            } else if m[0].x < m[2].z {
                2
            } else {
                0
            };
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            let e = |a: usize, b: usize| m[a].get(b);
            let mut s = (e(i, i) - e(j, j) - e(k, k) + 1.0).sqrt();
            t[i] = s * 0.5;
            s = 0.5 / s;
            t[3] = (e(k, j) - e(j, k)) * s;
            t[j] = (e(j, i) + e(i, j)) * s;
            t[k] = (e(k, i) + e(i, k)) * s;
        }
        Quaternion::new(t[0], t[1], t[2], t[3])
    }

    #[inline]
    pub fn colonne(&self, i: usize) -> V3 {
        v3(self.l[0].get(i), self.l[1].get(i), self.l[2].get(i))
    }

    /// `tdotx/tdoty/tdotz` : produit scalaire avec une colonne.
    #[inline]
    fn tdot(&self, i: usize, v: V3) -> f32 {
        self.l[0].get(i) * v.x + self.l[1].get(i) * v.y + self.l[2].get(i) * v.z
    }

    /// `M * v`.
    #[inline]
    pub fn mul_v(&self, v: V3) -> V3 {
        v3(self.l[0].dot(v), self.l[1].dot(v), self.l[2].dot(v))
    }

    /// `v * M` (= transposée de M fois v).
    #[inline]
    pub fn v_mul(&self, v: V3) -> V3 {
        v3(self.tdot(0, v), self.tdot(1, v), self.tdot(2, v))
    }

    /// `M1 * M2`.
    pub fn mul_m(&self, m2: &Mat3) -> Mat3 {
        let ligne = |r: V3| v3(m2.tdot(0, r), m2.tdot(1, r), m2.tdot(2, r));
        Mat3::new(ligne(self.l[0]), ligne(self.l[1]), ligne(self.l[2]))
    }

    pub fn transposee(&self) -> Mat3 {
        Mat3::new(self.colonne(0), self.colonne(1), self.colonne(2))
    }

    /// `btMatrix3x3::scaled(s)` : chaque colonne j multipliée par s[j].
    pub fn echelle(&self, s: V3) -> Mat3 {
        let l = |r: V3| v3(r.x * s.x, r.y * s.y, r.z * s.z);
        Mat3::new(l(self.l[0]), l(self.l[1]), l(self.l[2]))
    }

    pub fn absolue(&self) -> Mat3 {
        Mat3::new(self.l[0].abs(), self.l[1].abs(), self.l[2].abs())
    }
}

/// Transformation rigide (`btTransform`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub base: Mat3,
    pub origine: V3,
}

impl Transform {
    pub const IDENTITE: Transform = Transform { base: Mat3::IDENTITE, origine: V3::ZERO };

    /// `btTransform(q, p)`.
    pub fn new(q: Quaternion, p: V3) -> Transform {
        Transform { base: Mat3::depuis_quaternion(q), origine: p }
    }

    /// `t(x)`.
    #[inline]
    pub fn applique(&self, x: V3) -> V3 {
        v3(x.dot(self.base.l[0]), x.dot(self.base.l[1]), x.dot(self.base.l[2])) + self.origine
    }

    /// `invXform` : transposée de la base fois (x − origine).
    #[inline]
    pub fn inv_applique(&self, x: V3) -> V3 {
        let v = x - self.origine;
        self.base.transposee().mul_v(v)
    }

    /// `btTransform::inverse`.
    pub fn inverse(&self) -> Transform {
        let inv = self.base.transposee();
        Transform { base: inv, origine: inv.mul_v(-self.origine) }
    }

    /// `t1 * t2`.
    pub fn compose(&self, t: &Transform) -> Transform {
        Transform { base: self.base.mul_m(&t.base), origine: self.applique(t.origine) }
    }

    pub fn rotation(&self) -> Quaternion {
        self.base.rotation()
    }
}

/// `btTransformUtil::integrateTransform` (carte exponentielle, limitée à
/// `ANGULAR_MOTION_THRESHOLD` par pas).
pub fn integre_transform(courant: &Transform, vlin: V3, vang: V3, dt: f32) -> Transform {
    let origine = courant.origine + vlin * dt;
    let mut angle = vang.length();
    if angle * dt > SEUIL_MOUVEMENT_ANGULAIRE {
        angle = SEUIL_MOUVEMENT_ANGULAIRE / dt;
    }
    let axe = if angle < 0.001 {
        vang * (0.5 * dt - (dt * dt * dt) * 0.020833333333 * angle * angle)
    } else {
        vang * ((0.5 * angle * dt).sin() / angle)
    };
    let dorn = Quaternion::new(axe.x, axe.y, axe.z, (angle * dt * 0.5).cos());
    let orn0 = courant.rotation();
    let predite = (dorn * orn0).normalise();
    Transform { base: Mat3::depuis_quaternion(predite), origine }
}

/// `btTransformAabb` : boîte englobante monde d'une boîte locale élargie de `marge`.
pub fn boite_transformee(min: V3, max: V3, marge: f32, t: &Transform) -> (V3, V3) {
    let demi = (max - min) * 0.5 + v3(marge, marge, marge);
    let centre_local = (max + min) * 0.5;
    let abs_b = t.base.absolue();
    let centre = t.applique(centre_local);
    let etendue = v3(demi.dot(abs_b.l[0]), demi.dot(abs_b.l[1]), demi.dot(abs_b.l[2]));
    (centre - etendue, centre + etendue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_matrice_aller_retour() {
        let q = Quaternion::new(0.1, 0.7, -0.2, 0.5).normalise();
        let m = Mat3::depuis_quaternion(q);
        let r = m.rotation();
        let signe = if r.w * q.w < 0.0 { -1.0 } else { 1.0 };
        for (a, b) in q.tab().iter().zip(r.tab().iter()) {
            assert!((a - signe * b).abs() < 1e-6);
        }
    }

    #[test]
    fn transform_inverse() {
        let t = Transform::new(Quaternion::axe_angle(v3(0.0, 1.0, 0.0), 0.7), v3(1.0, 2.0, 3.0));
        let p = v3(0.3, -0.4, 5.0);
        let q = t.inv_applique(t.applique(p));
        assert!((q - p).length() < 1e-5);
        let u = t.inverse().compose(&t);
        assert!((u.applique(p) - p).length() < 1e-5);
    }

    #[test]
    fn integration_sans_vitesse_conserve_la_pose() {
        let t = Transform::new(Quaternion::new(0.0, 1.0, 0.0, 1.2246469e-16), v3(0.0, 0.35, 758.65));
        let u = integre_transform(&t, V3::ZERO, V3::ZERO, 0.001);
        assert_eq!(u.origine, t.origine);
        assert!((u.rotation().y.abs() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn espace_plan_orthogonal() {
        for n in [v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0), v3(0.6, 0.0, 0.8)] {
            let (p, q) = espace_plan(n);
            assert!(p.dot(n).abs() < 1e-6 && q.dot(n).abs() < 1e-6 && p.dot(q).abs() < 1e-6);
            assert!((p.length() - 1.0).abs() < 1e-6 && (q.length() - 1.0).abs() < 1e-6);
        }
    }
}
