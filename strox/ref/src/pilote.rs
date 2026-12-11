//! Pilote automatique : conduit le moteur D'ORIGINE (wasm) sur un circuit avec les 5 commandes booléennes,
//! pour produire de vrais tours de circuit à rejouer ensuite en boucle ouverte (voir `scenarios::pilote`).
//!
//! Principe, déterministe et sans aléa :
//!
//! 1. **Ligne de course.** Les points de passage (centre du détecteur de chaque pièce, dans l'ordre de
//!    `cp_order`), puis l'arrivée, sont reliés depuis le départ par un plus court chemin A* sur une grille de
//!    cases de 2 m posée sur les surfaces « vers le haut » de la géométrie de collision (les parois la
//!    découpent : une case traversée par un mur est fermée, un dénivelé sur surface plate n'est pas franchi).
//!    Sans route, des « sauts » (tremplins) coûteux sont permis, puis à défaut une ligne droite. Le coût d'une case
//!    augmente près du bord de la route (distance au bord < 28 m), ce qui recentre le chemin. Le chemin est
//!    lissé et rééchantillonné tous les 2,5 m.
//! 2. **Profil de vitesse.** Pour chaque point, vitesse maximale en courbe `sqrt(a_lat / courbure)`, puis une
//!    passe arrière qui impose de pouvoir freiner à temps (décélération prudente).
//! 3. **Conduite.** À chaque pas, d'après le seul état de l'original : on vise le point de la ligne situé à
//!    une distance qui croît avec la vitesse ; l'angle entre l'avant de la voiture et cette cible donne une
//!    demande de braquage continue, transformée en gauche/droite/rien par un modulateur sigma-delta
//!    (le braquage du moteur est lissé, la moyenne de ces impulsions fait un braquage proportionnel) ;
//!    haut / rien / bas selon l'écart entre la vitesse et la vitesse cible.
//! 4. **Fin.** Arrivée franchie, durée maximale atteinte, ou voiture bloquée (après quelques manœuvres de
//!    marche arrière).

use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}, path::Path};

use anyhow::{Context, Result, bail};
use polysim::data_reader::{assets, checkpoint_ids, finish_ids};

use crate::{Banc, Commandes, geometrie::{GeometriePiste, geometrie}};

#[allow(dead_code, unused_imports, clippy::all)]
#[path = "../vendor/polysim/src/simulation/types.rs"]
mod types;
#[allow(dead_code, unused_imports, clippy::all)]
#[path = "../vendor/polysim/src/simulation/track.rs"]
mod track;

/// Côté d'une case de la grille de planification, en mètres.
const CASE: f32 = 2.0;
/// Écart de hauteur maximal entre deux cases voisines pour qu'on puisse rouler de l'une à l'autre, en mètres.
const MARCHE_MAX: f32 = 2.0;
/// Idem entre deux surfaces plates (bordures, dessus de murs : on ne les monte pas).
const MARCHE_PLAT: f32 = 0.5;
/// Pas d'échantillonnage de la ligne de course, en mètres.
pub(crate) const PAS_LIGNE: f32 = 2.5;
/// Accélération latérale supposée tenable en courbe, m/s².
const A_LATERALE: f32 = 10.0;
/// Décélération de freinage supposée, m/s² (prudente).
const A_FREINAGE: f32 = 11.0;
/// Vitesse maximale visée, m/s.
const V_MAX: f32 = 90.0;
/// Portée maximale d'un saut entre deux surfaces, en cases.
const RAYON_SAUT: i32 = 60;

/// Résultat d'un tour du pilote.
#[derive(Debug, Clone)]
pub struct ResultatPilote {
    /// Commandes de chaque pas (le pas `k` est joué avec `commandes[k]`).
    pub commandes: Vec<Commandes>,
    /// Pas auquel l'arrivée est franchie (temps du tour en ms), s'il y en a un.
    pub arrivee_ms: Option<u32>,
    /// Prochain point de passage à la fin (= nombre de points de passage franchis).
    pub points_franchis: u16,
    /// Nombre de points de passage de la piste.
    pub points_total: u16,
    /// La voiture est restée bloquée.
    pub bloque: bool,
}

impl ResultatPilote {
    /// Résumé d'une ligne.
    pub fn resume(&self) -> String {
        let fin = match (self.arrivee_ms, self.bloque) {
            (Some(ms), _) => format!("arrivée en {:.3} s", ms as f64 / 1000.0),
            (None, true) => "bloqué".to_string(),
            (None, false) => "durée maximale atteinte".to_string(),
        };
        format!(
            "{} pas ({:.1} s), points de passage {}/{}, {fin}",
            self.commandes.len(),
            self.commandes.len() as f64 / 1000.0,
            self.points_franchis,
            self.points_total
        )
    }
}

// ───────────────────────── Ligne de course ─────────────────────────

type V3 = [f32; 3];

/// Rotation d'un vecteur par un quaternion (x, y, z, w).
fn tourner(v: V3, q: [f64; 4]) -> V3 {
    let (x, y, z) = (v[0] as f64, v[1] as f64, v[2] as f64);
    let [qx, qy, qz, qw] = q;
    let tx = 2.0 * (qy * z - qz * y);
    let ty = 2.0 * (qz * x - qx * z);
    let tz = 2.0 * (qx * y - qy * x);
    [
        (x + qw * tx + qy * tz - qz * ty) as f32,
        (y + qw * ty + qz * tx - qx * tz) as f32,
        (z + qw * tz + qx * ty - qy * tx) as f32,
    ]
}

/// Points à franchir dans l'ordre : centre des détecteurs des points de passage (par `cp_order`), puis arrivée
/// (le bloc d'arrivée le plus proche du dernier point de passage).
fn points_de_passage(code: &str, depart: V3) -> Result<Vec<V3>> {
    let info = track::decode_track(code)?;
    let parts: HashMap<u32, &polysim::data_reader::TrackPart> = assets().track_parts.iter().map(|p| (p.id, p)).collect();
    let (cp_ids, fin_ids) = (checkpoint_ids(), finish_ids());
    let centre = |id: u8, b: &polytrack_codes::v6::Block| -> V3 {
        let pos = [
            (b.x as i32 + info.min_x) as f32 * types::PART_SIZE,
            (b.y as i32 + info.min_y) as f32 * types::PART_SIZE,
            (b.z as i32 + info.min_z) as f32 * types::PART_SIZE,
        ];
        let c = parts.get(&(id as u32)).and_then(|p| p.detector.as_ref()).map_or([0.0; 3], |d| d.center);
        let r = tourner(c, types::face_rotation(b.dir, b.rotation));
        [pos[0] + r[0], pos[1] + r[1], pos[2] + r[2]]
    };
    let mut points: Vec<(u16, V3)> = Vec::new();
    let mut arrivees: Vec<V3> = Vec::new();
    for p in &info.parts {
        for b in &p.blocks {
            if cp_ids.contains(&p.id) {
                if let Some(o) = b.cp_order {
                    if !points.iter().any(|(n, _)| *n == o) {
                        points.push((o, centre(p.id, b)));
                    }
                }
            }
            if fin_ids.contains(&p.id) {
                arrivees.push(centre(p.id, b));
            }
        }
    }
    points.sort_by_key(|(o, _)| *o);
    let mut ordre: Vec<V3> = points.into_iter().map(|(_, c)| c).collect();
    let dernier = ordre.last().copied().unwrap_or(depart);
    let d2 = |a: V3, b: V3| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
    let arrivee = arrivees
        .into_iter()
        .min_by(|a, b| d2(*a, dernier).total_cmp(&d2(*b, dernier)))
        .context("aucune arrivée sur la piste")?;
    ordre.push(arrivee);
    Ok(ordre)
}

/// Grille des surfaces roulables.
struct Grille {
    /// (ix, iz, hauteur) de chaque case roulable.
    noeuds: Vec<(i32, i32, f32)>,
    index: HashMap<(i32, i32), Vec<usize>>,
    /// Voisins (indice, longueur).
    voisins: Vec<Vec<(usize, f32)>>,
    /// Distance au bord de la route (en cases).
    bord: Vec<f32>,
}

impl Grille {
    fn construire(geo: &GeometriePiste) -> Self {
        let mut hauteurs: HashMap<(i32, i32), Vec<(f32, f32)>> = HashMap::new();
        let mut murs: HashMap<(i32, i32), Vec<f32>> = HashMap::new();
        for t in &geo.triangles {
            let u = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
            let w = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
            let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
            let norme = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if norme < 1e-9 {
                continue;
            }
            if n[1].abs() / norme < 0.3 {
                // paroi : on la marque (échantillonnée tous les ~0,7 m) pour fermer les cases qu'elle traverse
                let long = [u, w, [t[2][0] - t[1][0], t[2][1] - t[1][1], t[2][2] - t[1][2]]]
                    .iter()
                    .map(|e| (e[0] * e[0] + e[1] * e[1] + e[2] * e[2]).sqrt())
                    .fold(0.0f32, f32::max);
                let m = ((long / 0.7).ceil() as usize).max(1);
                for i in 0..=m {
                    for j in 0..=(m - i) {
                        let (a, b) = (i as f32 / m as f32, j as f32 / m as f32);
                        let c = 1.0 - a - b;
                        let p = [0, 1, 2].map(|k| a * t[0][k] + b * t[1][k] + c * t[2][k]);
                        murs.entry(((p[0] / CASE).floor() as i32, (p[2] / CASE).floor() as i32)).or_default().push(p[1]);
                    }
                }
                continue;
            }
            if n[1] / norme < 0.3 {
                continue; // dessous
            }
            let (ax, az) = (t[0][0], t[0][2]);
            let det = (t[1][2] - t[2][2]) * (ax - t[2][0]) + (t[2][0] - t[1][0]) * (az - t[2][2]);
            if det.abs() < 1e-9 {
                continue;
            }
            let xmin = t.iter().map(|v| v[0]).fold(f32::MAX, f32::min);
            let xmax = t.iter().map(|v| v[0]).fold(f32::MIN, f32::max);
            let zmin = t.iter().map(|v| v[2]).fold(f32::MAX, f32::min);
            let zmax = t.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
            for ix in (xmin / CASE).floor() as i32..=(xmax / CASE).ceil() as i32 {
                for iz in (zmin / CASE).floor() as i32..=(zmax / CASE).ceil() as i32 {
                    let (x, z) = ((ix as f32 + 0.5) * CASE, (iz as f32 + 0.5) * CASE);
                    let a = ((t[1][2] - t[2][2]) * (x - t[2][0]) + (t[2][0] - t[1][0]) * (z - t[2][2])) / det;
                    let b = ((t[2][2] - t[0][2]) * (x - t[2][0]) + (t[0][0] - t[2][0]) * (z - t[2][2])) / det;
                    let c = 1.0 - a - b;
                    if a >= 0.0 && b >= 0.0 && c >= 0.0 {
                        hauteurs.entry((ix, iz)).or_default().push((a * t[0][1] + b * t[1][1] + c * t[2][1], n[1] / norme));
                    }
                }
            }
        }
        // une case par couche de hauteur (surfaces superposées : ponts, boucles)
        let mut noeuds = Vec::new();
        let mut pente: Vec<bool> = Vec::new();
        let mut index: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        let mut cles: Vec<_> = hauteurs.keys().copied().collect();
        cles.sort();
        for k in cles {
            let mut hs = hauteurs[&k].clone();
            hs.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut couches: Vec<(f32, u32, bool)> = Vec::new();
            for (h, ny) in hs {
                match couches.last_mut() {
                    Some((m, n, plat)) if h - *m / (*n as f32) < 0.4 => {
                        *m += h;
                        *n += 1;
                        *plat &= ny > 0.97;
                    }
                    _ => couches.push((h, 1, ny > 0.97)),
                }
            }
            for (m, n, plat) in couches {
                let h = m / n as f32;
                // case fermée par une paroi qui la traverse au-dessus du sol
                if murs.get(&k).is_some_and(|ys| ys.iter().any(|&y| y > h + 0.3 && y < h + 3.5)) {
                    continue;
                }
                index.entry(k).or_default().push(noeuds.len());
                noeuds.push((k.0, k.1, h));
                pente.push(!plat);
            }
        }
        let mut voisins = vec![Vec::new(); noeuds.len()];
        for (i, &(ix, iz, h)) in noeuds.iter().enumerate() {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    let Some(l) = index.get(&(ix + dx, iz + dz)) else { continue };
                    // la couche la plus proche en hauteur, si la marche est franchissable
                    if let Some(&j) = l.iter().min_by(|a, b| (noeuds[**a].2 - h).abs().total_cmp(&(noeuds[**b].2 - h).abs())) {
                        let limite = if pente[i] || pente[j] { MARCHE_MAX } else { MARCHE_PLAT };
                        if (noeuds[j].2 - h).abs() <= limite {
                            let long = if dx != 0 && dz != 0 { 1.414 } else { 1.0 } * CASE;
                            voisins[i].push((j, long));
                        }
                    }
                }
            }
        }
        // distance au bord : BFS depuis les cases qui ont moins de 8 voisins
        let mut bord = vec![f32::MAX; noeuds.len()];
        let mut file = std::collections::VecDeque::new();
        for i in 0..noeuds.len() {
            if voisins[i].len() < 8 {
                bord[i] = 0.0;
                file.push_back(i);
            }
        }
        while let Some(i) = file.pop_front() {
            for &(j, _) in &voisins[i] {
                if bord[j] > bord[i] + 1.0 {
                    bord[j] = bord[i] + 1.0;
                    file.push_back(j);
                }
            }
        }
        Self { noeuds, index, voisins, bord }
    }

    fn position(&self, i: usize) -> V3 {
        let (ix, iz, h) = self.noeuds[i];
        [(ix as f32 + 0.5) * CASE, h, (iz as f32 + 0.5) * CASE]
    }

    /// Case la plus proche d'un point (la hauteur compte : on cherche la surface juste sous `p`, `p` étant
    /// au-dessus de la route de `hauteur_max` environ : la couche dont la hauteur colle le mieux est préférée).
    fn plus_proche(&self, p: V3, hauteur_max: f32) -> Option<usize> {
        let (cx, cz) = ((p[0] / CASE).floor() as i32, (p[2] / CASE).floor() as i32);
        let mut meilleur: Option<(f32, usize)> = None;
        for r in 0..=20i32 {
            for dx in -r..=r {
                for dz in -r..=r {
                    if dx.abs().max(dz.abs()) != r {
                        continue;
                    }
                    for &i in self.index.get(&(cx + dx, cz + dz)).map_or(&[][..], |v| &v[..]) {
                        let q = self.position(i);
                        let dh = p[1] - q[1];
                        let pen = (dh - hauteur_max).abs();
                        let d = ((q[0] - p[0]).powi(2) + (q[2] - p[2]).powi(2)).sqrt() + pen * 3.0;
                        if meilleur.is_none_or(|(m, _)| d < m) {
                            meilleur = Some((d, i));
                        }
                    }
                }
            }
            if meilleur.is_some_and(|(m, _)| m <= (r as f32) * CASE) {
                break;
            }
        }
        meilleur.map(|(_, i)| i)
    }

    /// Plus court chemin (A*) de `a` à `b`, coût majoré près du bord.
    fn chemin(&self, a: usize, b: usize, sauts: bool) -> Option<Vec<usize>> {
        let pb = self.position(b);
        let h = |i: usize| {
            let p = self.position(i);
            ((p[0] - pb[0]).powi(2) + (p[2] - pb[2]).powi(2)).sqrt()
        };
        let mut g = vec![f32::MAX; self.noeuds.len()];
        let mut pere = vec![usize::MAX; self.noeuds.len()];
        let mut tas = BinaryHeap::new();
        g[a] = 0.0;
        tas.push(Reverse(((h(a) * 100.0) as u64, a)));
        while let Some(Reverse((_, i))) = tas.pop() {
            if i == b {
                let mut c = vec![b];
                let mut k = b;
                while k != a {
                    k = pere[k];
                    c.push(k);
                }
                c.reverse();
                return Some(c);
            }
            for &(j, long) in &self.voisins[i] {
                let proche = (14.0 - self.bord[j]).max(0.0);
                let cout = long * (1.0 + 1.0 * proche);
                let ng = g[i] + cout;
                if ng < g[j] {
                    g[j] = ng;
                    pere[j] = i;
                    tas.push(Reverse((((ng + h(j)) * 100.0) as u64, j)));
                }
            }
            // saut : depuis un bord de route, dans la direction d'arrivée, vers une surface plus basse ou presque à
            // la même hauteur (tremplin) ; coût élevé pour ne sauter que faute de route
            if sauts && self.bord[i] == 0.0 {
                let q = self.position(i);
                let (mut dx, mut dz) = if i == a {
                    (pb[0] - q[0], pb[2] - q[2])
                } else {
                    let p = self.position(pere[i]);
                    (q[0] - p[0], q[2] - p[2])
                };
                let n = dx.hypot(dz);
                if n > 1e-3 {
                    (dx, dz) = (dx / n, dz / n);
                    let (ix, iz, _) = self.noeuds[i];
                    let r = RAYON_SAUT;
                    for cx in -r..=r {
                        for cz in -r..=r {
                            let d = ((cx * cx + cz * cz) as f32).sqrt();
                            if d < 3.0 || d > r as f32 || (cx as f32 * dx + cz as f32 * dz) / d < 0.7 {
                                continue;
                            }
                            for &j in self.index.get(&(ix + cx, iz + cz)).map_or(&[][..], |v| &v[..]) {
                                let dh = self.noeuds[j].2 - q[1];
                                if !(-45.0..=3.0).contains(&dh) {
                                    continue;
                                }
                                let ng = g[i] + d * CASE * 4.0 + 40.0;
                                if ng < g[j] {
                                    g[j] = ng;
                                    pere[j] = i;
                                    tas.push(Reverse((((ng + h(j)) * 100.0) as u64, j)));
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }
}

/// Ligne de course : points rééchantillonnés tous les `PAS_LIGNE` m, avec la vitesse maximale en chaque point.
pub struct Ligne {
    pub points: Vec<V3>,
    /// Vitesse maximale en chaque point (m/s), freinage anticipé compris.
    pub vitesse: Vec<f32>,
    /// Indice, dans `points`, du point de chaque point de passage puis de l'arrivée.
    pub jalons: Vec<usize>,
}

/// Construit la ligne de course d'une piste.
pub fn ligne_de_course(code: &str) -> Result<Ligne> {
    let geo = geometrie(code)?;
    let grille = Grille::construire(&geo);
    if grille.noeuds.is_empty() {
        bail!("aucune surface roulable dans la géométrie de la piste");
    }
    let mut cibles = vec![geo.depart_position];
    cibles.extend(points_de_passage(code, geo.depart_position)?);
    // le détecteur est à ~3,5 m au-dessus de la route
    let mut noeuds_cibles = Vec::new();
    for (k, c) in cibles.iter().enumerate() {
        let n = grille
            .plus_proche(*c, if k == 0 { 0.35 } else { 3.5 })
            .with_context(|| format!("aucune route près du point {k} {c:?}"))?;
        noeuds_cibles.push(n);
    }
    let mut brut: Vec<V3> = Vec::new();
    let mut fins = Vec::new();
    for k in 0..noeuds_cibles.len() - 1 {
        let a = noeuds_cibles[k];
        let b = noeuds_cibles[k + 1];
        let chemin = grille.chemin(a, b, false).or_else(|| {
            eprintln!("pilote : pas de route entre les points {k} et {}, passage par des sauts", k + 1);
            grille.chemin(a, b, true)
        });
        match chemin {
            Some(c) => brut.extend(c.iter().map(|&i| grille.position(i))),
            None => {
                // surfaces non reliées (tremplin, boucle, pièce non roulable pour la grille) : ligne droite
                eprintln!("pilote : aucun chemin entre les points {k} et {} ({:?} -> {:?}), ligne droite", k + 1, cibles[k], cibles[k + 1]);
                let (p, q) = (grille.position(a), grille.position(b));
                let long = (p[0] - q[0]).hypot(p[2] - q[2]);
                let m = ((long / CASE).ceil() as usize).max(1);
                brut.extend((0..=m).map(|i| {
                    let t = i as f32 / m as f32;
                    [0, 1, 2].map(|c| p[c] + (q[c] - p[c]) * t)
                }));
            }
        }
        fins.push(brut.len() - 1);
    }
    // lissage : moyenne glissante sur ±5 points (± 10 m), sans bouger les extrémités
    let n = brut.len();
    let mut lisse = brut.clone();
    for i in 0..n {
        let r = 3.min(i).min(n - 1 - i);
        let mut s = [0.0f32; 3];
        for j in i - r..=i + r {
            for k in 0..3 {
                s[k] += brut[j][k];
            }
        }
        for k in 0..3 {
            lisse[i][k] = s[k] / (2 * r + 1) as f32;
        }
    }
    // rééchantillonnage à pas constant ; les jalons suivent
    let mut abscisse = vec![0.0f32];
    for i in 1..n {
        let d = ((lisse[i][0] - lisse[i - 1][0]).powi(2) + (lisse[i][2] - lisse[i - 1][2]).powi(2)).sqrt();
        abscisse.push(abscisse[i - 1] + d);
    }
    let total = abscisse[n - 1];
    let mut points = Vec::new();
    let mut s = 0.0;
    let mut i = 0;
    while s <= total {
        while i + 1 < n - 1 && abscisse[i + 1] < s {
            i += 1;
        }
        let d = (abscisse[i + 1] - abscisse[i]).max(1e-6);
        let t = ((s - abscisse[i]) / d).clamp(0.0, 1.0);
        points.push([0, 1, 2].map(|k| lisse[i][k] + (lisse[i + 1][k] - lisse[i][k]) * t));
        s += PAS_LIGNE;
    }
    let jalons: Vec<usize> = fins
        .iter()
        .map(|&f| ((abscisse[f] / PAS_LIGNE).round() as usize).min(points.len() - 1))
        .collect();

    // vitesse maximale en courbe, puis freinage anticipé (passe arrière)
    let m = points.len();
    let cap = |i: usize| (i.min(m - 1)) as isize;
    let mut vitesse = vec![V_MAX; m];
    for i in 0..m {
        let (a, b) = (cap(i.saturating_sub(2)) as usize, cap(i + 2) as usize);
        if b > a + 1 {
            let h1 = (points[i][2] - points[a][2]).atan2(points[i][0] - points[a][0]);
            let h2 = (points[b][2] - points[i][2]).atan2(points[b][0] - points[i][0]);
            let mut dh = h2 - h1;
            while dh > std::f32::consts::PI {
                dh -= 2.0 * std::f32::consts::PI;
            }
            while dh < -std::f32::consts::PI {
                dh += 2.0 * std::f32::consts::PI;
            }
            let kappa = dh.abs() / ((b - a) as f32 * PAS_LIGNE * 0.5).max(PAS_LIGNE);
            if kappa > 1e-4 {
                // virages serrés (rayon < 20 m) : adhérence prudente, la voiture ne tourne pas aussi court à vitesse élevée
                let a_lat = if kappa > 0.05 { A_LATERALE * 0.7 } else { A_LATERALE };
                vitesse[i] = (a_lat / kappa).sqrt().clamp(5.0, V_MAX);
            }
        }
    }
    // lisse le profil (une voiture ne suit pas un pic isolé) puis passe arrière
    for i in (0..m - 1).rev() {
        let v = (vitesse[i + 1] * vitesse[i + 1] + 2.0 * A_FREINAGE * PAS_LIGNE).sqrt();
        vitesse[i] = vitesse[i].min(v);
    }
    Ok(Ligne { points, vitesse, jalons })
}

// ───────────────────────── Conduite ─────────────────────────

pub(crate) fn avant(q: [f32; 4]) -> (f32, f32) {
    // l'avant de la voiture est +z local (vérifié : q = (0,1,0,0) au départ et la voiture roule vers -z)
    let v = tourner([0.0, 0.0, 1.0], [q[0] as f64, q[1] as f64, q[2] as f64, q[3] as f64]);
    (v[0], v[2])
}

pub(crate) fn norme_angle(mut a: f32) -> f32 {
    while a > std::f32::consts::PI {
        a -= 2.0 * std::f32::consts::PI;
    }
    while a < -std::f32::consts::PI {
        a += 2.0 * std::f32::consts::PI;
    }
    a
}

/// Fait un tour de la piste (`code`) avec le moteur d'origine et renvoie les commandes jouées.
pub fn conduire(wasm: &Path, code: &str, duree_max_s: f64) -> Result<ResultatPilote> {
    let ligne = ligne_de_course(code)?;
    let mut banc = Banc::nouveau(wasm, code)?;
    let max_pas = (duree_max_s * 1000.0) as u32;
    // GOOFY_PILOTE_TRACE=1 : une ligne de suivi par seconde sur la sortie d'erreur
    let trace = std::env::var_os("GOOFY_PILOTE_TRACE").is_some();
    let points_total = (ligne.jalons.len() as u16).saturating_sub(1);

    let mut commandes = Vec::new();
    let mut cmd = Commandes::default();
    let mut idx = 0usize;
    let mut acc = 0.0f32; // modulateur sigma-delta du braquage
    let mut cap_prec: Option<f32> = None;
    let mut lent = 0u32; // pas consécutifs presque à l'arrêt
    let mut recul = 0u32; // pas restants de marche arrière
    let mut manoeuvres = 0u32;
    let (mut arrivee_ms, mut points_franchis, mut bloque) = (None, 0u16, false);

    for k in 0..max_pas {
        commandes.push(cmd);
        let e = banc.pas(cmd)?;
        points_franchis = e.next_checkpoint_index.min(points_total);
        if let Some(f) = e.finish_frames {
            arrivee_ms = Some(f);
            break;
        }

        let (px, pz) = (e.position[0], e.position[2]);
        let v = e.speed_kmh / 3.6;
        // progression : le point le plus proche en avant (fenêtre), sur la même couche de hauteur
        let fin_fenetre = (idx + 80).min(ligne.points.len() - 1);
        let mut meilleur = (f32::MAX, idx);
        for i in idx..=fin_fenetre {
            let p = ligne.points[i];
            let d = (p[0] - px).powi(2) + (p[2] - pz).powi(2) + 4.0 * (p[1] - e.position[1]).abs().powi(2);
            if d < meilleur.0 {
                meilleur = (d, i);
            }
        }
        idx = meilleur.1;

        // direction de la voiture et vitesse de lacet
        let (fx, fz) = avant(e.quaternion);
        let cap = fx.atan2(fz); // angle de l'avant, dans le plan (x, z)
        let lacet = cap_prec.map_or(0.0, |c| norme_angle(cap - c)) * 1000.0; // rad/s
        cap_prec = Some(cap);

        // cible : point de la ligne à une distance qui croît avec la vitesse
        let dist = 4.0 + 0.28 * v.abs();
        let mut j = idx;
        while j + 1 < ligne.points.len() && (ligne.points[j][0] - px).hypot(ligne.points[j][2] - pz) < dist {
            j += 1;
        }
        let cible = ligne.points[j];
        let (dx, dz) = (cible[0] - px, cible[2] - pz);
        // angle signé de l'avant vers la cible : > 0 = la cible est à droite
        // (avant (0, -1), cible (1, 0) : c = 0*0 - (-1)*1 = 1 > 0)
        let vers_cible = (fx * dz - fz * dx).atan2(fx * dx + fz * dz);
        let demande = (1.2 * vers_cible - 0.12 * lacet).clamp(-1.0, 1.0);

        // vitesse cible : le point visé et quelques points devant
        let ahead = (idx + (v.abs() * 0.4 / PAS_LIGNE) as usize + 1).min(ligne.points.len() - 1);
        let v_cible = ligne.vitesse[idx..=ahead].iter().copied().fold(f32::MAX, f32::min);

        if trace && k % 1000 == 0 {
            eprintln!("t={:.1}s pos=({:.0},{:.1},{:.0}) v={:.0}km/h v_cible={:.0} idx={}/{} cible=({:.0},{:.0}) braq={:.2}", k as f32 / 1000.0, px, e.position[1], pz, e.speed_kmh, v_cible * 3.6, idx, ligne.points.len(), cible[0], cible[2], e.steering);
        }
        let mut up = false;
        let mut down = false;
        if recul > 0 {
            recul -= 1;
            down = true;
        } else if v < v_cible - 1.0 {
            up = true;
        } else if v > v_cible + 2.0 {
            down = true;
        }

        // blocage : à l'arrêt alors que la course est lancée
        if v.abs() < 1.0 && k > 3000 && recul == 0 {
            lent += 1;
        } else if v.abs() > 3.0 {
            lent = 0;
        }
        if lent > 1500 {
            lent = 0;
            manoeuvres += 1;
            if manoeuvres > 4 {
                bloque = true;
                break;
            }
            recul = 1500;
        }

        acc += if recul > 0 { -demande } else { demande };
        let (mut right, mut left) = (false, false);
        if acc > 0.5 {
            right = true;
            acc -= 1.0;
        } else if acc < -0.5 {
            left = true;
            acc += 1.0;
        }
        acc = acc.clamp(-2.0, 2.0);
        cmd = Commandes { up: up && !down, right, down, left, reset: false };
    }
    Ok(ResultatPilote { commandes, arrivee_ms, points_franchis, points_total, bloque })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pistes;

    #[test]
    fn angle_normalise() {
        assert!((norme_angle(3.0 * std::f32::consts::PI) - std::f32::consts::PI).abs() < 1e-5);
        assert!((norme_angle(-0.5) + 0.5).abs() < 1e-6);
    }

    #[test]
    fn avant_au_depart_de_la_piste_plate() {
        // q = (0, 1, 0, 0) : l'avant pointe vers -z
        let (x, z) = avant([0.0, 1.0, 0.0, 0.0]);
        assert!(x.abs() < 1e-6 && (z + 1.0).abs() < 1e-6);
    }

    #[test]
    fn ligne_de_la_piste_plate() {
        let p = pistes::plate(15).unwrap();
        let l = ligne_de_course(&p.code).unwrap();
        assert!(l.points.len() > 5);
        assert_eq!(l.points.len(), l.vitesse.len());
        assert!(l.vitesse.iter().all(|v| *v > 0.0));
    }
}
