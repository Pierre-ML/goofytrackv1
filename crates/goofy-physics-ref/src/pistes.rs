//! Pistes de test : une grande surface plate générée par le programme, ou une piste existante.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use polytrack_codes::{
    v6::{self, Block, Direction, Environment, Part, TrackInfo},
};

// Pièces des circuits du mod (identifiants 226 à 255) : leur géométrie vient des mêmes fichiers que dans le jeu.
#[path = "pistes_mod.rs"]
mod pistes_mod;

/// Identifiant de la pièce « dalle plate » 20 m x 20 m x 0,21 m (12 triangles, sans bords).
const ID_DALLE: u8 = 25;
/// Identifiant de la pièce de départ plate (20 m x 20 m, hauteur 0,21 m, voiture posée dessus).
const ID_DEPART_PLAT: u8 = 92;
/// Identifiant de la pièce d'arrivée plate (polysim exige une arrivée ; posée dans un coin).
const ID_ARRIVEE_PLATE: u8 = 76;
/// Pas de la grille, en cases de 5 m : une pièce fait 20 m.
const PAS_CASES: u32 = 4;

/// Une piste prête à jouer : son nom (dossier de sortie) et son code d'export.
pub struct Piste {
    pub nom: String,
    pub code: String,
}

/// Génère la piste « plate » : une grille de `n` x `n` dalles de 20 m (n = 100 donne 2 km x 2 km),
/// avec la voiture au départ près d'un bord (milieu en x, 240 m du bord +z), qui roule vers -z.
pub fn plate(n: u32) -> Result<Piste> {
    if !(15..=200).contains(&n) {
        bail!("taille de la grille plate : entre 15 et 200 dalles par côté (reçu {n})");
    }
    let milieu = n / 2;
    // La voiture part vers -z : on la pose près du bord +z (assez loin pour tourner en rond), au milieu en x, pour avoir toute la longueur devant elle.
    let depart_j = n - 12;
    // Coordonnées de bloc : x = PAS_CASES * i ; le monde est (x + min) * 5 m, donc min = -x_milieu
    // pour que la pièce du milieu soit en (0, 0, 0).
    let min = -((PAS_CASES * milieu) as i32);
    let mut dalles = Vec::new();
    for i in 0..n {
        for j in 0..n {
            if (i == milieu && j == depart_j) || (i == 0 && j == 0) {
                continue;
            }
            dalles.push(bloc(PAS_CASES * i, PAS_CASES * j, None));
        }
    }
    let depart = bloc(PAS_CASES * milieu, PAS_CASES * depart_j, Some(0));
    let arrivee = bloc(0, 0, None);
    let info = TrackInfo {
        env: Environment::Summer,
        sun_dir: 0,
        min_x: min,
        min_y: 0,
        min_z: min,
        // 2 octets par coordonnée (x, y, z)
        data_bytes: 2 | (2 << 2) | (2 << 4),
        parts: vec![
            Part { id: ID_DEPART_PLAT, amount: 1, blocks: vec![depart] },
            Part { id: ID_ARRIVEE_PLATE, amount: 1, blocks: vec![arrivee] },
            Part { id: ID_DALLE, amount: dalles.len() as u32, blocks: dalles },
        ],
    };
    let donnees = v6::encode_track_data(&info).context("encodage des données de la piste")?;
    let code = code_export("plate", "goofy-physics-ref", &donnees)?;
    Ok(Piste { nom: "plate".into(), code })
}

fn bloc(x: u32, z: u32, start_order: Option<u32>) -> Block {
    Block { x, y: 0, z, rotation: 0, dir: Direction::YPos, color: 0, cp_order: None, start_order }
}

/// Charge une piste existante : `chemin` est un fichier `.track` (code d'export PolyTrack),
/// ou un nom sans extension cherché dans `assets/tracks/` puis `game/base/tracks/official/`.
pub fn depuis_fichier(racine: &Path, chemin: &str) -> Result<Piste> {
    let direct = PathBuf::from(chemin);
    let candidats = [
        direct.clone(),
        racine.join("assets/tracks").join(format!("{chemin}.track")),
        racine.join("game/base/tracks/official").join(format!("{chemin}.track")),
    ];
    let trouve = candidats
        .iter()
        .find(|c| c.is_file())
        .with_context(|| format!("piste introuvable : {chemin}"))?;
    let code = std::fs::read_to_string(trouve)?.trim().to_string();
    let nom = trouve.file_stem().and_then(|s| s.to_str()).unwrap_or("piste").to_string();
    // un circuit du mod utilise des pièces que le moteur d'origine ne connaît que par la configuration
    // que le jeu lui envoie : on la reconstruit (voir pistes_mod.rs)
    if pistes_mod::est_circuit_mod(&nom) {
        pistes_mod::enregistrer(racine).with_context(|| format!("pièces du circuit {nom}"))?;
    }
    Ok(Piste { nom, code })
}

/// Compresse en zlib (taille de fenêtre `bits`) avec un tampon qui grandit.
///
/// `polytrack_codes::tools::compress_*` n'utilisent qu'un tampon fixe de 4096 octets et tronquent
/// silencieusement les grandes pistes : on refait la compression ici (même format, même niveau).
fn compresser(donnees: &[u8], bits: u8) -> Result<Vec<u8>> {
    use flate2::{Compress, Compression, FlushCompress, Status};
    let mut c = Compress::new_with_window_bits(Compression::best(), true, bits);
    let mut sortie = Vec::with_capacity(donnees.len() / 2 + 64);
    loop {
        let deja = c.total_in() as usize;
        let etat = c.compress_vec(&donnees[deja..], &mut sortie, FlushCompress::Finish)?;
        match etat {
            Status::StreamEnd => return Ok(sortie),
            _ => sortie.reserve(sortie.capacity().max(4096)),
        }
    }
}

/// Code d'export PolyTrack (même suite d'opérations que `polytrack_codes::v6::encode_track_code`).
fn code_export(nom: &str, auteur: &str, donnees: &[u8]) -> Result<String> {
    use polytrack_codes::tools::encode;
    let mut brut = vec![nom.len() as u8];
    brut.extend_from_slice(nom.as_bytes());
    brut.push(auteur.len() as u8);
    brut.extend_from_slice(auteur.as_bytes());
    brut.push(0); // pas de date de modification
    brut.extend_from_slice(donnees);
    let etape1 = encode(&compresser(&brut, 9)?).context("encodage (étape 1)")?;
    let etape2 = encode(&compresser(etape1.as_bytes(), 15)?).context("encodage (étape 2)")?;
    Ok(format!("PolyTrack2{etape2}"))
}
