//! Petite boîte à outils de maillage procédural (port de l'ancien `sources/meshlib.js`).
//! Repère du châssis : +x à gauche, +y en haut, +z vers l'avant.
//! Les calculs sont en f64 comme en JavaScript ; les conversions en f32 se font à l'écriture du GLB.

use crate::js;
use std::collections::HashMap;
use std::f64::consts::PI;

pub type V3 = [f64; 3];

/// Cible de morph (suspension) : numéro de la cible et poids.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Morph {
    pub t: u8,
    pub w: f64,
}

/// Un point d'anneau : position et morph éventuel (le 4e élément des tableaux JS).
#[derive(Clone, Copy, Debug)]
pub struct Pt {
    pub p: V3,
    pub m: Option<Morph>,
}

impl Pt {
    pub fn new(p: V3) -> Pt {
        Pt { p, m: None }
    }
}

pub fn pts(v: &[V3]) -> Vec<Pt> {
    v.iter().map(|p| Pt::new(*p)).collect()
}

/// Un maillage : positions à plat, indices, morph par sommet.
#[derive(Default, Clone)]
pub struct Part {
    pub pos: Vec<f64>,
    pub idx: Vec<usize>,
    pub morph: Vec<Option<Morph>>,
}

impl Part {
    pub fn new() -> Part {
        Part::default()
    }
    pub fn v(&mut self, x: f64, y: f64, z: f64) -> usize {
        self.vm(x, y, z, None)
    }
    pub fn vm(&mut self, x: f64, y: f64, z: f64, m: Option<Morph>) -> usize {
        self.pos.extend_from_slice(&[x, y, z]);
        self.morph.push(m);
        self.pos.len() / 3 - 1
    }
    pub fn v3(&mut self, p: V3) -> usize {
        self.v(p[0], p[1], p[2])
    }
    pub fn tri(&mut self, a: usize, b: usize, c: usize) {
        self.idx.extend_from_slice(&[a, b, c]);
    }
    pub fn quad(&mut self, a: usize, b: usize, c: usize, d: usize) {
        self.idx.extend_from_slice(&[a, b, c, a, c, d]);
    }
    pub fn count(&self) -> usize {
        self.pos.len() / 3
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn len(a: V3) -> f64 {
    js::hypot(&a)
}
/// `norm` de meshlib : `len(a) || 1`
pub fn norm(a: V3) -> V3 {
    let mut l = len(a);
    if l == 0.0 || l.is_nan() {
        l = 1.0;
    }
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Interpolation Catmull-Rom de lignes de clés `[z, a, b, ...]` en z (clés triées par z décroissant).
pub fn sample_keys<const N: usize>(keys: &[[f64; N]], z: f64) -> [f64; N] {
    let n = keys.len();
    let mut i = 0usize;
    while i < n - 2 && z < keys[i + 1][0] {
        i += 1;
    }
    let (i0, i1, i2, i3) = (i.saturating_sub(1), i, i + 1, (n - 1).min(i + 2));
    let (k0, k1, k2, k3) = (&keys[i0], &keys[i1], &keys[i2], &keys[i3]);
    let t = 1.0f64.min(0.0f64.max((z - k1[0]) / (k2[0] - k1[0])));
    let mut out = [0.0; N];
    out[0] = z;
    for c in 1..N {
        let d1 = k2[0] - k1[0];
        let m1 = if i0 == i1 { k2[c] - k1[c] } else { (k2[c] - k0[c]) / (k2[0] - k0[0]) * d1 };
        let m2 = if i3 == i2 { k2[c] - k1[c] } else { (k3[c] - k1[c]) / (k3[0] - k1[0]) * d1 };
        let t2 = t * t;
        let t3 = t2 * t;
        out[c] = (2.0 * t3 - 3.0 * t2 + 1.0) * k1[c]
            + (t3 - 2.0 * t2 + t) * m1
            + (-2.0 * t3 + 3.0 * t2) * k2[c]
            + (t3 - t2) * m2;
    }
    out
}

/// Réglages d'un anneau super-elliptique (`ring` : `{ w, top, bot, n = 2.5, xc = 0, taper = 1, N = 36 }`).
#[derive(Clone, Copy)]
pub struct RingSpec {
    pub w: f64,
    pub top: f64,
    pub bot: f64,
    pub n: f64,
    pub xc: f64,
    pub taper: f64,
    pub np: usize,
}

impl Default for RingSpec {
    fn default() -> Self {
        RingSpec { w: 0.0, top: 0.0, bot: 0.0, n: 2.5, xc: 0.0, taper: 1.0, np: 36 }
    }
}

/// Anneau fermé de `np` points à la profondeur z. Commence en haut au centre et part vers +x.
pub fn ring(z: f64, s: RingSpec) -> Vec<Pt> {
    let RingSpec { w, top, bot, n, xc, taper, np } = s;
    let yc = (top + bot) / 2.0;
    let h = (top - bot) / 2.0;
    let mut out = Vec::with_capacity(np);
    for k in 0..np {
        let t = 2.0 * PI * k as f64 / np as f64;
        let sn = js::sin(t);
        let c = js::cos(t);
        let sx = js::sign(sn) * js::pow(sn.abs(), 2.0 / n);
        let sy = js::sign(c) * js::pow(c.abs(), 2.0 / n);
        let ww = w * lerp(1.0, taper, smooth((sy + 1.0) / 2.0));
        out.push(Pt::new([xc + ww * sx, yc + h * sy, z]));
    }
    out
}

/// Miroir en x d'un anneau, dans l'ordre inverse (`r.map(p => [-p[0], p[1], p[2]]).reverse()`).
pub fn mirror_x(r: &[Pt]) -> Vec<Pt> {
    r.iter().map(|p| Pt::new([-p.p[0], p.p[1], p.p[2]])).rev().collect()
}

/// Quads entre anneaux consécutifs. `sel(i, k)` choisit le maillage (indice dans `parts`) du quad entre les
/// anneaux i/i+1 aux points k/k+1 (`None` : pas de quad).
pub fn loft_sel(
    rings: &[Vec<Pt>],
    parts: &mut [&mut Part],
    closed: bool,
    sel: impl Fn(usize, usize) -> Option<usize>,
) {
    let n = rings[0].len();
    let mut maps: Vec<HashMap<usize, usize>> = vec![HashMap::new(); parts.len()];
    let k_max = if closed { n } else { n - 1 };
    for i in 0..rings.len() - 1 {
        for k in 0..k_max {
            let Some(pi) = sel(i, k) else { continue };
            let k1 = (k + 1) % n;
            let mut vert = |ii: usize, kk: usize| -> usize {
                let key = ii * n + kk;
                if let Some(&v) = maps[pi].get(&key) {
                    return v;
                }
                let p = rings[ii][kk];
                let v = parts[pi].vm(p.p[0], p.p[1], p.p[2], p.m);
                maps[pi].insert(key, v);
                v
            };
            let a = vert(i, k);
            let b = vert(i, k1);
            let c = vert(i + 1, k1);
            let d = vert(i + 1, k);
            parts[pi].quad(a, b, c, d);
        }
    }
}

/// `loft` dans un seul maillage.
pub fn loft(rings: &[Vec<Pt>], part: &mut Part, closed: bool) {
    loft_sel(rings, &mut [part], closed, |_, _| Some(0));
}

/// Bouchon plat refermant un anneau (éventail de triangles). `front` : le bouchon regarde le côté +z.
pub fn cap(part: &mut Part, ps: &[Pt], front: bool) {
    let mut c = [0.0, 0.0, 0.0];
    for p in ps {
        c = add(c, p.p);
    }
    let l = ps.len() as f64;
    let c = [c[0] / l, c[1] / l, c[2] / l];
    let ci = part.v(c[0], c[1], c[2]);
    let vi: Vec<usize> = ps.iter().map(|p| part.vm(p.p[0], p.p[1], p.p[2], p.m)).collect();
    for k in 0..ps.len() {
        let a = vi[k];
        let b = vi[(k + 1) % ps.len()];
        if front {
            part.tri(ci, b, a);
        } else {
            part.tri(ci, a, b);
        }
    }
}

/// Un bouchon à partir de simples positions.
pub fn cap3(part: &mut Part, ps: &[V3], front: bool) {
    cap(part, &pts(ps), front)
}

/// Boîte alignée sur les axes, faces planes.
pub fn box_(part: &mut Part, cx: f64, cy: f64, cz: f64, sx: f64, sy: f64, sz: f64) {
    let (x0, x1) = (cx - sx / 2.0, cx + sx / 2.0);
    let (y0, y1) = (cy - sy / 2.0, cy + sy / 2.0);
    let (z0, z1) = (cz - sz / 2.0, cz + sz / 2.0);
    let mut f = |a: V3, b: V3, c: V3, d: V3| {
        let a = part.v3(a);
        let b = part.v3(b);
        let c = part.v3(c);
        let d = part.v3(d);
        part.quad(a, b, c, d);
    };
    f([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]); // dessus
    f([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]); // dessous
    f([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]); // +x
    f([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]); // -x
    f([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]); // avant
    f([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]); // arrière
}

/// Triangulation d'un polygone 2D simple par découpage d'oreilles.
pub fn triangulate(poly: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let n = poly.len();
    let mut area = 0.0;
    for (i, p) in poly.iter().enumerate() {
        let q = poly[(i + 1) % n];
        area = area + p[0] * q[1] - q[0] * p[1];
    }
    let mut idx: Vec<usize> = (0..n).collect();
    if area < 0.0 {
        idx.reverse();
    }
    let mut tris = Vec::new();
    let cr = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut guard = 0;
    while idx.len() > 3 && {
        let g = guard;
        guard += 1;
        g < 10000
    } {
        let mut clipped = false;
        for i in 0..idx.len() {
            let l = idx.len();
            let ia = idx[(i + l - 1) % l];
            let ib = idx[i];
            let ic = idx[(i + 1) % l];
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            if cr(a, b, c) <= 1e-12 {
                continue;
            }
            let mut inside = false;
            for &j in &idx {
                if j == ia || j == ib || j == ic {
                    continue;
                }
                let p = poly[j];
                if cr(a, b, p) >= 0.0 && cr(b, c, p) >= 0.0 && cr(c, a, p) >= 0.0 {
                    inside = true;
                    break;
                }
            }
            if inside {
                continue;
            }
            tris.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    }
    tris
}

/// Extrusion d'un polygone 2D le long d'un axe. `map(u, v, t)` place le point (u, v) à la coordonnée t.
pub fn extrude(part: &mut Part, poly: &[[f64; 2]], t0: f64, t1: f64, map: &dyn Fn(f64, f64, f64) -> V3) {
    let tris = triangulate(poly);
    for (t, flip) in [(t0, false), (t1, true)] {
        let vi: Vec<usize> = poly.iter().map(|p| part.v3(map(p[0], p[1], t))).collect();
        for &[a, b, c] in &tris {
            if flip {
                part.tri(vi[a], vi[c], vi[b]);
            } else {
                part.tri(vi[a], vi[b], vi[c]);
            }
        }
    }
    for i in 0..poly.len() {
        let p = poly[i];
        let q = poly[(i + 1) % poly.len()];
        let a = part.v3(map(p[0], p[1], t0));
        let b = part.v3(map(q[0], q[1], t0));
        let c = part.v3(map(q[0], q[1], t1));
        let d = part.v3(map(p[0], p[1], t1));
        part.quad(a, b, c, d);
    }
}

/// Rayon d'un tube : constant ou point par point.
pub enum Radius<'a> {
    Const(f64),
    Per(&'a [f64]),
}
impl From<f64> for Radius<'_> {
    fn from(r: f64) -> Self {
        Radius::Const(r)
    }
}
impl<'a> From<&'a [f64]> for Radius<'a> {
    fn from(r: &'a [f64]) -> Self {
        Radius::Per(r)
    }
}

#[derive(Clone, Copy)]
pub struct TubeOpts {
    pub sides: usize,
    pub caps: bool,
    pub flatten: f64,
}
impl Default for TubeOpts {
    fn default() -> Self {
        TubeOpts { sides: 8, caps: true, flatten: 1.0 }
    }
}

/// Tube balayé le long d'une polyligne dont les points peuvent porter un morph.
pub fn tube_m<'a>(part: &mut Part, ps: &[Pt], radius: impl Into<Radius<'a>>, o: TubeOpts) {
    let radius = radius.into();
    let mut rings: Vec<Vec<Pt>> = Vec::new();
    let mut up: V3 = [0.0, 1.0, 0.0];
    for i in 0..ps.len() {
        let prev = ps[i.saturating_sub(1)].p;
        let next = ps[(ps.len() - 1).min(i + 1)].p;
        let dir = norm(sub(next, prev));
        if dot(dir, up).abs() > 0.95 {
            up = [1.0, 0.0, 0.0];
        }
        let side = norm(cross(up, dir));
        up = norm(cross(dir, side));
        let r = match radius {
            Radius::Const(r) => r,
            Radius::Per(a) => a[i],
        };
        let mut pr = Vec::with_capacity(o.sides);
        for k in 0..o.sides {
            let a = 2.0 * PI * k as f64 / o.sides as f64;
            let off = add(mul(side, js::cos(a) * r), mul(up, js::sin(a) * r * o.flatten));
            pr.push(Pt {
                p: [ps[i].p[0] + off[0], ps[i].p[1] + off[1], ps[i].p[2] + off[2]],
                m: ps[i].m,
            });
        }
        rings.push(pr);
    }
    loft(&rings, part, true);
    if o.caps {
        cap(part, &rings[0], true);
        cap(part, &rings[rings.len() - 1], false);
    }
}

/// `tube` sur de simples positions.
pub fn tube<'a>(part: &mut Part, ps: &[V3], radius: impl Into<Radius<'a>>, o: TubeOpts) {
    tube_m(part, &pts(ps), radius, o)
}

/// Lisse une polyligne par subdivision de Catmull-Rom.
pub fn smooth_path(ps: &[V3], sub_: usize) -> Vec<V3> {
    let n = ps.len();
    let mut out = Vec::new();
    for i in 0..n - 1 {
        let p0 = ps[i.saturating_sub(1)];
        let p1 = ps[i];
        let p2 = ps[i + 1];
        let p3 = ps[(n - 1).min(i + 2)];
        for s in 0..sub_ {
            let t = s as f64 / sub_ as f64;
            let t2 = t * t;
            let t3 = t2 * t;
            let mut o = [0.0; 3];
            for c in 0..3 {
                o[c] = 0.5
                    * ((2.0 * p1[c])
                        + (-p0[c] + p2[c]) * t
                        + (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c]) * t2
                        + (-p0[c] + 3.0 * p1[c] - 3.0 * p2[c] + p3[c]) * t3);
            }
            out.push(o);
        }
    }
    out.push(ps[n - 1]);
    out
}

/// Profil d'aile dans le plan (z, y) : bord d'attaque en (0, 0), corde vers -z, bord de fuite relevé de
/// l'incidence. Cambrure inversée (appui). Boucle fermée de points.
pub fn airfoil(chord: f64, thickness: f64, camber: f64, aoa: f64) -> Vec<[f64; 2]> {
    let n = 9usize;
    let mut up = Vec::new();
    let mut lo = Vec::new();
    for i in 0..=n {
        let xi = 0.5 * (1.0 - js::cos(PI * i as f64 / n as f64));
        let yt = 5.0
            * thickness
            * (0.2969 * xi.sqrt() - 0.126 * xi - 0.3516 * xi * xi + 0.2843 * js::pow(xi, 3.0) - 0.1036 * js::pow(xi, 4.0));
        let yc = -camber * 4.0 * xi * (1.0 - xi);
        up.push([xi, yc + yt]);
        lo.push([xi, yc - yt]);
    }
    let mut lp = up;
    lp.extend(lo[1..lo.len() - 1].iter().rev().copied());
    let a = aoa * PI / 180.0;
    let (ca, sa) = (js::cos(a), js::sin(a));
    lp.iter().map(|&[x, y]| [-(x * ca - y * sa) * chord, (x * sa + y * ca) * chord]).collect()
}

/// Un poste d'une aile : (z, y) est le bord d'attaque.
#[derive(Clone, Copy)]
pub struct Station {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub scale: f64,
}

/// Élément d'aile : le profil lofté le long de l'envergure.
pub fn wing(part: &mut Part, profile: &[[f64; 2]], stations: &[Station]) {
    let rings: Vec<Vec<Pt>> = stations
        .iter()
        .map(|s| profile.iter().map(|&[pz, py]| Pt::new([s.x, s.y + py * s.scale, s.z + pz * s.scale])).collect())
        .collect();
    loft(&rings, part, true);
    cap(part, &rings[0], false);
    cap(part, &rings[rings.len() - 1], true);
}

#[derive(Clone, Copy)]
pub struct EllOpts {
    pub az0: f64,
    pub az1: f64,
    pub el0: f64,
    pub el1: f64,
    pub n_az: usize,
    pub n_el: usize,
}
impl Default for EllOpts {
    fn default() -> Self {
        EllOpts { az0: -PI, az1: PI, el0: -PI / 2.0, el1: PI / 2.0, n_az: 20, n_el: 12 }
    }
}

/// Ellipsoïde (sphère entière par défaut). Angles en radians : azimut autour de y (0 = +z), élévation.
pub fn ellipsoid(part: &mut Part, c: V3, r: V3, o: EllOpts) {
    let mut rings = Vec::new();
    for j in 0..=o.n_el {
        let el = lerp(o.el0, o.el1, j as f64 / o.n_el as f64);
        let mut pr = Vec::new();
        for i in 0..=o.n_az {
            let az = lerp(o.az0, o.az1, i as f64 / o.n_az as f64);
            pr.push(Pt::new([
                c[0] + r[0] * js::cos(el) * js::sin(az),
                c[1] + r[1] * js::sin(el),
                c[2] + r[2] * js::cos(el) * js::cos(az),
            ]));
        }
        rings.push(pr);
    }
    loft(&rings, part, false);
}

/// Normales lisses par sommet (celles que three.js calcule au chargement). Le tableau est un
/// `Float32Array` : chaque cumul est arrondi en f32.
pub fn compute_normals(part: &Part) -> Vec<f32> {
    let mut n = vec![0.0f32; part.pos.len()];
    let p = |i: usize| -> V3 { [part.pos[i * 3], part.pos[i * 3 + 1], part.pos[i * 3 + 2]] };
    for t in (0..part.idx.len()).step_by(3) {
        let (a, b, c) = (part.idx[t], part.idx[t + 1], part.idx[t + 2]);
        let fnrm = cross(sub(p(b), p(a)), sub(p(c), p(a)));
        for v in [a, b, c] {
            n[v * 3] = (n[v * 3] as f64 + fnrm[0]) as f32;
            n[v * 3 + 1] = (n[v * 3 + 1] as f64 + fnrm[1]) as f32;
            n[v * 3 + 2] = (n[v * 3 + 2] as f64 + fnrm[2]) as f32;
        }
    }
    for i in (0..n.len()).step_by(3) {
        let l = js::hypot(&[n[i] as f64, n[i + 1] as f64, n[i + 2] as f64]);
        if l > 0.0 {
            n[i] = (n[i] as f64 / l) as f32;
            n[i + 1] = (n[i + 1] as f64 / l) as f32;
            n[i + 2] = (n[i + 2] as f64 / l) as f32;
        } else {
            n[i + 1] = 1.0;
        }
    }
    n
}
