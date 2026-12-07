//! Port de l'ancien `simplify.js` : simplification de maillage par erreur quadrique (Garland et Heckbert). Les arêtes sont
//! contractées, les moins chères d'abord, jusqu'à ce que le maillage n'ait plus que `target` triangles. Les arêtes
//! ouvertes sont tenues par des plans qui les traversent ; une contraction qui retournerait une face, ou joindrait
//! deux nappes, est refusée.
//!
//! Les ordres d'itération (arêtes dans l'ordre d'insertion, voisins dans l'ordre d'apparition) sont ceux du JS : ils
//! départagent les coûts égaux dans le tas.

use crate::js;
use std::collections::{HashMap, HashSet};

type Entry = (f64, usize, usize, u32, u32, [f64; 3]);

/// `pos` : x, y, z à la suite ; `idx` : triangles à la suite. Renvoie (positions, indices).
pub fn simplify(pos: &[f64], idx: &[u32], target: usize) -> (Vec<f64>, Vec<u32>) {
    simplify_with(pos, idx, target, 1000.0)
}

pub fn simplify_with(pos: &[f64], idx: &[u32], target: usize, border: f64) -> (Vec<f64>, Vec<u32>) {
    let nv = pos.len() / 3;
    let mut p: Vec<f64> = pos.to_vec();
    let mut qd = vec![0.0f64; nv * 10];
    let mut f: Vec<usize> = idx.iter().map(|&v| v as usize).collect();
    let nf = f.len() / 3;
    let mut alive = vec![true; nf];
    let mut vf: Vec<Vec<usize>> = vec![Vec::new(); nv];
    for fi in 0..nf {
        for k in 0..3 {
            vf[f[fi * 3 + k]].push(fi);
        }
    }
    fn add_q(qd: &mut [f64], v: usize, a: f64, b: f64, c: f64, d: f64, w: f64) {
        let q = &mut qd[v * 10..v * 10 + 10];
        q[0] += w * a * a;
        q[1] += w * a * b;
        q[2] += w * a * c;
        q[3] += w * a * d;
        q[4] += w * b * b;
        q[5] += w * b * c;
        q[6] += w * b * d;
        q[7] += w * c * c;
        q[8] += w * c * d;
        q[9] += w * d * d;
    }
    fn normal(p: &[f64], a: usize, b: usize, c: usize) -> [f64; 3] {
        let (ux, uy, uz) = (p[b * 3] - p[a * 3], p[b * 3 + 1] - p[a * 3 + 1], p[b * 3 + 2] - p[a * 3 + 2]);
        let (vx, vy, vz) = (p[c * 3] - p[a * 3], p[c * 3 + 1] - p[a * 3 + 1], p[c * 3 + 2] - p[a * 3 + 2]);
        [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]
    }
    let ekey = |a: usize, b: usize| -> u64 {
        if a < b {
            (a * nv + b) as u64
        } else {
            (b * nv + a) as u64
        }
    };
    // les plans des faces, pondérés par l'aire
    let mut edge_faces: HashMap<u64, u32> = HashMap::new();
    let mut edge_order: Vec<u64> = Vec::new();
    for fi in 0..nf {
        let (a, b, c) = (f[fi * 3], f[fi * 3 + 1], f[fi * 3 + 2]);
        let n = normal(&p, a, b, c);
        let l = js::hypot(&n);
        if l == 0.0 {
            continue;
        }
        let (x, y, z) = (n[0] / l, n[1] / l, n[2] / l);
        let d = -(x * p[a * 3] + y * p[a * 3 + 1] + z * p[a * 3 + 2]);
        for v in [a, b, c] {
            add_q(&mut qd, v, x, y, z, d, l / 2.0);
        }
        for (u, w) in [(a, b), (b, c), (c, a)] {
            let k = ekey(u, w);
            match edge_faces.get_mut(&k) {
                Some(n) => *n += 1,
                None => {
                    edge_faces.insert(k, 1);
                    edge_order.push(k);
                }
            }
        }
    }
    // les arêtes ouvertes : un plan par l'arête, en travers de la face
    for fi in 0..nf {
        let (a, b, c) = (f[fi * 3], f[fi * 3 + 1], f[fi * 3 + 2]);
        let n = normal(&p, a, b, c);
        for (u, w) in [(a, b), (b, c), (c, a)] {
            if edge_faces.get(&ekey(u, w)) != Some(&1) {
                continue;
            }
            let e = [p[w * 3] - p[u * 3], p[w * 3 + 1] - p[u * 3 + 1], p[w * 3 + 2] - p[u * 3 + 2]];
            let m = [e[1] * n[2] - e[2] * n[1], e[2] * n[0] - e[0] * n[2], e[0] * n[1] - e[1] * n[0]];
            let l = js::hypot(&m);
            if l == 0.0 {
                continue;
            }
            let (x, y, z) = (m[0] / l, m[1] / l, m[2] / l);
            let d = -(x * p[u * 3] + y * p[u * 3 + 1] + z * p[u * 3 + 2]);
            let wt = border * js::hypot(&e);
            add_q(&mut qd, u, x, y, z, d, wt);
            add_q(&mut qd, w, x, y, z, d, wt);
        }
    }
    let err_at = |q: &[f64; 10], x: f64, y: f64, z: f64| -> f64 {
        q[0] * x * x + 2.0 * q[1] * x * y + 2.0 * q[2] * x * z + 2.0 * q[3] * x + q[4] * y * y + 2.0 * q[5] * y * z + 2.0 * q[6] * y
            + q[7] * z * z
            + 2.0 * q[8] * z
            + q[9]
    };
    // le coût d'une arête et où ses deux bouts se rejoindraient
    let plan = |p: &[f64], qd: &[f64], a: usize, b: usize| -> (f64, [f64; 3]) {
        let mut q = [0.0f64; 10];
        for i in 0..10 {
            q[i] = qd[a * 10 + i] + qd[b * 10 + i];
        }
        let mut cands: Vec<[f64; 3]> = vec![
            [p[a * 3], p[a * 3 + 1], p[a * 3 + 2]],
            [p[b * 3], p[b * 3 + 1], p[b * 3 + 2]],
            [(p[a * 3] + p[b * 3]) / 2.0, (p[a * 3 + 1] + p[b * 3 + 1]) / 2.0, (p[a * 3 + 2] + p[b * 3 + 2]) / 2.0],
        ];
        let det = q[0] * (q[4] * q[7] - q[5] * q[5]) - q[1] * (q[1] * q[7] - q[5] * q[2]) + q[2] * (q[1] * q[5] - q[4] * q[2]);
        let scale = (q[0] * q[4] * q[7]).abs() + 1e-30;
        if det.abs() > 1e-9 * scale {
            let i = 1.0 / det;
            let (b0, b1, b2) = (-q[3], -q[6], -q[8]);
            let x = i * (b0 * (q[4] * q[7] - q[5] * q[5]) - q[1] * (b1 * q[7] - q[5] * b2) + q[2] * (b1 * q[5] - q[4] * b2));
            let y = i * (q[0] * (b1 * q[7] - b2 * q[5]) - b0 * (q[1] * q[7] - q[5] * q[2]) + q[2] * (q[1] * b2 - b1 * q[2]));
            let z = i * (q[0] * (q[4] * b2 - q[5] * b1) - q[1] * (q[1] * b2 - b1 * q[2]) + b0 * (q[1] * q[5] - q[4] * q[2]));
            let len = js::hypot(&[p[a * 3] - p[b * 3], p[a * 3 + 1] - p[b * 3 + 1], p[a * 3 + 2] - p[b * 3 + 2]]);
            let m = cands[2];
            if js::hypot(&[x - m[0], y - m[1], z - m[2]]) < len {
                cands.push([x, y, z]);
            }
        }
        let mut best = cands[0];
        let mut cost = f64::INFINITY;
        for c in &cands {
            let e = err_at(&q, c[0], c[1], c[2]);
            if e < cost {
                cost = e;
                best = *c;
            }
        }
        (js::max(0.0, cost), best)
    };
    // un tas binaire d'arêtes par coût ; les entrées périmées sont sautées (chaque sommet a un cachet)
    let mut stamp = vec![0u32; nv];
    let mut heap: Vec<Entry> = Vec::new();
    fn push(heap: &mut Vec<Entry>, e: Entry) {
        heap.push(e);
        let mut i = heap.len() - 1;
        while i > 0 {
            let par = (i - 1) >> 1;
            if heap[par].0 <= e.0 {
                break;
            }
            heap[i] = heap[par];
            i = par;
        }
        heap[i] = e;
    }
    fn pop(heap: &mut Vec<Entry>) -> Entry {
        let top = heap[0];
        let last = heap.pop().unwrap();
        if !heap.is_empty() {
            let mut i = 0;
            loop {
                let l = 2 * i + 1;
                let r = l + 1;
                let mut m = i;
                let mv = |heap: &Vec<Entry>, j: usize| if j == i { last.0 } else { heap[j].0 };
                if l < heap.len() && heap[l].0 < mv(heap, m) {
                    m = l;
                }
                if r < heap.len() && heap[r].0 < mv(heap, m) {
                    m = r;
                }
                if m == i {
                    break;
                }
                heap[i] = heap[m];
                i = m;
            }
            heap[i] = last;
        }
        top
    }
    for &k in &edge_order {
        let (a, b) = ((k / nv as u64) as usize, (k % nv as u64) as usize);
        let (c, pt) = plan(&p, &qd, a, b);
        push(&mut heap, (c, a, b, stamp[a], stamp[b], pt));
    }
    // les voisins d'un sommet, dans l'ordre d'apparition
    let neighbours = |f: &[usize], vf: &[Vec<usize>], alive: &[bool], v: usize| -> Vec<usize> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for &fi in &vf[v] {
            if alive[fi] {
                for k in 0..3 {
                    let w = f[fi * 3 + k];
                    if w != v && seen.insert(w) {
                        out.push(w);
                    }
                }
            }
        }
        out
    };
    let mut faces = nf;
    while faces > target && !heap.is_empty() {
        let (_, a, b, sa, sb, pt) = pop(&mut heap);
        if stamp[a] != sa || stamp[b] != sb {
            continue;
        }
        // la condition de lien : les deux bouts ne partagent que les coins des faces posées sur l'arête
        let na = neighbours(&f, &vf, &alive, a);
        let nb: HashSet<usize> = neighbours(&f, &vf, &alive, b).into_iter().collect();
        if !na.contains(&b) {
            continue;
        }
        let shared = na.iter().filter(|v| nb.contains(v)).count();
        let on_edge = vf[a].iter().filter(|&&fi| alive[fi] && (f[fi * 3] == b || f[fi * 3 + 1] == b || f[fi * 3 + 2] == b)).count();
        if shared != on_edge {
            continue;
        }
        // aucune face retournée
        let mut ok = true;
        'outer: for v in [a, b] {
            for &fi in &vf[v] {
                if !alive[fi] {
                    continue;
                }
                let c = [f[fi * 3], f[fi * 3 + 1], f[fi * 3 + 2]];
                if c.contains(&a) && c.contains(&b) {
                    continue;
                }
                let before = normal(&p, c[0], c[1], c[2]);
                let save = [p[v * 3], p[v * 3 + 1], p[v * 3 + 2]];
                p[v * 3] = pt[0];
                p[v * 3 + 1] = pt[1];
                p[v * 3 + 2] = pt[2];
                let after = normal(&p, c[0], c[1], c[2]);
                p[v * 3] = save[0];
                p[v * 3 + 1] = save[1];
                p[v * 3 + 2] = save[2];
                let (lb, la) = (js::hypot(&before), js::hypot(&after));
                if la == 0.0 || (before[0] * after[0] + before[1] * after[1] + before[2] * after[2]) < 0.3 * lb * la {
                    ok = false;
                    break 'outer;
                }
            }
        }
        if !ok {
            continue;
        }
        // b dans a
        p[a * 3] = pt[0];
        p[a * 3 + 1] = pt[1];
        p[a * 3 + 2] = pt[2];
        for i in 0..10 {
            qd[a * 10 + i] += qd[b * 10 + i];
        }
        let vb = std::mem::take(&mut vf[b]);
        for fi in vb {
            if !alive[fi] {
                continue;
            }
            let c = [f[fi * 3], f[fi * 3 + 1], f[fi * 3 + 2]];
            if c.contains(&a) {
                alive[fi] = false;
                faces -= 1;
                continue;
            }
            for k in 0..3 {
                if f[fi * 3 + k] == b {
                    f[fi * 3 + k] = a;
                }
            }
            vf[a].push(fi);
        }
        vf[a].retain(|&fi| alive[fi]);
        stamp[a] += 1;
        stamp[b] += 1;
        for v in neighbours(&f, &vf, &alive, a) {
            let (c, pt) = plan(&p, &qd, a, v);
            push(&mut heap, (c, a, v, stamp[a], stamp[v], pt));
        }
    }
    // compacté
    let mut remap = vec![usize::MAX; nv];
    let (mut out, mut oi) = (Vec::new(), Vec::new());
    for fi in 0..nf {
        if alive[fi] {
            for k in 0..3 {
                let v = f[fi * 3 + k];
                if remap[v] == usize::MAX {
                    remap[v] = out.len() / 3;
                    out.extend_from_slice(&p[v * 3..v * 3 + 3]);
                }
                oi.push(remap[v] as u32);
            }
        }
    }
    (out, oi)
}
