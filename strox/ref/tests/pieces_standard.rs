//! Pièces standard refaites (`goofy-pieces`) contre les pièces d'origine de PolyTrack (banc `polysim`) :
//! rayons verticaux sur une grille de 5 cm (décalée de 2,5 cm pour ne pas tomber sur une arête), boîtes
//! englobantes, détecteurs et décalage de départ, puis rayons horizontaux (murs, bouts, triangles dressés sur la
//! route, voir [`horizontal`]). Les deux maillages passent par `strox::Piste`. Une pièce par fil ; `PIECE=<id>`
//! n'en contrôle qu'une.

use strox::Piste;
use strox::maths::{V3 as M3, v3};

type Tri = [[f32; 3]; 3];

/// Pièces courbes (balayages tordus sur une courbe) : leur surface est jugée par la distance perpendiculaire
/// entre les deux maillages (au plus 1,5 mm dans les deux sens) et non par la hauteur verticale ; les
/// cellules de silhouette à moins de 2 mm du bord ne comptent pas comme absence.
const PIECES_COURBES: &[u32] = &[166, 167, 163, 36, 37, 83, 30, 32, 51, 98, 41, 42, 164, 165, 142, 143, 144, 156];

/// Virages à dalles (94, 96, 97) : leur dalle est plate à 0,21 m et refaite au millimètre, mais dans l'origine
/// chaque anneau du bord est décalé horizontalement vers le centre du virage de 0 à 26 mm (94) ou 39 mm (96, 97),
/// d'un anneau à l'autre et sans loi retrouvée (mêmes décalages pour 96, R 70, et 97, R 50 : ils ne viennent pas
/// de la courbe ; les reproduire demanderait une table par anneau, refusée). Le bord refait est posé sur le cercle
/// exact, rentré d'un décalage constant (la meilleure loi simple). Tolérance dédiée : dessus et niveau roulant au
/// plus 1 mm là où les deux maillages sont sur la dalle ; distance normale au plus 4 cm (le bord) ; silhouette et
/// passage dalle / bord tolérés à 4 cm.
const PIECES_BORD_APPROCHE: &[u32] = &[94, 96, 97];
/// Hauteur du dessus des dalles.
const DALLE: f32 = 0.21;

type V3 = [f64; 3];

fn vsub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn vdot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Distance d'un point à un triangle (point le plus proche, méthode des régions de Voronoï).
fn distance_point_triangle(p: V3, t: &[V3; 3]) -> f64 {
    let (a, b, c) = (t[0], t[1], t[2]);
    let (ab, ac, ap) = (vsub(b, a), vsub(c, a), vsub(p, a));
    let (d1, d2) = (vdot(ab, ap), vdot(ac, ap));
    let q = 'q: {
        if d1 <= 0.0 && d2 <= 0.0 {
            break 'q a;
        }
        let bp = vsub(p, b);
        let (d3, d4) = (vdot(ab, bp), vdot(ac, bp));
        if d3 >= 0.0 && d4 <= d3 {
            break 'q b;
        }
        let vc = d1 * d4 - d3 * d2;
        if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
            let v = d1 / (d1 - d3);
            break 'q [a[0] + v * ab[0], a[1] + v * ab[1], a[2] + v * ab[2]];
        }
        let cp = vsub(p, c);
        let (d5, d6) = (vdot(ab, cp), vdot(ac, cp));
        if d6 >= 0.0 && d5 <= d6 {
            break 'q c;
        }
        let vb = d5 * d2 - d1 * d6;
        if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
            let w = d2 / (d2 - d6);
            break 'q [a[0] + w * ac[0], a[1] + w * ac[1], a[2] + w * ac[2]];
        }
        let va = d3 * d6 - d5 * d4;
        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
            let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
            break 'q [b[0] + w * (c[0] - b[0]), b[1] + w * (c[1] - b[1]), b[2] + w * (c[2] - b[2])];
        }
        let (v, w) = (vb / (va + vb + vc), vc / (va + vb + vc));
        [a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w]
    };
    let d = vsub(p, q);
    vdot(d, d).sqrt()
}

/// Plus grande distance, mesurée perpendiculairement à la surface, d'un point de `a` (sommets, arêtes et
/// intérieur échantillonnés tous les 5 cm) à la surface `b`.
fn distance_a_surface(a: &[Tri], b: &[Tri]) -> f64 {
    use std::collections::HashMap;
    const CASE: f64 = 0.5;
    let conv = |t: &Tri| -> [V3; 3] { [0, 1, 2].map(|i| [t[i][0] as f64, t[i][1] as f64, t[i][2] as f64]) };
    let cle = |p: V3| [(p[0] / CASE).floor() as i32, (p[1] / CASE).floor() as i32, (p[2] / CASE).floor() as i32];
    let tb: Vec<[V3; 3]> = b.iter().map(conv).collect();
    let mut grille: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
    let (mut lo, mut hi) = ([i32::MAX; 3], [i32::MIN; 3]);
    let mut boites: Vec<(V3, V3)> = Vec::new();
    for (n, t) in tb.iter().enumerate() {
        let (mut mn, mut mx) = ([f64::MAX; 3], [f64::MIN; 3]);
        for v in t {
            for k in 0..3 {
                mn[k] = mn[k].min(v[k]);
                mx[k] = mx[k].max(v[k]);
            }
        }
        boites.push((mn, mx));
        let (c0, c1) = (cle(mn), cle(mx));
        for k in 0..3 {
            lo[k] = lo[k].min(c0[k]);
            hi[k] = hi[k].max(c1[k]);
        }
        for i in c0[0]..=c1[0] {
            for j in c0[1]..=c1[1] {
                for k in c0[2]..=c1[2] {
                    grille.entry([i, j, k]).or_default().push(n as u32);
                }
            }
        }
    }
    let rmax = (0..3).map(|k| hi[k] - lo[k]).max().unwrap_or(0) + 2;
    let dernier = std::cell::Cell::new(0usize);
    let distance = |p: V3| -> f64 {
        let c = cle(p);
        // point de départ : le triangle le plus proche du point précédent (échantillons voisins)
        let mut meilleur = distance_point_triangle(p, &tb[dernier.get()]);
        for r in 0..=rmax {
            if meilleur <= (r as f64 - 1.0) * CASE {
                break;
            }
            for i in c[0] - r..=c[0] + r {
                for j in c[1] - r..=c[1] + r {
                    for k in c[2] - r..=c[2] + r {
                        if (i - c[0]).abs().max((j - c[1]).abs()).max((k - c[2]).abs()) != r {
                            continue;
                        }
                        let Some(l) = grille.get(&[i, j, k]) else { continue };
                        // la case entière est plus loin que le meilleur : inutile de la parcourir
                        let cases = [i, j, k];
                        let hors: f64 = (0..3)
                            .map(|a| {
                                let (m, x) = (cases[a] as f64 * CASE, (cases[a] + 1) as f64 * CASE);
                                let d = (m - p[a]).max(p[a] - x).max(0.0);
                                d * d
                            })
                            .sum();
                        if hors >= meilleur * meilleur {
                            continue;
                        }
                        for &n in l {
                            let (mn, mx) = &boites[n as usize];
                            let h: f64 = (0..3)
                                .map(|a| {
                                    let d = (mn[a] - p[a]).max(p[a] - mx[a]).max(0.0);
                                    d * d
                                })
                                .sum();
                            if h >= meilleur * meilleur {
                                continue;
                            }
                            let d = distance_point_triangle(p, &tb[n as usize]);
                            if d < meilleur {
                                meilleur = d;
                                dernier.set(n as usize);
                            }
                        }
                    }
                }
            }
        }
        meilleur
    };
    let mut max = 0.0f64;
    for t in a {
        let [p, q, r] = conv(t);
        let long = [vsub(q, p), vsub(r, p), vsub(r, q)].iter().map(|e| vdot(*e, *e).sqrt()).fold(0.0f64, f64::max);
        let n = ((long / 0.05).ceil() as usize).max(1);
        for i in 0..=n {
            for j in 0..=(n - i) {
                let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
                let w = 1.0 - u - v;
                let pt = [p[0] * w + q[0] * u + r[0] * v, p[1] * w + q[1] * u + r[1] * v, p[2] * w + q[2] * u + r[2] * v];
                let d = distance(pt);
                if d > max {
                    max = d;
                    if d > 0.0015 {
                        println!("  point {pt:.3?} à {d:.4} m de l autre surface");
                    }
                }
            }
        }
    }
    max
}

/// Écart normal maximal entre deux surfaces : le pire des deux sens (origine vers nôtre, nôtre vers origine).
fn distance_normale_max(a: &[Tri], b: &[Tri]) -> f64 {
    distance_a_surface(a, b).max(distance_a_surface(b, a))
}

/// Tous les niveaux touchés par un rayon vertical, du haut vers le bas.
fn niveaux(p: &Piste, x: f32, z: f32) -> Vec<f32> {
    let mut v = Vec::new();
    let mut y = 50.0f32;
    for _ in 0..12 {
        match p.lancer_rayon(v3(x, y, z), v3(x, -5.0, z)) {
            Some(i) => {
                v.push(i.point.y);
                y = i.point.y - 0.0005;
            }
            None => break,
        }
    }
    v
}

fn piste(tris: &[Tri]) -> Piste {
    let mut p = Piste::nouvelle();
    p.ajouter_piece(tris, [0.0; 3], [0.0, 0.0, 0.0, 1.0], 1.0);
    p
}

fn boite(tris: &[Tri]) -> ([f32; 3], [f32; 3]) {
    let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]);
    for t in tris {
        for v in t {
            for k in 0..3 {
                a[k] = a[k].min(v[k]);
                b[k] = b[k].max(v[k]);
            }
        }
    }
    (a, b)
}

/// Niveau roulant : le plus haut niveau à 0,95 m ou moins (dessus de dalle ou de bord, pas le portique).
fn roulant(n: &[f32]) -> Option<f32> {
    n.iter().copied().find(|&h| h <= 0.95)
}

/// Résultat des rayons horizontaux d'une pièce.
struct Horizontal {
    rayons: u32,
    defauts: u32,
    premier: Option<String>,
}

/// Premier impact d'un rayon : distance depuis le départ et normale (unitaire).
fn impact(p: &Piste, a: M3, b: M3) -> Option<(f32, M3)> {
    p.lancer_rayon(a, b).map(|i| (i.fraction * (b - a).length(), i.normale))
}

/// Rayons horizontaux (axes ±x, ±z et les quatre diagonales), qui voient les murs, les bouts et les triangles
/// dressés sur la route que les rayons verticaux ne voient pas :
/// - depuis l'extérieur de la boîte : une file tous les 10 cm en travers, hauteurs de 0,05 m au haut de la boîte
///   par pas de 10 cm, plus 0,25 / 0,35 / 0,5 m (hauteurs d'une voiture sur la route) ;
/// - depuis l'intérieur : départs tous les 50 cm en plan, 0,3 m au-dessus de chaque dessus dégagé de l'origine.
///
/// Le premier impact doit être présent dans les deux maillages ou dans aucun, et à moins de 1,5 mm (4 cm pour les
/// virages à dalles) mesurés selon la normale de la surface touchée (sur une pente douce, un écart de hauteur
/// d'un millimètre déplace l'impact de plusieurs millimètres le long du rayon). Silhouette : un rayon en défaut
/// est accepté si un rayon voisin (à 1 ou 2 mm, 2 ou 4 cm pour les virages à dalles, dans le plan perpendiculaire)
/// de l'un des maillages retrouve l'impact de l'autre (le moteur élargit chaque triangle de 1e-4 fois sa hauteur :
/// 2 mm pour un triangle de 20 m).
fn horizontal(po: &Piste, pn: &Piste, lo: [f32; 3], hi: [f32; 3], approche: bool) -> Horizontal {
    let (tol, rayon) = if approche { (0.04f32, 0.04f32) } else { (0.0015, 0.002) };
    let r = std::f32::consts::FRAC_1_SQRT_2;
    let dirs = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (r, r), (-r, -r), (r, -r), (-r, r)];
    let accord = |x: Option<(f32, M3)>, y: Option<(f32, M3)>, d: M3| match (x, y) {
        (None, None) => true,
        (Some((ta, na)), Some((tb, nb))) => (ta - tb).abs() * na.dot(d).abs().max(nb.dot(d).abs()) <= tol,
        _ => false,
    };
    let mut res = Horizontal { rayons: 0, defauts: 0, premier: None };
    let mut tester = |a: M3, b: M3, genre: &str| {
        res.rayons += 1;
        let d = (b - a).normalise();
        let (ho, hn) = (impact(po, a, b), impact(pn, a, b));
        if accord(ho, hn, d) {
            return;
        }
        let e = v3(-d.z, 0.0, d.x);
        for f in [0.5, 1.0] {
            for k in 0..8 {
                let t = k as f32 * std::f32::consts::TAU / 8.0;
                let off = e * (rayon * f * t.cos()) + v3(0.0, rayon * f * t.sin(), 0.0);
                if accord(ho, impact(pn, a + off, b + off), d) || accord(impact(po, a + off, b + off), hn, d) {
                    return;
                }
            }
        }
        res.defauts += 1;
        let pt = |h: Option<(f32, M3)>| h.map(|(t, n)| {
            let p = a + d * t;
            format!("({:.4} ; {:.4} ; {:.4}) normale ({:.2} ; {:.2} ; {:.2})", p.x, p.y, p.z, n.x, n.y, n.z)
        });
        res.premier.get_or_insert_with(|| {
            format!("{genre} depuis ({:.3} ; {:.3} ; {:.3}) vers ({:.2} ; {:.2}) : origine {:?}, nôtre {:?}", a.x, a.y, a.z, d.x, d.z, pt(ho), pt(hn))
        });
    };
    let coins = [(lo[0], lo[2]), (hi[0], lo[2]), (hi[0], hi[2]), (lo[0], hi[2])];
    // extérieur
    let mut hauteurs: Vec<f32> = Vec::new();
    let mut y = lo[1] + 0.05;
    while y <= hi[1] {
        hauteurs.push(y);
        y += 0.1;
    }
    hauteurs.extend([0.25f32, 0.35, 0.5].into_iter().filter(|&h| h > lo[1] && h < hi[1]));
    for &(dx, dz) in &dirs {
        let (d, e) = (v3(dx, 0.0, dz), v3(-dz, 0.0, dx));
        let proj = |v: M3| coins.iter().map(|&(x, z)| x * v.x + z * v.z).fold((f32::MAX, f32::MIN), |(a, b), t| (a.min(t), b.max(t)));
        let ((t0, t1), (s0, s1)) = (proj(d), proj(e));
        for k in ((s0 / 0.1).floor() as i32 - 1)..=((s1 / 0.1).ceil() as i32 + 1) {
            let s = (k as f32 + 0.5) * 0.1;
            for &h in &hauteurs {
                let base = e * s + v3(0.0, h, 0.0);
                tester(base + d * (t0 - 0.5), base + d * (t1 + 0.5), "extérieur");
            }
        }
    }
    // intérieur (grille décalée de 23,71 cm en x et 21,29 cm en z pour ne pas partir sur une arête ou une face à
    // 45 degrés) : au-dessus de chaque dessus dégagé (premier niveau, puis tout niveau de rang pair, entrée dans la
    // matière, avec au moins 0,4 m de vide au-dessus)
    let mut x = (lo[0] / 0.5).floor() * 0.5 + 0.2371;
    while x < hi[0] {
        let mut z = (lo[2] / 0.5).floor() * 0.5 + 0.2129;
        while z < hi[2] {
            let n = niveaux(po, x, z);
            for j in (0..n.len()).step_by(2) {
                if j > 0 && n[j - 1] - n[j] < 0.4 {
                    continue;
                }
                let a = v3(x, n[j] + 0.3, z);
                for &(dx, dz) in &dirs {
                    let d = v3(dx, 0.0, dz);
                    let t1 = coins.iter().map(|&(cx, cz)| (cx - x) * dx + (cz - z) * dz).fold(f32::MIN, f32::max);
                    tester(a, a + d * (t1 + 0.5), "intérieur");
                }
            }
            z += 0.5;
        }
        x += 0.5;
    }
    res
}

/// Contrôle d'une pièce : lignes du compte rendu et écarts.
fn controler(id: u32) -> (Vec<String>, Vec<String>) {
    let origine = strox_ref::data_reader::assets();
    let mut lignes = Vec::new();
    let mut echecs = Vec::new();
    {
        let o = origine.track_parts.iter().find(|t| t.id == id).expect("pièce d'origine");
        let tris_o: Vec<Tri> = o.vertices.chunks_exact(9).map(|t| [[t[0], t[1], t[2]], [t[3], t[4], t[5]], [t[6], t[7], t[8]]]).collect();
        let n = goofy_pieces::piece(id).expect("pièce refaite");
        let (po, pn) = (piste(&tris_o), piste(&n.triangles));
        let approche = PIECES_BORD_APPROCHE.contains(&id);
        let courbe = PIECES_COURBES.contains(&id) || approche;
        let (limite_normale, rayon_silhouette) = if approche { (0.04, 0.04f32) } else { (0.0015, 0.002f32) };
        let normal = if courbe { distance_normale_max(&tris_o, &n.triangles) } else { 0.0 };
        // un rayon à moins de `rayon_silhouette` de (x ; z) vérifie `test` sur ses niveaux
        let autour = |p: &Piste, x: f32, z: f32, test: &dyn Fn(&[f32]) -> bool| {
            (0..16).any(|k| {
                let a = k as f32 * std::f32::consts::TAU / 16.0;
                test(&niveaux(p, x + rayon_silhouette * a.cos(), z + rayon_silhouette * a.sin()))
            })
        };

        // boîtes
        let (ao, bo) = boite(&tris_o);
        let (an, bn) = boite(&n.triangles);
        let ecart_boite = (0..3).map(|k| (ao[k] - an[k]).abs().max((bo[k] - bn[k]).abs())).fold(0.0f32, f32::max);

        // grille de rayons
        let (mut cellules, mut presence, mut hors_mm_haut, mut hors_mm_roulant, mut niveaux_differents) = (0u32, 0u32, 0u32, 0u32, 0u32);
        let (mut max_haut, mut max_roulant) = (0.0f32, 0.0f32);
        let mut premier: Option<String> = None;
        let nx0 = ((ao[0].min(an[0]) - 0.3) / 0.05).floor() as i32;
        let nx1 = ((bo[0].max(bn[0]) + 0.3) / 0.05).ceil() as i32;
        let nz0 = ((ao[2].min(an[2]) - 0.3) / 0.05).floor() as i32;
        let nz1 = ((bo[2].max(bn[2]) + 0.3) / 0.05).ceil() as i32;
        for i in nx0..nx1 {
            for j in nz0..nz1 {
                let (x, z) = ((i as f32 + 0.5) * 0.05, (j as f32 + 0.5) * 0.05);
                let (lo, ln) = (niveaux(&po, x, z), niveaux(&pn, x, z));
                if lo.is_empty() != ln.is_empty() {
                    if courbe {
                        // silhouette : tolérée si le maillage « vide » est touché par un rayon à moins de 2 mm (4 cm pour
                        // les virages à dalles)
                        let vide = if lo.is_empty() { &po } else { &pn };
                        if autour(vide, x, z, &|n| !n.is_empty()) {
                            continue;
                        }
                    }
                    presence += 1;
                    premier.get_or_insert_with(|| format!("présence en ({x:.3} ; {z:.3}) : origine {lo:?}, nôtre {ln:?}"));
                    continue;
                }
                if lo.is_empty() {
                    continue;
                }
                cellules += 1;
                if approche {
                    // dessus et niveau roulant : au millimètre sur la dalle ; passage dalle / bord toléré à 4 cm ; bord
                    // jugé par la distance normale
                    // « sur la dalle » : à la hauteur de la dalle ici et à 4 cm autour (ou hors de la pièce), ce qui
                    // écarte la lèvre du bord, elle aussi à 0,21 m
                    let dalle = |h: f32| (h - DALLE).abs() < 0.0005;
                    let sur_dalle = |p: &Piste, n: &[f32]| {
                        n.first().is_some_and(|&h| dalle(h)) && !autour(p, x, z, &|m| m.first().is_some_and(|&h| !dalle(h)))
                    };
                    let (so, sn) = (sur_dalle(&po, &lo), sur_dalle(&pn, &ln));
                    for (a, b, roul) in [(Some(lo[0]), Some(ln[0]), false), (roulant(&lo), roulant(&ln), true)] {
                        let (Some(a), Some(b)) = (a, b) else { continue };
                        let ecart = if so || sn {
                            let d = (a - b).abs();
                            if roul { max_roulant = max_roulant.max(d) } else { max_haut = max_haut.max(d) }
                            d > 0.001
                        } else {
                            false
                        };
                        if ecart {
                            if roul { hors_mm_roulant += 1 } else { hors_mm_haut += 1 }
                            premier.get_or_insert_with(|| format!("dalle en ({x:.3} ; {z:.3}) : origine {lo:?}, nôtre {ln:?}"));
                        }
                    }
                    continue;
                }
                if courbe {
                    continue;
                }
                let d = (lo[0] - ln[0]).abs();
                max_haut = max_haut.max(d);
                if d > 0.001 {
                    hors_mm_haut += 1;
                    premier.get_or_insert_with(|| format!("dessus en ({x:.3} ; {z:.3}) : origine {lo:?}, nôtre {ln:?}"));
                }
                match (roulant(&lo), roulant(&ln)) {
                    (Some(a), Some(b)) => {
                        let d = (a - b).abs();
                        max_roulant = max_roulant.max(d);
                        if d > 0.001 {
                            hors_mm_roulant += 1;
                            premier.get_or_insert_with(|| format!("roulant en ({x:.3} ; {z:.3}) : origine {lo:?}, nôtre {ln:?}"));
                        }
                    }
                    (None, None) => {}
                    _ => hors_mm_roulant += 1,
                }
                if lo.len() != ln.len() || lo.iter().zip(&ln).any(|(a, b)| (a - b).abs() > 0.001) {
                    niveaux_differents += 1;
                }
            }
        }

        // détecteur et décalage de départ
        let det_o = o.detector.as_ref().map(|d| (d.detector_type, d.center, d.size));
        let det_ok = det_o == n.detecteur;
        let dep_ok = o.start_offset == n.depart;
        if courbe {
            lignes.push(format!("pièce {id} (courbe) : écart normal max {normal:.4} m"));
        }

        lignes.push(format!(
            "pièce {id:>2} ({:<14}) : {} tri (origine {}) ; boîte {:.4} m ; {cellules} rayons : dessus max {:.4} m ({hors_mm_haut} > 1 mm), roulant max {:.4} m ({hors_mm_roulant} > 1 mm), présence {presence}, niveaux internes différents {niveaux_differents} ; détecteur {} ; départ {}",
            goofy_pieces::nom(id).unwrap(),
            n.triangles.len(),
            tris_o.len(),
            ecart_boite,
            max_haut,
            max_roulant,
            if det_ok { "identique" } else { "DIFFÉRENT" },
            if dep_ok { "identique" } else { "DIFFÉRENT" },
        ));
        if courbe && normal > limite_normale {
            echecs.push(format!("pièce {id} : écart normal {normal:.4} m > {limite_normale} m"));
        }
        if ecart_boite > 0.01 || hors_mm_haut > 0 || hors_mm_roulant > 0 || presence > 0 || !det_ok || !dep_ok {
            echecs.push(format!("pièce {id} : {}", premier.unwrap_or_else(|| format!("boîte {ecart_boite} / détecteur {det_ok} / départ {dep_ok}"))));
        }

        // rayons horizontaux : murs, bouts et faces que les rayons verticaux ne voient pas
        let (lo, hi) = ([0, 1, 2].map(|k| ao[k].min(an[k])), [0, 1, 2].map(|k| bo[k].max(bn[k])));
        let h = horizontal(&po, &pn, lo, hi, approche);
        lignes.push(format!(
            "pièce {id:>3} horizontal : {} rayons, {} en défaut{}",
            h.rayons,
            h.defauts,
            h.premier.as_ref().map(|p| format!(" ; premier : {p}")).unwrap_or_default()
        ));
        if h.defauts > 0 {
            echecs.push(format!("pièce {id} : {} rayons horizontaux en défaut, premier : {}", h.defauts, h.premier.unwrap()));
        }
    }
    (lignes, echecs)
}

#[test]
fn pieces_standard_contre_origine() {
    let filtre: Option<u32> = std::env::var("PIECE").ok().and_then(|v| v.parse().ok());
    let ids: Vec<u32> = goofy_pieces::identifiants().into_iter().filter(|i| filtre.is_none_or(|f| f == *i)).collect();
    // une pièce par fil
    let fils = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let suivant = std::sync::atomic::AtomicUsize::new(0);
    let resultats = std::sync::Mutex::new(Vec::new());
    let debut = std::time::Instant::now();
    std::thread::scope(|s| {
        for _ in 0..fils {
            s.spawn(|| {
                loop {
                    let k = suivant.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&id) = ids.get(k) else { break };
                    let t = std::time::Instant::now();
                    let (l, e) = controler(id);
                    eprintln!("pièce {id} contrôlée en {:.1} s{}", t.elapsed().as_secs_f32(), if e.is_empty() { "" } else { " (ÉCARTS)" });
                    resultats.lock().unwrap().push((k, l, e));
                }
            });
        }
    });
    let mut resultats = resultats.into_inner().unwrap();
    resultats.sort_by_key(|r| r.0);
    let mut echecs = Vec::new();
    for (_, l, e) in resultats {
        for x in l {
            println!("{x}");
        }
        echecs.extend(e);
    }
    println!("{} pièces en {:.0} s", ids.len(), debut.elapsed().as_secs_f32());
    assert!(echecs.is_empty(), "écarts : {echecs:#?}");
}
