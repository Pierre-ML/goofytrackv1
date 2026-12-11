//! Pièces standard refaites (`goofy-pieces`) contre les pièces d'origine de PolyTrack (banc `polysim`) :
//! rayons verticaux sur une grille de 5 cm (décalée de 2,5 cm pour ne pas tomber sur une arête), boîtes
//! englobantes, détecteurs et décalage de départ. Les deux maillages passent par `strox::Piste`.

use strox::Piste;
use strox::maths::v3;

type Tri = [[f32; 3]; 3];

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
    for id in goofy_pieces::identifiants() {
        let o = origine.track_parts.iter().find(|t| t.id == id).expect("pièce d'origine");
        let tris_o: Vec<Tri> = o.vertices.chunks_exact(9).map(|t| [[t[0], t[1], t[2]], [t[3], t[4], t[5]], [t[6], t[7], t[8]]]).collect();
        let n = goofy_pieces::piece(id).expect("pièce refaite");
        let (po, pn) = (piste(&tris_o), piste(&n.triangles));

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
                    presence += 1;
                    premier.get_or_insert_with(|| format!("présence en ({x:.3} ; {z:.3}) : origine {lo:?}, nôtre {ln:?}"));
                    continue;
                }
                if lo.is_empty() {
                    continue;
                }
                cellules += 1;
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
        if ecart_boite > 0.01 || hors_mm_haut > 0 || hors_mm_roulant > 0 || presence > 0 || !det_ok || !dep_ok {
            echecs.push(format!("pièce {id} : {}", premier.unwrap_or_else(|| format!("boîte {ecart_boite} / détecteur {det_ok} / départ {dep_ok}"))));
        }
    }
    assert!(echecs.is_empty(), "écarts : {echecs:#?}");
}
