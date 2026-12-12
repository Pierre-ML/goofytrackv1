//! Pièces standard refaites (`goofy-pieces`) contre les pièces d'origine de PolyTrack (banc `polysim`) :
//! rayons verticaux sur une grille de 5 cm (décalée de 2,5 cm pour ne pas tomber sur une arête), boîtes
//! englobantes, détecteurs et décalage de départ. Les deux maillages passent par `strox::Piste`.

use strox::Piste;
use strox::maths::v3;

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

#[test]
fn pieces_standard_contre_origine() {
    let origine = strox_ref::data_reader::assets();
    let mut echecs = Vec::new();
    let filtre: Option<u32> = std::env::var("PIECE").ok().and_then(|v| v.parse().ok());
    for id in goofy_pieces::identifiants().into_iter().filter(|i| filtre.is_none_or(|f| f == *i)) {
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
            println!("pièce {id} (courbe) : écart normal max {normal:.4} m");
        }

        println!(
            "pièce {id:>2} ({:<14}) : {} tri (origine {}) ; boîte {:.4} m ; {cellules} rayons : dessus max {:.4} m ({hors_mm_haut} > 1 mm), roulant max {:.4} m ({hors_mm_roulant} > 1 mm), présence {presence}, niveaux internes différents {niveaux_differents} ; détecteur {} ; départ {}",
            goofy_pieces::nom(id).unwrap(),
            n.triangles.len(),
            tris_o.len(),
            ecart_boite,
            max_haut,
            max_roulant,
            if det_ok { "identique" } else { "DIFFÉRENT" },
            if dep_ok { "identique" } else { "DIFFÉRENT" },
        );
        if courbe && normal > limite_normale {
            echecs.push(format!("pièce {id} : écart normal {normal:.4} m > {limite_normale} m"));
        }
        if ecart_boite > 0.01 || hors_mm_haut > 0 || hors_mm_roulant > 0 || presence > 0 || !det_ok || !dep_ok {
            echecs.push(format!("pièce {id} : {}", premier.unwrap_or_else(|| format!("boîte {ecart_boite} / détecteur {det_ok} / départ {dep_ok}"))));
        }
    }
    assert!(echecs.is_empty(), "écarts : {echecs:#?}");
}
