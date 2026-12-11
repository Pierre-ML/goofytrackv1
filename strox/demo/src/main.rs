// Strox, moteur physique de GoofyTrack.
// Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn), développeur principal.
// Libre d'utilisation et de modification, à condition de citer le développeur principal : voir strox/LICENSE
// (et strox/AUTRES-LICENCES.md pour le code de Bullet et de musl porté ici).

//! Démo jouable : conduire la voiture du moteur `strox` au clavier et la comparer au moteur
//! d'origine (voir le README du crate).

mod decor;
mod moteur;

use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use decor::{Decor, ParamVoiture, Tampon, dessiner_sol, dessiner_voiture};
use strox::{Commandes, Piste, Reglages, Vec3 as V3};
use strox_ref::geometrie::{GeometriePiste, construire_piste, geometrie};
use strox_ref::pistes;
use macroquad::miniquad;
use macroquad::prelude::*;
use moteur::{Etat, Moteur, Nom};

const AIDE: &str = "Usage : strox-demo [--piste plate|summer1|spa|monaco|forest|…] [--moteur rust|original]
                          [--fantome] [--aveugle] [--wasm <chemin>]
                          [--essai <secondes>] [--capture <image.png>]
  --piste     piste (défaut : spa) : plate, une piste officielle, un circuit du mod ou un fichier .track
  --moteur    moteur piloté au départ (défaut : rust)
  --fantome   affiche l'autre moteur en transparent, rejouant les mêmes commandes
  --aveugle   cache le nom du moteur (choisi au hasard) ; V le révèle
  --essai <s> sans fenêtre : simule <s> secondes (repos 1 s, puis accélération) et imprime vitesse et position
  --capture   enregistre une image après 5 s de conduite automatique, puis quitte";

/// Rayon de dessin de la piste et de la montagne autour de la caméra (m).
const PORTEE_PISTE: f32 = 500.0;
const PORTEE_MONTAGNE: f32 = 2500.0;
/// Plafond de pas par image : 0,1 s de temps réel, comme le jeu.
const PAS_MAX_PAR_IMAGE: u32 = 100;

struct Options {
    piste: String,
    moteur: Nom,
    fantome: bool,
    aveugle: bool,
    wasm: PathBuf,
    essai: Option<f64>,
    capture: Option<String>,
}

fn lire_options() -> Result<Options> {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut o = Options {
        piste: "spa".into(),
        moteur: Nom::Rust,
        fantome: false,
        aveugle: false,
        wasm: racine.join("game/base/goofytrack_physics.wasm"),
        essai: None,
        capture: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valeur = || args.next().with_context(|| format!("{a} attend une valeur"));
        match a.as_str() {
            "--piste" => o.piste = valeur()?,
            "--moteur" => {
                o.moteur = match valeur()?.as_str() {
                    "rust" => Nom::Rust,
                    "original" => Nom::Original,
                    autre => bail!("--moteur : rust ou original (reçu {autre})"),
                }
            }
            "--fantome" => o.fantome = true,
            "--aveugle" => o.aveugle = true,
            "--wasm" => o.wasm = PathBuf::from(valeur()?),
            "--essai" => o.essai = Some(valeur()?.parse().context("--essai : nombre de secondes attendu")?),
            "--capture" => o.capture = Some(valeur()?),
            "-h" | "--help" => {
                println!("{AIDE}");
                std::process::exit(0);
            }
            _ => bail!("option inconnue : {a}\n{AIDE}"),
        }
    }
    Ok(o)
}

/// La piste chargée : géométrie pour le dessin, piste du moteur Rust, code pour le moteur d'origine.
struct Monde {
    geo: GeometriePiste,
    piste: Piste,
    code: String,
    wasm: PathBuf,
}

impl Monde {
    fn charger(o: &Options) -> Result<Monde> {
        let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let p = if o.piste == "plate" { pistes::plate(100)? } else { pistes::depuis_fichier(&racine, &o.piste)? };
        println!("Piste {} : géométrie de collision…", p.nom);
        let geo = geometrie(&p.code)?;
        println!("  {} pièces, {} triangles, {} triangles de montagne", geo.pieces.len(), geo.triangles.len(), geo.montagne.len());
        let piste = construire_piste(&geo);
        Ok(Monde { geo, piste, code: p.code, wasm: o.wasm.clone() })
    }

    fn depart(&self) -> (V3, [f32; 4]) {
        (self.geo.depart_position, self.geo.depart_rotation)
    }

    fn moteur(&self, nom: Nom) -> Result<Moteur> {
        Moteur::nouveau(nom, &self.piste, self.depart(), &self.wasm, &self.code)
    }
}

/// Une partie : le moteur piloté et, éventuellement, le fantôme (l'autre moteur, mêmes commandes).
struct Partie {
    actif: Moteur,
    fantome: Option<Moteur>,
    etat: Etat,
    etat_fantome: Option<Etat>,
    rotation_roues: f32,
    rotation_roues_fantome: f32,
}

impl Partie {
    fn nouvelle(monde: &Monde, nom: Nom, avec_fantome: bool) -> Result<Partie> {
        let actif = monde.moteur(nom)?;
        let fantome = if avec_fantome { Some(monde.moteur(nom.autre())?) } else { None };
        Ok(Partie { actif, fantome, etat: Etat::default(), etat_fantome: None, rotation_roues: 0.0, rotation_roues_fantome: 0.0 })
    }

    /// Un pas de 1 ms pour les deux moteurs avec les mêmes commandes.
    fn pas(&mut self, c: Commandes) -> Result<()> {
        self.etat = self.actif.pas(c)?;
        self.rotation_roues -= self.etat.vitesse_kmh / 3.6 / 0.331 * 0.001;
        if let Some(f) = &mut self.fantome {
            let e = f.pas(c)?;
            self.rotation_roues_fantome -= e.vitesse_kmh / 3.6 / 0.331 * 0.001;
            self.etat_fantome = Some(e);
        }
        Ok(())
    }

    fn ecart(&self) -> Option<f32> {
        let f = self.etat_fantome.as_ref()?;
        Some(Vec3::from(self.etat.position).distance(Vec3::from(f.position)))
    }
}

fn main() {
    let options = match lire_options() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("erreur : {e:#}");
            std::process::exit(2);
        }
    };
    if let Some(duree) = options.essai {
        if let Err(e) = essai(&options, duree) {
            eprintln!("erreur : {e:#}");
            std::process::exit(1);
        }
        return;
    }
    let conf = macroquad::conf::Conf {
        miniquad_conf: miniquad::conf::Conf {
            window_title: "GoofyTrack - démo strox".into(),
            window_width: 1280,
            window_height: 720,
            sample_count: 4,
            ..Default::default()
        },
        draw_call_vertex_capacity: 65_000,
        draw_call_index_capacity: 65_000,
        ..Default::default()
    };
    macroquad::Window::from_config(conf, async {
        if let Err(e) = jouer(options).await {
            eprintln!("erreur : {e:#}");
            std::process::exit(1);
        }
    });
}

/// Mode sans fenêtre : repos 1 s, puis « haut » ; imprime l'état chaque seconde.
fn essai(o: &Options, duree: f64) -> Result<()> {
    let monde = Monde::charger(o)?;
    let mut partie = Partie::nouvelle(&monde, o.moteur, o.fantome)?;
    println!("Moteur piloté : {} ; départ {:?}", o.moteur.libelle(), monde.depart().0);
    let debut = Instant::now();
    let pas_total = (duree * 1000.0).round() as u32;
    for k in 0..pas_total {
        let c = Commandes { haut: k >= 1000, ..Default::default() };
        partie.pas(c)?;
        if (k + 1) % 1000 == 0 || k + 1 == pas_total {
            let e = &partie.etat;
            let ecart = partie.ecart().map_or(String::new(), |d| format!(" écart fantôme {d:.4} m"));
            println!(
                "t={:6.2} s  pos=({:9.3}, {:7.3}, {:9.3})  {:7.2} km/h  roues {}{}{}{}  braquage {:+.4}{}",
                (k + 1) as f64 / 1000.0, e.position[0], e.position[1], e.position[2], e.vitesse_kmh,
                e.contacts[0] as u8, e.contacts[1] as u8, e.contacts[2] as u8, e.contacts[3] as u8, e.braquage, ecart
            );
        }
    }
    println!("{} pas en {:.2} s de calcul", pas_total, debut.elapsed().as_secs_f64());
    Ok(())
}

/// Caméra de poursuite lissée et autres vues.
struct Camera {
    mode: usize,
    position: Vec3,
    cap: Vec3,
    initialisee: bool,
}

const NOMS_CAMERAS: [&str; 3] = ["poursuite", "capot", "dessus"];

impl Camera {
    fn calculer(&mut self, e: &Etat, dt: f32) -> Camera3D {
        let q = Quat::from_xyzw(e.rotation[0], e.rotation[1], e.rotation[2], e.rotation[3]).normalize();
        let pos = Vec3::from(e.position);
        let avant = q * Vec3::Z;
        let haut = q * Vec3::Y;
        let plat = vec3(avant.x, 0.0, avant.z);
        if !self.initialisee {
            self.cap = if plat.length() > 0.3 { plat.normalize() } else { Vec3::Z };
        } else if plat.length() > 0.3 {
            let k = 1.0 - (-dt * 4.0).exp();
            self.cap = (self.cap + (plat.normalize() - self.cap) * k).normalize_or_zero();
            if self.cap == Vec3::ZERO {
                self.cap = Vec3::Z;
            }
        }
        match self.mode {
            0 => {
                let voulue = pos - self.cap * 7.5 + Vec3::Y * 2.8;
                if self.initialisee {
                    self.position += (voulue - self.position) * (1.0 - (-dt * 8.0).exp());
                } else {
                    self.position = voulue;
                }
                self.initialisee = true;
                Camera3D { position: self.position, target: pos + Vec3::Y * 1.0 + self.cap * 2.0, up: Vec3::Y, fovy: 65f32.to_radians(), z_near: 0.2, z_far: 6000.0, ..Default::default() }
            }
            1 => {
                self.initialisee = true;
                let oeil = pos + q * vec3(0.0, 0.95, 0.35);
                Camera3D { position: oeil, target: oeil + avant * 10.0 + haut * -0.2, up: haut, fovy: 75f32.to_radians(), z_near: 0.1, z_far: 6000.0, ..Default::default() }
            }
            _ => {
                self.initialisee = true;
                Camera3D { position: pos + Vec3::Y * 45.0, target: pos, up: self.cap, fovy: 60f32.to_radians(), z_near: 0.5, z_far: 6000.0, ..Default::default() }
            }
        }
    }
}

fn commandes_clavier() -> Commandes {
    let une = |t: &[KeyCode]| t.iter().any(|k| is_key_down(*k));
    Commandes {
        haut: une(&[KeyCode::Up, KeyCode::Z, KeyCode::W]),
        bas: une(&[KeyCode::Down, KeyCode::S]),
        gauche: une(&[KeyCode::Left, KeyCode::Q, KeyCode::A]),
        droite: une(&[KeyCode::Right, KeyCode::D]),
        reset: false,
    }
}

fn chrono(ms: u32) -> String {
    format!("{}:{:02}.{:03}", ms / 60_000, ms / 1000 % 60, ms % 1000)
}

async fn jouer(o: Options) -> Result<()> {
    let monde = Monde::charger(&o)?;
    let debut = Instant::now();
    let decor_piste = Decor::piste(&monde.geo.triangles);
    let decor_montagne = Decor::montagne(&monde.geo.montagne);
    println!("Décor : {} + {} triangles, {:.2} s", decor_piste.triangles, decor_montagne.triangles, debut.elapsed().as_secs_f64());
    let reglages = Reglages::default();

    let mut nom = o.moteur;
    if o.aveugle {
        let n = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        nom = if n % 2 == 0 { Nom::Rust } else { Nom::Original };
    }
    let mut fantome = o.fantome;
    let mut revele = !o.aveugle;
    let mut partie = Partie::nouvelle(&monde, nom, fantome)?;
    let mut camera = Camera { mode: 0, position: Vec3::ZERO, cap: Vec3::Z, initialisee: false };
    let mut tampon = Tampon::default();
    let mut accumulateur = 0.0f64;
    let (mut pas_fenetre, mut pas_par_s, mut debut_fenetre) = (0u32, 0u32, Instant::now());
    let auto = o.capture.is_some();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::C) {
            camera.mode = (camera.mode + 1) % NOMS_CAMERAS.len();
        }
        if is_key_pressed(KeyCode::V) {
            revele = true;
        }
        let mut recommencer = is_key_pressed(KeyCode::R);
        if is_key_pressed(KeyCode::Tab) {
            nom = nom.autre();
            recommencer = true;
        }
        if is_key_pressed(KeyCode::G) {
            fantome = !fantome;
            recommencer = true;
        }
        if recommencer {
            partie = Partie::nouvelle(&monde, nom, fantome)?;
            camera.initialisee = false;
            accumulateur = 0.0;
        }

        // temps : autant de pas de 1 ms que de temps réel écoulé, plafonné à 0,1 s
        let dt = get_frame_time().min(0.1);
        accumulateur += f64::from(dt);
        let mut commandes = commandes_clavier();
        if auto {
            commandes = Commandes { haut: true, ..Default::default() };
        }
        let mut n = 0;
        while accumulateur > 0.001 && n < PAS_MAX_PAR_IMAGE {
            accumulateur -= 0.001;
            partie.pas(commandes)?;
            n += 1;
        }
        pas_fenetre += n;
        if debut_fenetre.elapsed().as_secs_f64() >= 1.0 {
            pas_par_s = (f64::from(pas_fenetre) / debut_fenetre.elapsed().as_secs_f64()).round() as u32;
            pas_fenetre = 0;
            debut_fenetre = Instant::now();
        }

        // dessin
        clear_background(Color::new(0.55, 0.72, 0.90, 1.0));
        let cam = camera.calculer(&partie.etat, dt);
        set_camera(&cam);
        let centre = Vec3::from(partie.etat.position);
        if monde.geo.sol_y.is_some() {
            dessiner_sol(&mut tampon, centre, monde.geo.sol_y.unwrap_or(0.0));
        }
        decor_montagne.dessiner(centre, PORTEE_MONTAGNE);
        decor_piste.dessiner(centre, PORTEE_PISTE);
        let voiture = |e: &Etat, rot: f32, couleur: [f32; 3], alpha: f32| ParamVoiture {
            position: Vec3::from(e.position),
            rotation: Quat::from_xyzw(e.rotation[0], e.rotation[1], e.rotation[2], e.rotation[3]).normalize(),
            braquage: e.braquage,
            suspension: e.suspension,
            contacts: e.contacts,
            rotation_roues: rot,
            couleur,
            alpha,
            reglages: &reglages,
        };
        dessiner_voiture(&mut tampon, &voiture(&partie.etat, partie.rotation_roues, [0.85, 0.16, 0.12], 1.0));
        tampon.vider_dessiner();
        if let Some(f) = &partie.etat_fantome {
            dessiner_voiture(&mut tampon, &voiture(f, partie.rotation_roues_fantome, [0.15, 0.55, 0.95], 0.40));
            tampon.vider_dessiner();
        }

        set_default_camera();
        dessiner_hud(&partie, nom, revele, fantome, camera.mode, pas_par_s);
        if let Some(chemin) = &o.capture {
            if partie.etat.pas >= 5000 {
                get_screen_data().export_png(chemin);
                println!("Image enregistrée : {chemin}");
                break;
            }
        }
        next_frame().await;
    }
    Ok(())
}

fn dessiner_hud(p: &Partie, nom: Nom, revele: bool, fantome: bool, camera: usize, pas_par_s: u32) {
    let e = &p.etat;
    let blanc = Color::new(1.0, 1.0, 1.0, 1.0);
    let ombre = |texte: &str, x: f32, y: f32, taille: f32, c: Color| {
        draw_text(texte, x + 1.5, y + 1.5, taille, Color::new(0.0, 0.0, 0.0, 0.8));
        draw_text(texte, x, y, taille, c);
    };
    let moteur = if revele { nom.libelle() } else { "? (V pour révéler)" };
    ombre(&format!("Moteur : {moteur}"), 16.0, 28.0, 26.0, Color::new(1.0, 0.8, 0.3, 1.0));
    ombre(&format!("{:.0} km/h", e.vitesse_kmh.abs()), 16.0, 66.0, 44.0, blanc);
    let mut y = 96.0;
    let mut ligne = |t: String| {
        ombre(&t, 16.0, y, 22.0, blanc);
        y += 24.0;
    };
    ligne(format!("Temps {}", chrono(e.pas)));
    if let Some(pp) = e.points_passage {
        let fin = e.arrivee_ms.map_or(String::new(), |ms| format!(" ; arrivée {}", chrono(ms)));
        ligne(format!("Points de passage franchis : {pp}{fin}"));
    } else if let Some(f) = &p.etat_fantome {
        if let Some(pp) = f.points_passage {
            let fin = f.arrivee_ms.map_or(String::new(), |ms| format!(" ; arrivée {}", chrono(ms)));
            ligne(format!("Points de passage (original) : {pp}{fin}"));
        }
    }
    ligne(format!("Braquage {:+.3} rad", e.braquage));
    ligne(format!("Pas/s : {pas_par_s}   Caméra : {}", NOMS_CAMERAS[camera]));
    if fantome {
        let ecart = p.ecart().map_or("-".to_string(), |d| format!("{d:.3} m"));
        ligne(format!("Fantôme (bleu) : écart {ecart}"));
    } else {
        ligne("Fantôme : désactivé (G)".to_string());
    }
    // roues : avant en haut, gauche à gauche (roues 0 et 1 avant, 0 et 2 à gauche)
    let (x0, y0) = (screen_width() - 90.0, 40.0);
    for (i, (dx, dy)) in [(0.0, 0.0), (36.0, 0.0), (0.0, 56.0), (36.0, 56.0)].into_iter().enumerate() {
        let c = if e.contacts[i] { Color::new(0.2, 0.9, 0.3, 1.0) } else { Color::new(0.9, 0.2, 0.2, 1.0) };
        draw_rectangle(x0 + dx, y0 + dy, 26.0, 42.0, c);
    }
    ombre("Roues au sol", x0 - 20.0, y0 - 10.0, 18.0, blanc);
    ombre(
        "Flèches/ZQSD : conduire | R : départ | C : caméra | Tab : changer de moteur | G : fantôme | V : révéler | Échap : quitter",
        16.0,
        screen_height() - 16.0,
        20.0,
        blanc,
    );
}
