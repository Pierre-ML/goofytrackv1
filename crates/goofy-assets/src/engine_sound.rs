//! Port de l'ancien `make_engine_sound.js` : les sons de moteur des carrosseries (inventés ici) dans
//! `assets/audio/engine_<nom>.wav`. Le jeu les boucle et les accélère avec la voiture. Chacun est fait de raies
//! espacées de UNIT (PROFILE, en dB sous la plus forte, la FIRE-ième) sur un souffle de bruit battant avec les
//! allumages. Chaque fréquence est un nombre entier de cycles dans la boucle, d'où l'absence de clic au bouclage.
//!
//! Les calculs suivent le JS à l'identique : les tableaux `Float32Array` sont des `f32` (chaque stockage arrondit),
//! tout le reste est en `f64`. Le bruit vient d'un mulberry32 à graine fixe.
//!
//! - mp4_7a : le V12 de la MP4/7A, spectre copié d'un enregistrement embarqué (Honda RA122E, Kyalami 1992) ;
//! - r26 : le V8 de la Renault R26 (2006), spectre copié d'un enregistrement embarqué ;
//! - laguna : le V6 3.0 dCi 235 de la Laguna GT (turbos, cliquetis diesel) ;
//! - calibra : le 2.0 16V de la Calibra (C20XE, quatre en ligne essence).

use crate::js;
use anyhow::{bail, Result};
use std::f64::consts::PI;
use std::path::Path;

const RATE: usize = 44100;
const SECONDS: usize = 2;
const N: usize = RATE * SECONDS;
const RMS: f64 = 0.3;

pub const NAMES: [&str; 4] = ["mp4_7a", "r26", "laguna", "calibra"];

struct Engine {
    unit: f64,
    fire: f64,
    noise: f64,
    seed: i32,
    shake: f64,
    knee: f64,
    profile: Vec<f64>,
    breath: [f64; 3],
    clatter: f64,
    clatter_floor: f64,
    whistle: Option<[f64; 2]>,
}

fn engine(name: &str) -> Result<Engine> {
    let log2 = libm::log2;
    Ok(match name {
        "mp4_7a" => Engine {
            unit: 56.0,
            fire: 6.0,
            noise: 0.75,
            seed: 92,
            shake: 0.4,
            knee: 0.7,
            profile: [
                -22, -18, -7, -13, -20, 0, -13, -8, -13, -20, -17, -9, -23, -20, -10, -24, -24, -18, -27, -25, -21, -28, -25, -21, -29,
                -27, -24, -28, -29, -25, -25, -26, -25, -28, -32, -30, -29, -32, -26, -30, -28, -31, -30, -33, -28, -32, -35, -30, -35,
                -35, -28, -35, -35, -33, -34, -39, -38, -36, -35, -37,
            ]
            .iter()
            .map(|&v| v as f64)
            .collect(),
            breath: [0.12, 0.2, 0.028],
            clatter: 1.0,
            clatter_floor: 0.4,
            whistle: None,
        },
        "r26" => Engine {
            unit: 74.0,
            fire: 4.0,
            noise: 1.0,
            seed: 26,
            shake: 0.4,
            knee: 0.7,
            profile: [
                -23, -14, -11, 0, -14, -14, -16, -7, -13, -10, -22, -20, -22, -25, -25, -25, -25, -26, -25, -25, -26, -29, -29, -29, -31,
                -32, -32, -34, -35, -36, -36, -35, -37, -37, -37, -37, -38, -39, -39, -39, -41, -41, -42, -43, -43, -44, -43, -43,
            ]
            .iter()
            .map(|&v| v as f64)
            .collect(),
            breath: [0.09, 0.17, 0.012],
            clatter: 1.0,
            clatter_floor: 0.4,
            whistle: None,
        },
        "laguna" => Engine {
            unit: 17.5,
            fire: 6.0,
            noise: 0.85,
            seed: 235,
            shake: 0.3,
            knee: 0.75,
            profile: (0..110)
                .map(|i| {
                    let n = (i + 1) as f64;
                    let first = [-20.0, -13.0, -7.0, -12.0, -15.0, 0.0, -14.0, -11.0, -9.0, -14.0, -16.0, -5.0];
                    let base = if i < 12 { first[i] } else { -8.0 - 14.0 * log2(n / 12.0) };
                    base + (if n > 12.0 && n % 6.0 == 0.0 { 6.0 } else { 0.0 }) + (if n > 12.0 { 2.0 * libm::sin(n * 2.3) } else { 0.0 })
                })
                .collect(),
            breath: [0.35, 0.5, 0.05],
            clatter: 6.0,
            clatter_floor: 0.15,
            whistle: Some([2600.0, 0.035]),
        },
        "calibra" => Engine {
            unit: 29.0,
            fire: 4.0,
            noise: 0.7,
            seed: 1996,
            shake: 0.25,
            knee: 0.72,
            profile: (0..90)
                .map(|i| {
                    let n = (i + 1) as f64;
                    let first = [-24.0, -11.0, -21.0, 0.0, -19.0, -9.0, -20.0, -5.0, -18.0, -13.0, -21.0, -10.0];
                    let base = if i < 12 { first[i] } else { -10.0 - 10.0 * log2(n / 12.0) };
                    base + (if n > 12.0 && n % 4.0 == 0.0 { 5.0 } else { 0.0 }) + (if n > 12.0 && n % 2.0 == 1.0 { -6.0 } else { 0.0 })
                })
                .collect(),
            breath: [0.28, 0.42, 0.03],
            clatter: 2.5,
            clatter_floor: 0.3,
            whistle: None,
        },
        _ => bail!("moteur inconnu : {name} (mp4_7a, r26, laguna, calibra)"),
    })
}

/// mulberry32 : le même son à chaque exécution.
struct Rng(i32);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5u32 as i32);
        let s = self.0 as u32;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

/// Un passe-bas à un pôle de k (0..1) sur une boucle, parcourue deux fois pour que sa fin rejoigne son début.
fn low_pass(x: &[f32], k: f64) -> Vec<f32> {
    let mut y = 0.0f64;
    let mut out = vec![0.0f32; x.len()];
    for pass in 0..2 {
        for i in 0..x.len() {
            y += k * (x[i] as f64 - y);
            if pass == 1 {
                out[i] = y as f32;
            }
        }
    }
    out
}

fn rms_of(x: &[f32]) -> f64 {
    let mut sum = 0.0f64;
    for &v in x {
        sum += v as f64 * v as f64;
    }
    (sum / x.len() as f64).sqrt()
}

/// Le contenu du .wav (et son RMS, son pic) du moteur `name`.
pub fn make(name: &str) -> Result<(Vec<u8>, f64, f64)> {
    let e = engine(name)?;
    let mut rng = Rng(e.seed);
    let phases: Vec<f64> = e.profile.iter().map(|_| rng.next() * 2.0 * PI).collect();

    // le souffle : du bruit à partir de 200 Hz environ, retombant au-dessus des passe-bas
    let white: Vec<f32> = (0..N).map(|_| (rng.next() * 2.0 - 1.0) as f32).collect();
    let under = low_pass(&low_pass(&white, e.breath[0]), e.breath[1]);
    let floor = low_pass(&under, e.breath[2]);
    let noise: Vec<f32> = under.iter().zip(&floor).map(|(&v, &f)| (v as f64 - f as f64) as f32).collect();

    // la force propre à chaque allumage, adoucie de l'un à l'autre
    let firings = (e.fire * e.unit * SECONDS as f64) as usize;
    let strength: Vec<f64> = (0..firings).map(|_| 1.0 - e.shake / 2.0 + e.shake * rng.next()).collect();
    let strength_at = |f: f64| -> f64 {
        let j = f.floor();
        let u = f - j;
        let ee = (1.0 - libm::cos(PI * u)) / 2.0;
        let j = j as usize;
        strength[j % firings] * (1.0 - ee) + strength[(j + 1) % firings] * ee
    };

    let mut lines = vec![0.0f32; N];
    let mut breath = vec![0.0f32; N];
    let amp: Vec<f64> = e.profile.iter().map(|db| js::pow(10.0, db / 20.0)).collect();
    for i in 0..N {
        let t = i as f64 / RATE as f64;
        // les tours dérivent d'environ 0,5 %
        let w = t + 0.0006 * libm::sin(2.0 * PI * 1.5 * t) + 0.0002 * libm::sin(2.0 * PI * 4.0 * t);
        let mut v = 0.0f64;
        for (n, a) in amp.iter().enumerate() {
            v += a * libm::sin(2.0 * PI * (n + 1) as f64 * e.unit * w + phases[n]);
        }
        let f = e.fire * e.unit * w;
        let firing = 0.5 - 0.5 * libm::cos(2.0 * PI * f);
        let s = strength_at(f);
        lines[i] = (v * (0.85 + 0.15 * s)) as f32;
        breath[i] = (noise[i] as f64 * s * (e.clatter_floor + (1.0 - e.clatter_floor) * js::pow(firing, e.clatter))) as f32;
    }
    let (ln, br) = (rms_of(&lines), rms_of(&breath));
    let n2 = js::pow(e.noise, 2.0);
    let mut out: Vec<f32> = (0..N)
        .map(|i| {
            (lines[i] as f64 / ln * (1.0 - n2 / (1.0 + n2)).sqrt() + breath[i] as f64 / br * e.noise / (1.0 + n2).sqrt()) as f32
        })
        .collect();
    // le sifflement des turbos, qui vacille un peu
    if let Some(w) = e.whistle {
        for (i, o) in out.iter_mut().enumerate().take(N) {
            let t = i as f64 / RATE as f64;
            *o = (*o as f64 + w[1] * std::f64::consts::SQRT_2 * libm::sin(2.0 * PI * w[0] * t + 3.0 * libm::sin(2.0 * PI * 2.0 * t))) as f32;
        }
    }
    // au volume voulu, les rares pics au-dessus de KNEE arrondis sous 1 (un limiteur doux)
    let room = 0.99 - e.knee;
    let limit = |v: f64| {
        if v.abs() < e.knee {
            v
        } else {
            js::sign(v) * (e.knee + room * libm::tanh((v.abs() - e.knee) / room))
        }
    };
    let level = rms_of(&out);
    for o in out.iter_mut() {
        *o = limit(*o as f64 * RMS / level) as f32;
    }
    let rms = rms_of(&out);
    let peak = out.iter().fold(0.0f64, |m, &v| js::max(m, (v as f64).abs()));

    // PCM 16 bits mono
    let mut wav = Vec::with_capacity(44 + N * 2);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&((36 + N * 2) as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&(RATE as u32).to_le_bytes());
    wav.extend_from_slice(&((RATE * 2) as u32).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&((N * 2) as u32).to_le_bytes());
    for &o in &out {
        let v = js::math_round((o as f64).clamp(-1.0, 1.0) * 32767.0) as i16;
        wav.extend_from_slice(&v.to_le_bytes());
    }
    Ok((wav, rms, peak))
}

/// `engine-sound [nom...]` : écrit `engine_<nom>.wav` dans `dir` (tous les moteurs par défaut).
pub fn run(names: &[String], dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let all: Vec<String> = NAMES.iter().map(|s| s.to_string()).collect();
    for name in if names.is_empty() { &all } else { names } {
        let (wav, rms, peak) = make(name)?;
        let path = dir.join(format!("engine_{name}.wav"));
        std::fs::write(&path, wav)?;
        println!("Wrote {} ({} s, RMS {}, peak {})", path.display(), SECONDS, js::to_fixed(rms, 2), js::to_fixed(peak, 2));
    }
    Ok(())
}
