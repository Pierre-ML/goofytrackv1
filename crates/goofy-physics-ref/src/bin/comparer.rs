//! Rejoue les scénarios dans le moteur d'origine (wasm) ET dans `goofy-physics`, et compare.
//! Voir le README du crate.

use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result, bail};
use goofy_physics::{Commandes, ConditionAide, Piste, Reglages, Simulation};
use goofy_physics_ref::{
    Banc, DT,
    comparaison::{Echantillon, Ecarts, TOLERANCE_DEFAUT, metriques, ecarts},
    geometrie::{GeometriePiste, geometrie},
    pistes,
    scenarios::{self, Scenario},
};

const AIDE: &str = "Usage : comparer [--piste <plate|nom|fichier.track>] [--scenario <nom|tous>] [--tolerance <m>]
                [--aide <roue0|avant|trois>] [--wasm <chemin>] [--sortie <dossier>] [--taille <dalles>]
                [--regenerer-pilote] [--duree-pilote <s>]
  --piste      « plate » (défaut), un nom de assets/tracks ou game/base/tracks/official, ou un .track
  --scenario   un scénario, « pilote » (tour conduit par le pilote automatique, rejoué en boucle ouverte) ou « tous »
  --regenerer-pilote  refait courses/<piste>/pilote.cmd même s'il existe ; --duree-pilote : durée max du tour (défaut 400 s)
  --tolerance  écart de position (m) au-delà duquel la course « diverge » (défaut 0.05)
  --aide       condition d'aide du moteur Rust : roue0, avant (défaut, règle mesurée), trois
  --taille     côté de la piste plate en dalles de 20 m (défaut 100, comme les courses de référence)
Écrit <sortie>/<piste>/comparaison/<scénario>.csv et resume.txt (sortie : crates/goofy-physics-ref/courses).";

fn main() -> ExitCode {
    match executer() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erreur : {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn aide_depuis(nom: &str) -> Result<ConditionAide> {
    Ok(match nom {
        "roue0" => ConditionAide::Roue0,
        "avant" => ConditionAide::UneRoueAvant,
        "trois" => ConditionAide::TroisRoues,
        _ => bail!("--aide : roue0, avant ou trois (reçu {nom})"),
    })
}

fn executer() -> Result<()> {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut scenario, mut piste, mut taille, mut tolerance) = ("tous".to_string(), "plate".to_string(), 100u32, TOLERANCE_DEFAUT);
    let mut aide = "avant".to_string();
    let (mut regenerer, mut duree_pilote) = (false, scenarios::DUREE_PILOTE_DEFAUT);
    let mut wasm = racine.join("game/base/goofytrack_physics.wasm");
    let mut sortie = Path::new(env!("CARGO_MANIFEST_DIR")).join("courses");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valeur = || args.next().with_context(|| format!("{a} attend une valeur"));
        match a.as_str() {
            "--scenario" => scenario = valeur()?,
            "--piste" => piste = valeur()?,
            "--tolerance" => tolerance = valeur()?.parse().context("--tolerance : nombre attendu")?,
            "--aide" => aide = valeur()?,
            "--regenerer-pilote" => regenerer = true,
            "--duree-pilote" => duree_pilote = valeur()?.parse().context("--duree-pilote : nombre attendu")?,
            "--wasm" => wasm = PathBuf::from(valeur()?),
            "--sortie" => sortie = PathBuf::from(valeur()?),
            "--taille" => taille = valeur()?.parse().context("--taille : entier attendu")?,
            "-h" | "--help" => {
                println!("{AIDE}");
                return Ok(());
            }
            _ => bail!("option inconnue : {a}\n{AIDE}"),
        }
    }
    aide_depuis(&aide)?; // valide l'option avant de travailler

    let piste = if piste == "plate" { pistes::plate(taille)? } else { pistes::depuis_fichier(&racine, &piste)? };
    let choisis = scenarios::selection(&scenario, &piste, &wasm, &sortie, regenerer, duree_pilote)?;

    println!("Piste {} : calcul de la géométrie de collision…", piste.nom);
    let geo = geometrie(&piste.code)?;
    println!(
        "  {} pièces ({} triangles), {} triangles de montagne, sol {:?}, départ {:?}",
        geo.pieces.len(),
        geo.triangles.len(),
        geo.montagne.len(),
        geo.sol_y,
        geo.depart_position
    );

    let dossier = sortie.join(&piste.nom).join("comparaison");
    fs::create_dir_all(&dossier)?;
    let mut tableau = String::new();
    writeln!(
        tableau,
        "{:<20} {:>8} {:>8} {:>8} | {:>8} {:>7} {:>7} | {:>9} | {:>15} | {:>13} | {:>15}",
        "scénario", "pos 1s", "pos 5s", "pos fin", "vit max", "ori max", "brq max", "diverge", "vmax orig/rust", "0-100 o/r (s)", "rayon o/r (m)"
    )?;
    writeln!(tableau, "{:<20} {:>8} {:>8} {:>8} | {:>8} {:>7} {:>7} |", "", "(m)", "(m)", "(m)", "(km/h)", "(deg)", "(rad)")?;
    let mut details = String::new();
    let mut tableau_tour = String::new();
    for sc in &choisis {
        let (orig, tour) = rejouer_original(&wasm, &piste.code, sc)?;
        let rust = rejouer_rust(&geo, aide_depuis(&aide)?, sc);
        let d = ecarts(&orig, &rust);
        fs::write(dossier.join(format!("{}.csv", sc.nom)), csv(sc, &orig, &rust, &d))?;

        let debut_up = (0..sc.duree).find(|&k| sc.commandes_au_pas(k).up).map(|k| k as usize);
        let virage = sc.nom.starts_with("virage_");
        let (mo, mr) = (metriques(&orig, debut_up, virage), metriques(&rust, debut_up, virage));
        let (m1, m5, mf) = (d.max_a(1.0), d.max_a(5.0), d.max_fin());
        let diverge = d.premiere_divergence(tolerance).map_or("-".to_string(), |k| format!("{k}"));
        let opt = |v: Option<f64>, p: usize| v.map_or("-".to_string(), |x| format!("{x:.p$}"));
        writeln!(
            tableau,
            "{:<20} {:>8.4} {:>8.4} {:>8.4} | {:>8.3} {:>7.3} {:>7.4} | {:>9} | {:>7.1}/{:<7.1} | {:>6}/{:<6} | {:>7}/{:<7}",
            sc.nom, m1.position, m5.position, mf.position, mf.vitesse, mf.orientation, mf.braquage, diverge,
            mo.vitesse_max, mr.vitesse_max,
            opt(mo.zero_a_cent, 3), opt(mr.zero_a_cent, 3),
            opt(mo.rayon_virage, 1), opt(mr.rayon_virage, 1),
        )?;
        writeln!(
            details,
            "== {} ({} pas)\n  position : max {:.5} m à 1 s, {:.5} m à 5 s, {:.5} m au total ; divergence (> {tolerance} m) : {}\n  \
             vitesse : max {:.4} km/h à 1 s, {:.4} à 5 s, {:.4} au total ; orientation : {:.4}/{:.4}/{:.4} deg ; braquage : {:.5}/{:.5}/{:.5} rad\n  \
             vitesse max orig/rust : {:.2}/{:.2} km/h ; 0 à 100 orig/rust : {}/{} s ; rayon de virage orig/rust : {}/{} m",
            sc.nom, d.len(), m1.position, m5.position, mf.position,
            d.premiere_divergence(tolerance).map_or("aucune".to_string(), |k| format!("au pas {k}")),
            m1.vitesse, m5.vitesse, mf.vitesse, m1.orientation, m5.orientation, mf.orientation, m1.braquage, m5.braquage, mf.braquage,
            mo.vitesse_max, mr.vitesse_max, opt(mo.zero_a_cent, 3), opt(mr.zero_a_cent, 3), opt(mo.rayon_virage, 1), opt(mr.rayon_virage, 1),
        )?;

        if sc.nom == "pilote" {
            // Le moteur Rust ne gère ni points de passage ni arrivée : seul l'original les donne ; on mesure
            // l'écart de position entre les deux moteurs aux instants où l'original franchit un point.
            let temps = tour.arrivee_ms.map_or("pas d'arrivée".to_string(), |ms| format!("{:.3} s", ms as f64 / 1000.0));
            let aux_points: Vec<(usize, u16, f64)> = tour.passages.iter().map(|&(k, n)| (k, n, d.position[k])).collect();
            let max_pt = aux_points.iter().map(|p| p.2).fold(0.0f64, f64::max);
            let dernier = aux_points.last().map_or("-".to_string(), |p| format!("{:.3}", p.2));
            writeln!(
                tableau_tour,
                "{:<10} {:>16} {:>15} {:>10} | {:>13} {:>13} | {:>12} {:>15}",
                sc.nom, temps, "n/a (pas géré)", "", tour.franchis, "n/a", format!("{max_pt:.3}"), dernier
            )?;
            let liste: Vec<String> = aux_points.iter().map(|(k, n, e)| format!("point {n} à {:.2} s : {e:.3} m", (*k as f64 + 1.0) * DT)).collect();
            writeln!(
                details,
                "  tour (pilote) : temps orig {temps}, rust n/a ; points franchis orig {} (rust : non géré) ; écart de position aux points franchis par l'original : {}",
                tour.franchis,
                if liste.is_empty() { "aucun point franchi".to_string() } else { liste.join(" ; ") }
            )?;
        }
    }
    if !tableau_tour.is_empty() {
        let entete_tour = format!(
            "{:<10} {:>16} {:>15} {:>10} | {:>13} {:>13} | {:>12} {:>15}\n",
            "tour", "temps orig", "temps rust", "", "points orig", "points rust", "écart max (m)", "écart dernier (m)"
        );
        let bloc = format!("\nTour du pilote (écart de position aux instants où l'original franchit un point de passage)\n{entete_tour}{tableau_tour}");
        tableau.push_str(&bloc);
    }
    print!("\n{tableau}");
    let entete = format!(
        "Piste : {} ; aide : {aide} ; tolérance de position : {tolerance} m ; wasm : {}\n\n",
        piste.nom,
        wasm.display()
    );
    fs::write(dossier.join("resume.txt"), format!("{entete}{tableau}\n{details}"))?;
    println!("\nComparaisons écrites dans {}", dossier.display());
    Ok(())
}

/// Ce que l'état officiel de l'original dit du tour : arrivée et points de passage franchis.
#[derive(Default)]
struct Tour {
    /// Temps du tour (ms) si l'arrivée est franchie.
    arrivee_ms: Option<u32>,
    /// (pas, numéro du point franchi) à chaque changement du prochain point de passage.
    passages: Vec<(usize, u16)>,
    /// Prochain point de passage à la fin (= nombre de points franchis).
    franchis: u16,
}

/// Une course dans le wasm d'origine, une instance neuve par scénario.
fn rejouer_original(wasm: &Path, code: &str, sc: &Scenario) -> Result<(Vec<Echantillon>, Tour)> {
    let mut banc = Banc::nouveau(wasm, code)?;
    let mut serie = Vec::with_capacity(sc.duree as usize);
    let mut tour = Tour::default();
    for k in 0..sc.duree {
        let e = banc.pas(sc.commandes_au_pas(k))?;
        serie.push(Echantillon { position: e.position, rotation: e.quaternion, vitesse_kmh: e.speed_kmh, braquage: e.steering });
        if e.next_checkpoint_index > tour.franchis {
            tour.franchis = e.next_checkpoint_index;
            tour.passages.push((k as usize, e.next_checkpoint_index));
        }
        if tour.arrivee_ms.is_none() {
            tour.arrivee_ms = e.finish_frames;
        }
    }
    Ok((serie, tour))
}

/// Piste de `goofy-physics` construite comme le monde d'origine : un objet de collision par pièce posée
/// (maillage du type de pièce en repère local + pose de la pièce, marge 0,01), la montagne (repère local,
/// origine `mountainOffset`, marge 0,02), puis le plan `y = 0`. Les calculs de contact et de lancer de
/// rayon se font alors dans les mêmes repères que Bullet, avec les mêmes arrondis.
///
/// Ordre des objets : celui de la piste décodée, puis montagne, puis plan. L'original n'ajoute au monde
/// que les objets proches de la voiture, au fil du tour ; l'ordre ne compte que pour ranger les manifolds
/// créés au même pas (voir le README).
pub fn construire_piste(geo: &GeometriePiste) -> Piste {
    let mut piste = Piste::nouvelle();
    for p in &geo.pieces {
        piste.ajouter_piece(&p.locaux, p.position, p.rotation, 1.0);
    }
    if !geo.montagne_locale.is_empty() {
        piste.ajouter_piece_avec_marge(&geo.montagne_locale, geo.montagne_decalage, [0.0, 0.0, 0.0, 1.0], 1.0, goofy_physics::piste::MARGE_MONTAGNE);
    }
    if let Some(y) = geo.sol_y {
        piste.ajouter_sol(y, 1.0);
    }
    piste
}

/// La même course dans `goofy-physics` : piste construite depuis la géométrie de collision d'origine.
fn rejouer_rust(geo: &GeometriePiste, condition: ConditionAide, sc: &Scenario) -> Vec<Echantillon> {
    let piste = construire_piste(geo);
    let reglages = Reglages { condition_aide: condition, ..Default::default() };
    let mut sim = Simulation::avec_reglages(piste, geo.depart_position, geo.depart_rotation, reglages);
    (0..sc.duree)
        .map(|k| {
            let c = sc.commandes_au_pas(k);
            let e = sim.pas(Commandes { haut: c.up, droite: c.right, bas: c.down, gauche: c.left, reset: c.reset });
            Echantillon { position: e.position, rotation: e.rotation, vitesse_kmh: e.vitesse_kmh, braquage: e.braquage }
        })
        .collect()
}

/// Les deux séries côte à côte, plus les écarts. Une ligne par pas.
fn csv(sc: &Scenario, orig: &[Echantillon], rust: &[Echantillon], d: &Ecarts) -> String {
    let mut s = String::from(
        "pas,t,up,right,down,left,reset,\
orig_x,orig_y,orig_z,orig_qx,orig_qy,orig_qz,orig_qw,orig_vitesse_kmh,orig_braquage,\
rust_x,rust_y,rust_z,rust_qx,rust_qy,rust_qz,rust_qw,rust_vitesse_kmh,rust_braquage,\
ecart_position_m,ecart_vitesse_kmh,ecart_orientation_deg,ecart_braquage\n",
    );
    for k in 0..d.len() {
        let c = sc.commandes_au_pas(k as u32);
        let _ = write!(s, "{k},{:?},{},{},{},{},{}", (k as f64 + 1.0) * DT, c.up as u8, c.right as u8, c.down as u8, c.left as u8, c.reset as u8);
        for e in [&orig[k], &rust[k]] {
            for v in e.position.iter().chain(&e.rotation) {
                let _ = write!(s, ",{v:?}");
            }
            let _ = write!(s, ",{:?},{:?}", e.vitesse_kmh, e.braquage);
        }
        let _ = writeln!(s, ",{:?},{:?},{:?},{:?}", d.position[k], d.vitesse[k], d.orientation[k], d.braquage[k]);
    }
    s
}
