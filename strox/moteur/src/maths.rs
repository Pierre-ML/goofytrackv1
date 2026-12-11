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

    /// `btQuaternion(axis, angle)` (`setRotation`), avec le `sinf`/`cosf` de musl comme le wasm
    /// d'origine (`btSin`/`btCos` = `sinf`/`cosf` en simple précision).
    pub fn axe_angle(axe: V3, angle: f32) -> Quaternion {
        let d = axe.length();
        let s = musl::sinf(angle * 0.5) / d;
        Quaternion::new(axe.x * s, axe.y * s, axe.z * s, musl::cosf(angle * 0.5))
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

    /// `transposeTimes(m)` : transposée de `self` fois `m`, élément (i, j) = Σk self[k][i]·m[k][j].
    pub fn transposee_fois(&self, m: &Mat3) -> Mat3 {
        let e = |i: usize, j: usize| self.l[0].get(i) * m.l[0].get(j) + self.l[1].get(i) * m.l[1].get(j) + self.l[2].get(i) * m.l[2].get(j);
        Mat3::new(v3(e(0, 0), e(0, 1), e(0, 2)), v3(e(1, 0), e(1, 1), e(1, 2)), v3(e(2, 0), e(2, 1), e(2, 2)))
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

    /// `inverseTimes(t)` : inverse de `self` fois `t`, sans former l'inverse.
    pub fn inverse_fois(&self, t: &Transform) -> Transform {
        let v = t.origine - self.origine;
        Transform { base: self.base.transposee_fois(&t.base), origine: self.base.v_mul(v) }
    }

    pub fn rotation(&self) -> Quaternion {
        self.base.rotation()
    }
}

/// `btTransformUtil::integrateTransform` (carte exponentielle, limitée à
/// `ANGULAR_MOTION_THRESHOLD` par pas), `btSin`/`btCos` = `sinf`/`cosf` de musl.
pub fn integre_transform(courant: &Transform, vlin: V3, vang: V3, dt: f32) -> Transform {
    let origine = courant.origine + vlin * dt;
    let mut angle = vang.length();
    if angle * dt > SEUIL_MOUVEMENT_ANGULAIRE {
        angle = SEUIL_MOUVEMENT_ANGULAIRE / dt;
    }
    let axe = if angle < 0.001 {
        vang * (0.5 * dt - (dt * dt * dt) * 0.020833333333 * angle * angle)
    } else {
        vang * (musl::sinf(0.5 * angle * dt) / angle)
    };
    let dorn = Quaternion::new(axe.x, axe.y, axe.z, musl::cosf(angle * dt * 0.5));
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

/// Fonctions mathématiques de la libm de musl, telle qu'Emscripten la compile dans le wasm
/// d'origine (le wasm n'importe pas `Math` : ses `sinf`, `cosf`, `atan2f` et `powf` sont celles de
/// musl). Portage en Rust pur du source open source de musl (`src/math/`, copie d'Emscripten),
/// opération par opération, pour obtenir les mêmes résultats au bit près que l'original, là où la
/// libm de la plateforme (MSVC, glibc…) donne parfois un ulp d'écart.
///
/// - `sinf`, `cosf` : FreeBSD (`s_sinf.c`, `s_cosf.c`, noyaux `__sindf`/`__cosdf` en double,
///   réduction `__rem_pio2f`) ;
/// - `atan2f`, `atanf` : FreeBSD (`e_atan2f.c`, `s_atanf.c`), tout en f32 ;
/// - `powf` : version d'Arm (optimized-routines, 2017-2018, licence MIT), tables
///   `__powf_log2_data` et `__exp2f_data`, sans `TOINT_INTRINSICS` (cas du wasm).
pub mod musl {
    use core::f64::consts::FRAC_PI_2;

    // ---------- sinf, cosf ----------

    /// `__sindf` : sin(x) pour |x| ≤ π/4, en double.
    fn noyau_sin(x: f64) -> f32 {
        const S1: f64 = -0.166666666416265235595; // -0x15555554cbac77.0p-55
        const S2: f64 = 0.0083333293858894631756; // 0x111110896efbb2.0p-59
        const S3: f64 = -0.000198393348360966317347; // -0x1a00f9e2cae774.0p-65
        const S4: f64 = 0.0000027183114939898219064; // 0x16cd878c3b46a7.0p-71
        let z = x * x;
        let w = z * z;
        let r = S3 + z * S4;
        let s = z * x;
        ((x + s * (S1 + z * S2)) + s * w * r) as f32
    }

    /// `__cosdf` : cos(x) pour |x| ≤ π/4, en double.
    fn noyau_cos(x: f64) -> f32 {
        const C0: f64 = -0.499999997251031003120; // -0x1ffffffd0c5e81.0p-54
        const C1: f64 = 0.0416666233237390631894; // 0x155553e1053a42.0p-57
        const C2: f64 = -0.00138867637746099294692; // -0x16c087e80f1e27.0p-62
        const C3: f64 = 0.0000243904487962774090654; // 0x199342e0ee5069.0p-68
        let z = x * x;
        let w = z * z;
        let r = C2 + z * C3;
        (((1.0 + z * C0) + w * C1) + (w * z) * r) as f32
    }

    /// `__rem_pio2f` : x = n·π/2 + y, |y| ≤ π/4 (y en double).
    ///
    /// Au-delà de 2^28·π/2 (≈ 4,2e8 rad, jamais atteint par la physique de la voiture), musl
    /// appelle `__rem_pio2_large`, porté ci-dessous (`reduction_grande`).
    fn reduction_pi_sur_2(x: f32) -> (i32, f64) {
        const TOINT: f64 = 1.5 / f64::EPSILON;
        const PIO4: f64 = f64::from_bits(0x3fe921fb60000000); // 0x1.921fb6p-1
        const INVPIO2: f64 = 6.36619772367581382433e-01; // 0x3FE45F30, 0x6DC9C883
        const PIO2_1: f64 = 1.57079631090164184570e+00; // 0x3FF921FB, 0x50000000
        const PIO2_1T: f64 = 1.58932547735281966916e-08; // 0x3E5110b4, 0x611A6263
        let ix = x.to_bits() & 0x7fff_ffff;
        let xd = f64::from(x);
        if ix < 0x4dc9_0fdb {
            let mut f_n = xd * INVPIO2 + TOINT - TOINT;
            let mut n = f_n as i32;
            let mut y = xd - f_n * PIO2_1 - f_n * PIO2_1T;
            if y < -PIO4 {
                n -= 1;
                f_n -= 1.0;
                y = xd - f_n * PIO2_1 - f_n * PIO2_1T;
            } else if y > PIO4 {
                n += 1;
                f_n += 1.0;
                y = xd - f_n * PIO2_1 - f_n * PIO2_1T;
            }
            return (n, y);
        }
        if ix >= 0x7f80_0000 {
            return (0, xd - xd);
        }
        // ramène x dans [2^23, 2^24 − 1] : x = tx·2^e0
        let e0 = (ix >> 23) as i32 - (0x7f + 23);
        let tx = f64::from(f32::from_bits(ix - ((e0 as u32) << 23)));
        let (n, y) = reduction_grande(tx, e0);
        if x.to_bits() >> 31 != 0 { (-n, -y) } else { (n, y) }
    }

    /// `__rem_pio2_large(tx, ty, e0, 1, 0)` de musl (un seul morceau d'entrée, précision 0 :
    /// résultat sur un double), algorithme de Payne et Hanek par morceaux de 24 bits de 2/π.
    fn reduction_grande(x: f64, e0: i32) -> (i32, f64) {
        // 2/π par morceaux de 24 bits (assez pour e0 ≤ 104, le maximum en f32)
        const IPIO2: [i32; 30] = [
            0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62, 0x95993C, 0x439041, 0xFE5163, 0xABDEBB,
            0xC561B7, 0x246E3A, 0x424DD2, 0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129, 0xA73EE8, 0x8235F5,
            0x2EBB44, 0x84E99C, 0x7026B4, 0x5F7E41, 0x3991D6, 0x398353, 0x39F49C, 0x845F8B, 0xBDF928, 0x3B1FF8,
        ];
        // π/2 par morceaux de 24 bits
        const PIO2: [f64; 8] = [
            1.57079625129699707031e+00,
            7.54978941586159635335e-08,
            5.39030252995776476554e-15,
            3.28200341580791294123e-22,
            1.27065575308067607349e-29,
            1.22933308981111328932e-36,
            2.73370053816464559624e-44,
            2.16741683877804819444e-51,
        ];
        const JK: usize = 3;
        const JP: usize = JK;
        let p24 = f64::from_bits(0x4170_0000_0000_0000); // 2^24
        let m24 = f64::from_bits(0x3e70_0000_0000_0000); // 2^-24
        let mut f = [0.0f64; 20];
        let mut q = [0.0f64; 20];
        let mut fq = [0.0f64; 20];
        let mut iq = [0i32; 20];
        let jv = ((e0 - 3) / 24).max(0) as usize;
        let mut q0 = e0 - 24 * (jv as i32 + 1);
        for i in 0..=JK {
            f[i] = f64::from(IPIO2[jv + i]);
        }
        for i in 0..=JK {
            q[i] = x * f[i];
        }
        let mut jz = JK;
        let mut z;
        let mut n;
        let mut ih;
        loop {
            // distille q[] dans iq[], à l'envers
            z = q[jz];
            let mut i = 0usize;
            for j in (1..=jz).rev() {
                let fw = f64::from((m24 * z) as i32);
                iq[i] = (z - p24 * fw) as i32;
                z = q[j - 1] + fw;
                i += 1;
            }
            z = echelle(z, q0);
            z -= 8.0 * (z * 0.125).floor();
            n = z as i32;
            z -= f64::from(n);
            ih = 0;
            if q0 > 0 {
                let k = iq[jz - 1] >> (24 - q0);
                n += k;
                iq[jz - 1] -= k << (24 - q0);
                ih = iq[jz - 1] >> (23 - q0);
            } else if q0 == 0 {
                ih = iq[jz - 1] >> 23;
            } else if z >= 0.5 {
                ih = 2;
            }
            if ih > 0 {
                n += 1;
                let mut retenue = 0;
                for k in 0..jz {
                    let j = iq[k];
                    if retenue == 0 {
                        if j != 0 {
                            retenue = 1;
                            iq[k] = 0x100_0000 - j;
                        }
                    } else {
                        iq[k] = 0xff_ffff - j;
                    }
                }
                if q0 == 1 {
                    iq[jz - 1] &= 0x7f_ffff;
                } else if q0 == 2 {
                    iq[jz - 1] &= 0x3f_ffff;
                }
                if ih == 2 {
                    z = 1.0 - z;
                    if retenue != 0 {
                        z -= echelle(1.0, q0);
                    }
                }
            }
            // recalcul avec plus de morceaux si le reste s'annule
            if z == 0.0 && (JK..jz).all(|k| iq[k] == 0) {
                let mut k = 1;
                while iq[JK - k] == 0 {
                    k += 1;
                }
                for i in (jz + 1)..=(jz + k) {
                    f[i] = f64::from(IPIO2[jv + i]);
                    q[i] = x * f[i];
                }
                jz += k;
                continue;
            }
            break;
        }
        if z == 0.0 {
            jz -= 1;
            q0 -= 24;
            while iq[jz] == 0 {
                jz -= 1;
                q0 -= 24;
            }
        } else {
            z = echelle(z, -q0);
            if z >= p24 {
                let fw = f64::from((m24 * z) as i32);
                iq[jz] = (z - p24 * fw) as i32;
                jz += 1;
                q0 += 24;
                iq[jz] = fw as i32;
            } else {
                iq[jz] = z as i32;
            }
        }
        let mut fw = echelle(1.0, q0);
        for i in (0..=jz).rev() {
            q[i] = fw * f64::from(iq[i]);
            fw *= m24;
        }
        for i in (0..=jz).rev() {
            let mut s = 0.0;
            let mut k = 0;
            while k <= JP && k <= jz - i {
                s += PIO2[k] * q[i + k];
                k += 1;
            }
            fq[jz - i] = s;
        }
        let mut s = 0.0;
        for i in (0..=jz).rev() {
            s += fq[i];
        }
        (n & 7, if ih == 0 { s } else { -s })
    }

    /// `scalbn` : x·2^n, exact tant que le résultat reste normal (le cas ici).
    fn echelle(x: f64, n: i32) -> f64 {
        x * 2f64.powi(n)
    }

    /// `sinf` de musl.
    pub fn sinf(x: f32) -> f32 {
        const S1PIO2: f64 = 1.0 * FRAC_PI_2;
        const S2PIO2: f64 = 2.0 * FRAC_PI_2;
        const S3PIO2: f64 = 3.0 * FRAC_PI_2;
        const S4PIO2: f64 = 4.0 * FRAC_PI_2;
        let bits = x.to_bits();
        let signe = bits >> 31 != 0;
        let ix = bits & 0x7fff_ffff;
        let xd = f64::from(x);
        if ix <= 0x3f49_0fda {
            // |x| ≲ π/4
            if ix < 0x3980_0000 {
                return x; // |x| < 2^-12
            }
            return noyau_sin(xd);
        }
        if ix <= 0x407b_53d1 {
            // |x| ≲ 5π/4
            if ix <= 0x4016_cbe3 {
                // |x| ≲ 3π/4
                return if signe { -noyau_cos(xd + S1PIO2) } else { noyau_cos(xd - S1PIO2) };
            }
            return noyau_sin(if signe { -(xd + S2PIO2) } else { -(xd - S2PIO2) });
        }
        if ix <= 0x40e2_31d5 {
            // |x| ≲ 9π/4
            if ix <= 0x40af_eddf {
                // |x| ≲ 7π/4
                return if signe { noyau_cos(xd + S3PIO2) } else { -noyau_cos(xd - S3PIO2) };
            }
            return noyau_sin(if signe { xd + S4PIO2 } else { xd - S4PIO2 });
        }
        if ix >= 0x7f80_0000 {
            return x - x;
        }
        let (n, y) = reduction_pi_sur_2(x);
        match n & 3 {
            0 => noyau_sin(y),
            1 => noyau_cos(y),
            2 => noyau_sin(-y),
            _ => -noyau_cos(y),
        }
    }

    /// `cosf` de musl.
    pub fn cosf(x: f32) -> f32 {
        const C1PIO2: f64 = 1.0 * FRAC_PI_2;
        const C2PIO2: f64 = 2.0 * FRAC_PI_2;
        const C3PIO2: f64 = 3.0 * FRAC_PI_2;
        const C4PIO2: f64 = 4.0 * FRAC_PI_2;
        let bits = x.to_bits();
        let signe = bits >> 31 != 0;
        let ix = bits & 0x7fff_ffff;
        let xd = f64::from(x);
        if ix <= 0x3f49_0fda {
            if ix < 0x3980_0000 {
                return 1.0;
            }
            return noyau_cos(xd);
        }
        if ix <= 0x407b_53d1 {
            if ix > 0x4016_cbe3 {
                return -noyau_cos(if signe { xd + C2PIO2 } else { xd - C2PIO2 });
            }
            return if signe { noyau_sin(xd + C1PIO2) } else { noyau_sin(C1PIO2 - xd) };
        }
        if ix <= 0x40e2_31d5 {
            if ix > 0x40af_eddf {
                return noyau_cos(if signe { xd + C4PIO2 } else { xd - C4PIO2 });
            }
            return if signe { noyau_sin(-xd - C3PIO2) } else { noyau_sin(xd - C3PIO2) };
        }
        if ix >= 0x7f80_0000 {
            return x - x;
        }
        let (n, y) = reduction_pi_sur_2(x);
        match n & 3 {
            0 => noyau_cos(y),
            1 => noyau_sin(-y),
            2 => -noyau_cos(y),
            _ => noyau_sin(y),
        }
    }

    // ---------- atanf, atan2f ----------

    /// `atanf` de musl (tout en f32).
    pub fn atanf(x: f32) -> f32 {
        const ATANHI: [f32; 4] = [4.6364760399e-01, 7.8539812565e-01, 9.8279368877e-01, 1.5707962513e+00];
        const ATANLO: [f32; 4] = [5.0121582440e-09, 3.7748947079e-08, 3.4473217170e-08, 7.5497894159e-08];
        const AT: [f32; 5] = [3.3333328366e-01, -1.9999158382e-01, 1.4253635705e-01, -1.0648017377e-01, 6.1687607318e-02];
        let bits = x.to_bits();
        let signe = bits >> 31 != 0;
        let ix = bits & 0x7fff_ffff;
        let mut x = x;
        let id: i32;
        if ix >= 0x4c80_0000 {
            // |x| ≥ 2^26
            if x.is_nan() {
                return x;
            }
            let z = ATANHI[3] + f32::from_bits(0x0380_0000); // + 0x1p-120f
            return if signe { -z } else { z };
        }
        if ix < 0x3ee0_0000 {
            // |x| < 0,4375
            if ix < 0x3980_0000 {
                return x; // |x| < 2^-12
            }
            id = -1;
        } else {
            x = x.abs();
            if ix < 0x3f98_0000 {
                if ix < 0x3f30_0000 {
                    id = 0;
                    x = (2.0 * x - 1.0) / (2.0 + x);
                } else {
                    id = 1;
                    x = (x - 1.0) / (x + 1.0);
                }
            } else if ix < 0x401c_0000 {
                id = 2;
                x = (x - 1.5) / (1.0 + 1.5 * x);
            } else {
                id = 3;
                x = -1.0 / x;
            }
        }
        let z = x * x;
        let w = z * z;
        let s1 = z * (AT[0] + w * (AT[2] + w * AT[4]));
        let s2 = w * (AT[1] + w * AT[3]);
        if id < 0 {
            return x - x * (s1 + s2);
        }
        let i = id as usize;
        let z = ATANHI[i] - ((x * (s1 + s2) - ATANLO[i]) - x);
        if signe { -z } else { z }
    }

    /// `atan2f(y, x)` de musl (tout en f32).
    pub fn atan2f(y: f32, x: f32) -> f32 {
        const PI: f32 = 3.1415927410e+00; // 0x40490fdb
        const PI_LO: f32 = -8.7422776573e-08; // 0xb3bbbd2e
        if x.is_nan() || y.is_nan() {
            return x + y;
        }
        let mut ix = x.to_bits();
        let mut iy = y.to_bits();
        if ix == 0x3f80_0000 {
            return atanf(y);
        }
        let m = ((iy >> 31) & 1) | ((ix >> 30) & 2);
        ix &= 0x7fff_ffff;
        iy &= 0x7fff_ffff;
        if iy == 0 {
            return match m {
                0 | 1 => y,
                2 => PI,
                _ => -PI,
            };
        }
        if ix == 0 {
            return if m & 1 != 0 { -PI / 2.0 } else { PI / 2.0 };
        }
        if ix == 0x7f80_0000 {
            if iy == 0x7f80_0000 {
                return match m {
                    0 => PI / 4.0,
                    1 => -PI / 4.0,
                    2 => 3.0 * PI / 4.0,
                    _ => -3.0 * PI / 4.0,
                };
            }
            return match m {
                0 => 0.0,
                1 => -0.0,
                2 => PI,
                _ => -PI,
            };
        }
        if ix + (26 << 23) < iy || iy == 0x7f80_0000 {
            return if m & 1 != 0 { -PI / 2.0 } else { PI / 2.0 };
        }
        let z = if m & 2 != 0 && iy + (26 << 23) < ix { 0.0 } else { atanf((y / x).abs()) };
        match m {
            0 => z,
            1 => -z,
            2 => PI - (z - PI_LO),
            _ => (z - PI_LO) - PI,
        }
    }

    // ---------- powf (Arm optimized-routines) ----------

    const POWF_TABLE: [(u64, u64); 16] = [
        (0x3ff661ec79f8f3be, 0xbfdefec65b963019),
        (0x3ff571ed4aaf883d, 0xbfdb0b6832d4fca4),
        (0x3ff49539f0f010b0, 0xbfd7418b0a1fb77b),
        (0x3ff3c995b0b80385, 0xbfd39de91a6dcf7b),
        (0x3ff30d190c8864a5, 0xbfd01d9bf3f2b631),
        (0x3ff25e227b0b8ea0, 0xbfc97c1d1b3b7af0),
        (0x3ff1bb4a4a1a343f, 0xbfc2f9e393af3c9f),
        (0x3ff12358f08ae5ba, 0xbfb960cbbf788d5c),
        (0x3ff0953f419900a7, 0xbfaa6f9db6475fce),
        (0x3ff0000000000000, 0x0000000000000000),
        (0x3fee608cfd9a47ac, 0x3fb338ca9f24f53d),
        (0x3feca4b31f026aa0, 0x3fc476a9543891ba),
        (0x3feb2036576afce6, 0x3fce840b4ac4e4d2),
        (0x3fe9c2d163a1aa2d, 0x3fd40645f0c6651c),
        (0x3fe886e6037841ed, 0x3fd88e9c2c1b9ff8),
        (0x3fe767dcf5534862, 0x3fdce0a44eb17bcc),
    ];
    const POWF_POLY: [u64; 5] = [0x3fd27616c9496e0b, 0xbfd71969a075c67a, 0x3fdec70a6ca7badd, 0xbfe7154748bef6c8, 0x3ff71547652ab82b];
    const EXP2F_TABLE: [u64; 32] = [
        0x3ff0000000000000, 0x3fefd9b0d3158574, 0x3fefb5586cf9890f, 0x3fef9301d0125b51,
        0x3fef72b83c7d517b, 0x3fef54873168b9aa, 0x3fef387a6e756238, 0x3fef1e9df51fdee1,
        0x3fef06fe0a31b715, 0x3feef1a7373aa9cb, 0x3feedea64c123422, 0x3feece086061892d,
        0x3feebfdad5362a27, 0x3feeb42b569d4f82, 0x3feeab07dd485429, 0x3feea47eb03a5585,
        0x3feea09e667f3bcd, 0x3fee9f75e8ec5f74, 0x3feea11473eb0187, 0x3feea589994cce13,
        0x3feeace5422aa0db, 0x3feeb737b0cdc5e5, 0x3feec49182a3f090, 0x3feed503b23e255d,
        0x3feee89f995ad3ad, 0x3feeff76f2fb5e47, 0x3fef199bdd85529c, 0x3fef3720dcef9069,
        0x3fef5818dcfba487, 0x3fef7c97337b9b5f, 0x3fefa4afa2a490da, 0x3fefd0765b6e4540,
    ];
    const EXP2F_POLY: [u64; 3] = [0x3fac6af84b912394, 0x3fcebfce50fac4f3, 0x3fe62e42ff0c52d6];
    const SIGN_BIAS: u64 = 1 << (5 + 11);

    /// log2(x) en double (`log2_inline`) ; `ix` : bits de x (sous-normaux déjà normalisés).
    fn log2_en_ligne(ix: u32) -> f64 {
        const OFF: u32 = 0x3f33_0000;
        let tmp = ix.wrapping_sub(OFF);
        let i = ((tmp >> (23 - 4)) % 16) as usize;
        let top = tmp & 0xff80_0000;
        let iz = ix.wrapping_sub(top);
        let k = (top as i32) >> 23;
        let invc = f64::from_bits(POWF_TABLE[i].0);
        let logc = f64::from_bits(POWF_TABLE[i].1);
        let z = f64::from(f32::from_bits(iz));
        let a = POWF_POLY.map(f64::from_bits);
        let r = z * invc - 1.0;
        let y0 = logc + f64::from(k);
        let r2 = r * r;
        let mut y = a[0] * r + a[1];
        let p = a[2] * r + a[3];
        let r4 = r2 * r2;
        let mut q = a[4] * r + y0;
        q = p * r2 + q;
        y = y * r4 + q;
        y
    }

    /// 2^xd arrondi en f32 (`exp2_inline`).
    fn exp2_en_ligne(xd: f64, biais_signe: u64) -> f32 {
        let decalage = f64::from_bits(0x4338000000000000) / 32.0; // 0x1.8p+52 / N
        let c = EXP2F_POLY.map(f64::from_bits);
        let mut kd = xd + decalage;
        let ki = kd.to_bits();
        kd -= decalage;
        let r = xd - kd;
        let mut t = EXP2F_TABLE[(ki % 32) as usize];
        let ski = ki.wrapping_add(biais_signe);
        t = t.wrapping_add(ski << (52 - 5));
        let s = f64::from_bits(t);
        let z = c[0] * r + c[1];
        let r2 = r * r;
        let mut y = c[2] * r + 1.0;
        y = z * r2 + y;
        y *= s;
        y as f32
    }

    /// 0 : pas entier, 1 : entier impair, 2 : entier pair (bits d'un flottant fini non nul).
    fn entier(iy: u32) -> u32 {
        let e = (iy >> 23) & 0xff;
        if e < 0x7f {
            return 0;
        }
        if e > 0x7f + 23 {
            return 2;
        }
        if iy & ((1 << (0x7f + 23 - e)) - 1) != 0 {
            return 0;
        }
        if iy & (1 << (0x7f + 23 - e)) != 0 {
            return 1;
        }
        2
    }

    fn zero_inf_nan(ix: u32) -> bool {
        (2u32.wrapping_mul(ix)).wrapping_sub(1) >= 2u32.wrapping_mul(0x7f80_0000).wrapping_sub(1)
    }

    /// `powf` de musl (version d'Arm).
    pub fn powf(x: f32, y: f32) -> f32 {
        let mut biais = 0u64;
        let mut ix = x.to_bits();
        let iy = y.to_bits();
        if ix.wrapping_sub(0x0080_0000) >= 0x7f80_0000 - 0x0080_0000 || zero_inf_nan(iy) {
            if zero_inf_nan(iy) {
                if iy.wrapping_mul(2) == 0 {
                    return 1.0;
                }
                if ix == 0x3f80_0000 {
                    return 1.0;
                }
                if ix.wrapping_mul(2) > 2 * 0x7f80_0000 || iy.wrapping_mul(2) > 2 * 0x7f80_0000 {
                    return x + y;
                }
                if ix.wrapping_mul(2) == 2 * 0x3f80_0000 {
                    return 1.0;
                }
                if (ix.wrapping_mul(2) < 2 * 0x3f80_0000) == (iy & 0x8000_0000 == 0) {
                    return 0.0;
                }
                return y * y;
            }
            if zero_inf_nan(ix) {
                let mut x2 = x * x;
                if ix & 0x8000_0000 != 0 && entier(iy) == 1 {
                    x2 = -x2;
                }
                return if iy & 0x8000_0000 != 0 { 1.0 / x2 } else { x2 };
            }
            if ix & 0x8000_0000 != 0 {
                match entier(iy) {
                    0 => return f32::NAN,
                    1 => biais = SIGN_BIAS,
                    _ => {}
                }
                ix &= 0x7fff_ffff;
            }
            if ix < 0x0080_0000 {
                ix = (f32::from_bits(ix) * f32::from_bits(0x4b00_0000)).to_bits(); // × 0x1p23f
                ix &= 0x7fff_ffff;
                ix = ix.wrapping_sub(23 << 23);
            }
        }
        let logx = log2_en_ligne(ix);
        let ylogx = f64::from(y) * logx;
        if (ylogx.to_bits() >> 47 & 0xffff) >= 126.0f64.to_bits() >> 47 {
            if ylogx > f64::from_bits(0x405fffffffd1d571) {
                return if biais != 0 { f32::NEG_INFINITY } else { f32::INFINITY };
            }
            if ylogx <= -150.0 {
                return if biais != 0 { -0.0 } else { 0.0 };
            }
        }
        exp2_en_ligne(ylogx, biais)
    }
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
