//! Les fonctions mathématiques de V8 (celles de `Math.*`), refaites en Rust pour le natif.
//!
//! Dans le jeu (wasm) `js.rs` appelle le `Math.*` du moteur lui-même ; en natif (Godot, tests) la bibliothèque standard
//! donne parfois un dernier bit différent, et un record ou un replay ne tolère aucun écart. Ce module reproduit donc,
//! au bit près, ce que V8 calcule :
//!
//! - `sin`, `cos` : fdlibm (`__ieee754_rem_pio2`, `__kernel_sin`, `__kernel_cos`, `__kernel_rem_pio2`), tel que V8 le
//!   porte, y compris la réduction des très grands arguments ;
//! - `exp` : fdlibm, avec l'exception de V8 pour `exp(1)` (qui rend exactement `Math.E`) ;
//! - `atan2` : fdlibm (`e_atan2.c`), avec `atan` de la crate `libm` (le même fdlibm) ;
//! - `hypot` à 2, 3 ou 4 arguments : l'algorithme de `Math.hypot` de V8 (mise à l'échelle par le plus grand, somme de
//!   Kahan), qui n'est pas la fonction `hypot` de la bibliothèque C ;
//! - `pow` : V8 appelle le `pow` de la bibliothèque C de la machine, comme `f64::powf` ici : voir le README.
//!
//! Les constantes sont celles de fdlibm (« Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved. Permission
//! to use, copy, modify, and distribute this software is freely granted, provided that this notice is preserved. »).

#![allow(
    clippy::excessive_precision,
    clippy::approx_constant,
    clippy::many_single_char_names,
    clippy::explicit_counter_loop
)]

fn haut(x: f64) -> u32 {
    (x.to_bits() >> 32) as u32
}

fn bas(x: f64) -> u32 {
    x.to_bits() as u32
}

// ------------------------------------------------------------------ sin et cos
const S1: f64 = -1.66666666666666324348e-01;
const S2: f64 = 8.33333333332248946124e-03;
const S3: f64 = -1.98412698298579493134e-04;
const S4: f64 = 2.75573137070700676789e-06;
const S5: f64 = -2.50507602534068634195e-08;
const S6: f64 = 1.58969099521155010221e-10;

const C1: f64 = 4.16666666666666019037e-02;
const C2: f64 = -1.38888888888741095749e-03;
const C3: f64 = 2.48015872894767294178e-05;
const C4: f64 = -2.75573143513906633035e-07;
const C5: f64 = 2.08757232129817482790e-09;
const C6: f64 = -1.13596475577881948265e-11;

const INVPIO2: f64 = 6.36619772367581382433e-01;
const PIO2_1: f64 = 1.57079632673412561417e+00;
const PIO2_1T: f64 = 6.07710050650619224932e-11;
const PIO2_2: f64 = 6.07710050630396597660e-11;
const PIO2_2T: f64 = 2.02226624879595063154e-21;
const PIO2_3: f64 = 2.02226624871116645580e-21;
const PIO2_3T: f64 = 8.47842766036889956997e-32;

/// Mots hauts de n * pi/2, pour n de 1 à 32 (`npio2_hw` de fdlibm).
const NPIO2_HW: [u32; 32] = [
    0x3FF921FB, 0x400921FB, 0x4012D97C, 0x401921FB, 0x401F6A7A, 0x4022D97C, 0x4025FDBB, 0x402921FB, 0x402C463A, 0x402F6A7A, 0x4031475C,
    0x4032D97C, 0x40346B9C, 0x4035FDBB, 0x40378FDB, 0x403921FB, 0x403AB41B, 0x403C463A, 0x403DD85A, 0x403F6A7A, 0x40407E4C, 0x4041475C,
    0x4042106C, 0x4042D97C, 0x4043A28C, 0x40446B9C, 0x404534AC, 0x4045FDBB, 0x4046C6CB, 0x40478FDB, 0x404858EB, 0x404921FB,
];

fn noyau_sin(x: f64, y: f64, iy: i32) -> f64 {
    let ix = haut(x) & 0x7fffffff;
    if ix < 0x3e400000 && x as i32 == 0 {
        return x;
    }
    let z = x * x;
    let v = z * x;
    let r = S2 + z * (S3 + z * (S4 + z * (S5 + z * S6)));
    if iy == 0 {
        x + v * (S1 + z * r)
    } else {
        x - ((z * (0.5 * y - v * r) - y) - v * S1)
    }
}

fn noyau_cos(x: f64, y: f64) -> f64 {
    let ix = haut(x) & 0x7fffffff;
    if ix < 0x3e400000 && x as i32 == 0 {
        return 1.0;
    }
    let z = x * x;
    let r = z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))));
    if ix < 0x3FD33333 {
        1.0 - (0.5 * z - (z * r - x * y))
    } else {
        let qx = if ix > 0x3fe90000 {
            0.28125
        } else {
            f64::from_bits(((ix - 0x00200000) as u64) << 32)
        };
        let hz = 0.5 * z - qx;
        let a = 1.0 - qx;
        a - (hz - (z * r - x * y))
    }
}

/// Les 66 mots de 24 bits de 2/pi de fdlibm (`two_over_pi`).
const DEUX_SUR_PI: [i32; 66] = [
    0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62, 0x95993C, 0x439041, 0xFE5163, 0xABDEBB, 0xC561B7, 0x246E3A, 0x424DD2,
    0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129, 0xA73EE8, 0x8235F5, 0x2EBB44, 0x84E99C, 0x7026B4, 0x5F7E41, 0x3991D6, 0x398353,
    0x39F49C, 0x845F8B, 0xBDF928, 0x3B1FF8, 0x97FFDE, 0x05980F, 0xEF2F11, 0x8B5A0A, 0x6D1F6D, 0x367ECF, 0x27CB09, 0xB74F46, 0x3F669E,
    0x5FEA2D, 0x7527BA, 0xC7EBE5, 0xF17B3D, 0x0739F7, 0x8A5292, 0xEA6BFB, 0x5FB11F, 0x8D5D08, 0x560330, 0x46FC7B, 0x6BABF0, 0xCFBC20,
    0x9AF436, 0x1DA9E3, 0x91615E, 0xE61B08, 0x659985, 0x5F14A0, 0x68408D, 0xFFD880, 0x4D7327, 0x310606, 0x1556CA, 0x73A8C9, 0x60E27B,
    0xC08C6B,
];

/// pi/2 coupé en tranches de 24 bits (`PIo2` de fdlibm).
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

/// `scalbn` de fdlibm pour les exposants que la réduction rencontre (résultat normal, sans arrondi).
fn scalbn(x: f64, n: i32) -> f64 {
    libm::scalbn(x, n)
}

/// `__kernel_rem_pio2` de fdlibm avec `prec` = 2 (jk = 4) : les trois dernières unités de n et le reste de x modulo pi/2
/// (y[0] + y[1]), pour les grands x découpés en tranches de 24 bits `x` d'exposant `e0`.
fn noyau_reste_pio2(x: &[f64], y: &mut [f64; 2], e0: i32) -> i32 {
    const JK: usize = 4;
    let deux24 = 16777216.0;
    let deux_24 = 1.0 / 16777216.0;
    let nx = x.len();
    let jp = JK;
    let jx = nx - 1;
    let mut jv = (e0 - 3) / 24;
    if jv < 0 {
        jv = 0;
    }
    let mut q0 = e0 - 24 * (jv + 1);
    let jv = jv as usize;

    let mut f = [0.0f64; 20];
    let mut fq = [0.0f64; 20];
    let mut q = [0.0f64; 20];
    let mut iq = [0i32; 20];

    let mut j = jv as i32 - jx as i32;
    let m = jx + JK;
    for fi in f.iter_mut().take(m + 1) {
        *fi = if j < 0 { 0.0 } else { DEUX_SUR_PI[j as usize] as f64 };
        j += 1;
    }
    for i in 0..=JK {
        let mut fw = 0.0;
        for j in 0..=jx {
            fw += x[j] * f[jx + i - j];
        }
        q[i] = fw;
    }

    let mut jz = JK;
    let (mut n, mut ih, mut z);
    loop {
        // q[] en iq[], à l'envers
        let mut i = 0usize;
        z = q[jz];
        for j in (1..=jz).rev() {
            let fw = (deux_24 * z) as i32 as f64;
            iq[i] = (z - deux24 * fw) as i32;
            z = q[j - 1] + fw;
            i += 1;
        }
        // n
        z = scalbn(z, q0);
        z -= 8.0 * (z * 0.125).floor();
        n = z as i32;
        z -= n as f64;
        ih = 0;
        if q0 > 0 {
            let i = iq[jz - 1] >> (24 - q0);
            n += i;
            iq[jz - 1] -= i << (24 - q0);
            ih = iq[jz - 1] >> (23 - q0);
        } else if q0 == 0 {
            ih = iq[jz - 1] >> 23;
        } else if z >= 0.5 {
            ih = 2;
        }
        if ih > 0 {
            // q > 0.5
            n += 1;
            let mut retenue = 0;
            for e in iq.iter_mut().take(jz) {
                let j = *e;
                if retenue == 0 {
                    if j != 0 {
                        retenue = 1;
                        *e = 0x1000000 - j;
                    }
                } else {
                    *e = 0xffffff - j;
                }
            }
            if q0 > 0 {
                match q0 {
                    1 => iq[jz - 1] &= 0x7fffff,
                    2 => iq[jz - 1] &= 0x3fffff,
                    _ => {}
                }
            }
            if ih == 2 {
                z = 1.0 - z;
                if retenue != 0 {
                    z -= scalbn(1.0, q0);
                }
            }
        }
        // faut-il recommencer avec plus de termes ?
        if z == 0.0 {
            let mut j = 0;
            for i in (JK..jz).rev() {
                j |= iq[i];
            }
            if j == 0 {
                let mut k = 1;
                while iq[JK - k] == 0 {
                    k += 1;
                }
                for i in (jz + 1)..=(jz + k) {
                    f[jx + i] = DEUX_SUR_PI[jv + i] as f64;
                    let mut fw = 0.0;
                    for j in 0..=jx {
                        fw += x[j] * f[jx + i - j];
                    }
                    q[i] = fw;
                }
                jz += k;
                continue;
            }
        }
        break;
    }

    // enlève les termes nuls
    if z == 0.0 {
        jz -= 1;
        q0 -= 24;
        while iq[jz] == 0 {
            jz -= 1;
            q0 -= 24;
        }
    } else {
        z = scalbn(z, -q0);
        if z >= deux24 {
            let fw = (deux_24 * z) as i32 as f64;
            iq[jz] = (z - deux24 * fw) as i32;
            jz += 1;
            q0 += 24;
            iq[jz] = fw as i32;
        } else {
            iq[jz] = z as i32;
        }
    }
    // retour en virgule flottante
    let mut fw = scalbn(1.0, q0);
    for i in (0..=jz).rev() {
        q[i] = fw * iq[i] as f64;
        fw *= deux_24;
    }
    // PIo2[0..jp] * q[jz..0]
    for i in (0..=jz).rev() {
        let mut fw = 0.0;
        let mut k = 0;
        while k <= jp && k <= jz - i {
            fw += PIO2[k] * q[i + k];
            k += 1;
        }
        fq[jz - i] = fw;
    }
    // fq[] dans y[]
    let mut fw = 0.0;
    for i in (0..=jz).rev() {
        fw += fq[i];
    }
    y[0] = if ih == 0 { fw } else { -fw };
    fw = fq[0] - fw;
    for e in fq.iter().take(jz + 1).skip(1) {
        fw += *e;
    }
    y[1] = if ih == 0 { fw } else { -fw };
    n & 7
}

/// `__ieee754_rem_pio2` de fdlibm : (n, y0, y1) avec x = n * pi/2 + y0 + y1.
fn reste_pio2(x: f64) -> (i32, f64, f64) {
    let hx = haut(x) as i32;
    let ix = (hx & 0x7fffffff) as u32;
    if ix <= 0x3fe921fb {
        return (0, x, 0.0);
    }
    if ix < 0x4002d97c {
        // |x| < 3pi/4, cas particulier n = +-1
        if hx > 0 {
            let mut z = x - PIO2_1;
            if ix != 0x3ff921fb {
                let y0 = z - PIO2_1T;
                return (1, y0, (z - y0) - PIO2_1T);
            }
            z -= PIO2_2;
            let y0 = z - PIO2_2T;
            return (1, y0, (z - y0) - PIO2_2T);
        }
        let mut z = x + PIO2_1;
        if ix != 0x3ff921fb {
            let y0 = z + PIO2_1T;
            return (-1, y0, (z - y0) + PIO2_1T);
        }
        z += PIO2_2;
        let y0 = z + PIO2_2T;
        return (-1, y0, (z - y0) + PIO2_2T);
    }
    if ix <= 0x413921fb {
        // |x| ~<= 2^19 * (pi/2) : taille moyenne
        let t = x.abs();
        let n = (t * INVPIO2 + 0.5) as i32;
        let fnn = n as f64;
        let mut r = t - fnn * PIO2_1;
        let mut w = fnn * PIO2_1T;
        let mut y0;
        if n < 32 && ix != NPIO2_HW[(n - 1) as usize] {
            y0 = r - w; // pas d'annulation : suffisant
        } else {
            let j = (ix >> 20) as i32;
            y0 = r - w;
            let mut i = j - ((haut(y0) >> 20) & 0x7ff) as i32;
            if i > 16 {
                // deuxième itération, bonne à 118 bits
                let t = r;
                w = fnn * PIO2_2;
                r = t - w;
                w = fnn * PIO2_2T - ((t - r) - w);
                y0 = r - w;
                i = j - ((haut(y0) >> 20) & 0x7ff) as i32;
                if i > 49 {
                    // troisième itération, 151 bits
                    let t = r;
                    w = fnn * PIO2_3;
                    r = t - w;
                    w = fnn * PIO2_3T - ((t - r) - w);
                    y0 = r - w;
                }
            }
        }
        let y1 = (r - y0) - w;
        return if hx < 0 { (-n, -y0, -y1) } else { (n, y0, y1) };
    }
    if ix >= 0x7ff00000 {
        // NaN ou infini
        let y = f64::NAN;
        return (0, y, y);
    }
    // grands arguments : z = scalbn(|x|, -ilogb(x) + 23)
    let e0 = (ix >> 20) as i32 - 1046;
    let mut z = f64::from_bits((((ix as i32 - (e0 << 20)) as u32 as u64) << 32) | bas(x) as u64);
    let mut tx = [0.0f64; 3];
    for t in tx.iter_mut().take(2) {
        *t = z as i32 as f64;
        z = (z - *t) * 16777216.0;
    }
    tx[2] = z;
    let mut nx = 3;
    while tx[nx - 1] == 0.0 {
        nx -= 1;
    }
    let mut y = [0.0f64; 2];
    let n = noyau_reste_pio2(&tx[..nx], &mut y, e0);
    if hx < 0 {
        (-n, -y[0], -y[1])
    } else {
        (n, y[0], y[1])
    }
}

/// `Math.sin(x)` de V8.
pub fn sin(x: f64) -> f64 {
    let ix = haut(x) & 0x7fffffff;
    if ix <= 0x3fe921fb {
        return noyau_sin(x, 0.0, 0);
    }
    if ix >= 0x7ff00000 {
        return f64::NAN;
    }
    let (n, y0, y1) = reste_pio2(x);
    match n & 3 {
        0 => noyau_sin(y0, y1, 1),
        1 => noyau_cos(y0, y1),
        2 => -noyau_sin(y0, y1, 1),
        _ => -noyau_cos(y0, y1),
    }
}

/// `Math.cos(x)` de V8.
pub fn cos(x: f64) -> f64 {
    let ix = haut(x) & 0x7fffffff;
    if ix <= 0x3fe921fb {
        return noyau_cos(x, 0.0);
    }
    if ix >= 0x7ff00000 {
        return f64::NAN;
    }
    let (n, y0, y1) = reste_pio2(x);
    match n & 3 {
        0 => noyau_cos(y0, y1),
        1 => -noyau_sin(y0, y1, 1),
        2 => -noyau_cos(y0, y1),
        _ => noyau_sin(y0, y1, 1),
    }
}

// ------------------------------------------------------------------ exp
/// `Math.exp(x)` de V8 : fdlibm, sauf `exp(1)` qui donne exactement `Math.E`.
pub fn exp(x: f64) -> f64 {
    if x == 1.0 {
        return 2.718281828459045;
    }
    libm::exp(x)
}

// ------------------------------------------------------------------ atan2
/// `Math.atan2(y, x)` de V8 (`__ieee754_atan2` de fdlibm).
pub fn atan2(y: f64, x: f64) -> f64 {
    const TINY: f64 = 1.0e-300;
    const PI_SUR_4: f64 = 7.8539816339744827900E-01;
    const PI_SUR_2: f64 = 1.5707963267948965580E+00;
    const PI: f64 = 3.1415926535897931160E+00;
    const PI_BAS: f64 = 1.2246467991473531772E-16;

    let hx = haut(x) as i32;
    let ix = hx & 0x7fffffff;
    let lx = bas(x);
    let hy = haut(y) as i32;
    let iy = hy & 0x7fffffff;
    let ly = bas(y);
    if x.is_nan() || y.is_nan() {
        return x + y;
    }
    if (hx.wrapping_sub(0x3ff00000) as u32 | lx) == 0 {
        return libm::atan(y); // x = 1.0
    }
    let mut m = ((hy >> 31) & 1) | ((hx >> 30) & 2); // 2 * signe(x) + signe(y)
                                                     // y = 0
    if (iy as u32 | ly) == 0 {
        return match m {
            0 | 1 => y,
            2 => PI + TINY,
            _ => -PI - TINY,
        };
    }
    // x = 0
    if (ix as u32 | lx) == 0 {
        return if hy < 0 { -PI_SUR_2 - TINY } else { PI_SUR_2 + TINY };
    }
    // x infini
    if ix == 0x7ff00000 {
        if iy == 0x7ff00000 {
            return match m {
                0 => PI_SUR_4 + TINY,
                1 => -PI_SUR_4 - TINY,
                2 => 3.0 * PI_SUR_4 + TINY,
                _ => -3.0 * PI_SUR_4 - TINY,
            };
        }
        return match m {
            0 => 0.0,
            1 => -0.0,
            2 => PI + TINY,
            _ => -PI - TINY,
        };
    }
    // y infini
    if iy == 0x7ff00000 {
        return if hy < 0 { -PI_SUR_2 - TINY } else { PI_SUR_2 + TINY };
    }
    // y / x
    let k = (iy - ix) >> 20;
    let z = if k > 60 {
        // |y/x| > 2^60
        m &= 1;
        PI_SUR_2 + 0.5 * PI_BAS
    } else if hx < 0 && k < -60 {
        0.0 // 0 > |y|/x > -2^-60
    } else {
        libm::atan((y / x).abs())
    };
    match m {
        0 => z,
        1 => -z,
        2 => PI - (z - PI_BAS),
        _ => (z - PI_BAS) - PI,
    }
}

// ------------------------------------------------------------------ hypot
/// `Math.hypot(...valeurs)` de V8 : les valeurs absolues divisées par la plus grande, la somme de leurs carrés par
/// l'algorithme de Kahan, puis la racine fois la plus grande. Infini si un argument l'est (même avec un NaN), sinon NaN
/// si l'un l'est, 0 si tous sont nuls.
pub fn hypot(valeurs: &[f64]) -> f64 {
    let mut abs = [0.0f64; 4];
    debug_assert!(valeurs.len() <= abs.len());
    let mut max = 0.0f64;
    let mut un_nan = false;
    for (i, &v) in valeurs.iter().enumerate() {
        if v.is_nan() {
            un_nan = true;
        } else {
            let a = v.abs();
            abs[i] = a;
            if a > max {
                max = a;
            }
        }
    }
    if max == f64::INFINITY {
        return f64::INFINITY;
    } else if un_nan {
        return f64::NAN;
    } else if max == 0.0 {
        return 0.0;
    }
    let mut somme = 0.0f64;
    let mut compensation = 0.0f64;
    for &a in &abs[..valeurs.len()] {
        let n = a / max;
        let terme = n * n - compensation;
        let provisoire = somme + terme;
        compensation = (provisoire - somme) - terme;
        somme = provisoire;
    }
    somme.sqrt() * max
}

/// `Math.pow(a, b)` : V8 appelle le `pow` de la bibliothèque C avec laquelle il est compilé (le moteur de cette machine, celui de
/// WebView2 ou celui de Node n'en ont pas la même version : quelques appels sur dix mille donnent un dernier bit différent
/// d'un moteur à l'autre). Ici c'est celui de `f64::powf`, avec les règles de JavaScript : un exposant 0 donne 1 (même pour
/// NaN), un exposant NaN donne NaN, et une base 1 ou -1 avec un exposant infini aussi ; les exposants 1, 2 et 0,5 sont
/// calculés directement (x, x * x, racine de x : les résultats arrondis exactement que les moteurs rendent).
///
/// Seuls les décors (couleurs, semis des arbres) s'en servent : ni le sable, ni l'endurance, ni la boîte de vitesses, ni
/// les collisions n'appellent `pow`.
pub fn pow(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return 1.0;
    }
    if b.is_nan() || (b.is_infinite() && (a == 1.0 || a == -1.0)) {
        return f64::NAN;
    }
    if b == 1.0 {
        return a;
    }
    if b == 2.0 {
        return a * a;
    }
    if b == 0.5 && a.is_sign_positive() && !a.is_nan() {
        return a.sqrt();
    }
    a.powf(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    // valeurs connues de JavaScript (Node, V8)
    #[test]
    fn valeurs_connues_de_v8() {
        assert_eq!(sin(1.0), 0.8414709848078965);
        assert_eq!(cos(1.0), 0.5403023058681398);
        assert_eq!(sin(1e22), -0.8522008497671888);
        assert_eq!(cos(1e22), 0.523214785395139);
        assert_eq!(sin(std::f64::consts::PI), 1.2246467991473532e-16);
        assert_eq!(exp(1.0), std::f64::consts::E);
        assert_eq!(exp(-1.0), 0.36787944117144233);
        assert_eq!(atan2(1.0, 1.0), 0.7853981633974483);
        assert_eq!(atan2(-0.0, -1.0), -std::f64::consts::PI);
        assert_eq!(atan2(1e22, -601.6149931622089), 1.5707963267948966);
        assert_eq!(hypot(&[3.0, 4.0]), 5.0);
        assert_eq!(hypot(&[1.0, 2.0, 2.0]), 3.0);
    }

    #[test]
    fn cas_limites() {
        assert!(sin(f64::INFINITY).is_nan() && cos(f64::NAN).is_nan());
        assert_eq!(sin(-0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(cos(0.0), 1.0);
        assert_eq!(exp(f64::NEG_INFINITY), 0.0);
        assert_eq!(exp(710.0), f64::INFINITY);
        assert!(atan2(f64::NAN, 1.0).is_nan());
        assert_eq!(hypot(&[f64::NAN, f64::INFINITY]), f64::INFINITY);
        assert!(hypot(&[f64::NAN, 1.0]).is_nan());
        assert_eq!(hypot(&[0.0, -0.0]), 0.0);
        assert_eq!(hypot(&[1e200, 1e200]), 1.414213562373095e200);
    }

    #[test]
    fn pow_a_la_javascript() {
        assert_eq!(pow(f64::NAN, 0.0), 1.0);
        assert!(pow(1.0, f64::NAN).is_nan());
        assert!(pow(1.0, f64::INFINITY).is_nan());
        assert!(pow(-1.0, f64::NEG_INFINITY).is_nan());
        assert_eq!(pow(2.0, 10.0), 1024.0);
        assert_eq!(pow(0.5, 0.5), std::f64::consts::FRAC_1_SQRT_2);
        assert!(pow(-0.0, 0.5).is_sign_positive());
        assert_eq!(pow(-2.0, 3.0), -8.0);
        assert!(pow(-2.0, 0.3).is_nan());
    }
}
