//! Pièces des circuits du mod (identifiants 226 à 255), telles que le jeu les envoie au moteur physique.
//!
//! Dans le jeu, chaque circuit est fait de quatre pièces libres (route, départ, point de passage, arrivée),
//! plus, pour Monaco GP et Forest Speedway, une route « pit lane ouverte ». `goofy-build` les déclare au jeu
//! et au worker (`crates/goofy-build/src/patch/circuits.rs`), après toutes les pièces d'origine, circuit par
//! circuit. Le jeu en tire, pour chaque pièce, un maillage de collision : les triangles des maillages du
//! modèle `assets/tracks/<circuit>/<circuit>.glb` (primitives mises bout à bout, sans retournement ni
//! décalage), et il l'envoie au moteur par `addTrackPartConfiguration` avec le détecteur et le décalage de
//! départ de la pièce.
//!
//! Ce module refait la même chose depuis les mêmes fichiers : la table des circuits est celle de
//! `goofy-build` (`tracks.rs`, incluse telle quelle), les identifiants, la largeur des portes et les options
//! viennent de `assets/tracks/<circuit>/<circuit>.json`, la géométrie du `.glb`. Chaque maillage est vérifié
//! contre la somme SHA-256 que le jeu contrôle lui aussi (`checksums.json`) : si elle diffère, on s'arrête.

use std::{collections::BTreeMap, fs, path::Path, sync::OnceLock};

use anyhow::{Context, Result, anyhow, bail};
use polysim::data_reader::{Detector, ExtraParts, SIM_DATA, TrackPart, load_assets, register_extra_parts};
use serde_json::Value;
use sha2::{Digest, Sha256};
use strox_physics::{Detecteur, fichier::{DonneesSable, PieceFichier, PisteFichier, Sol, TypePiece}};

// Le décodeur des pistes de polysim (celui qui connaît aussi les pièces du mod), inclus comme le fait
// `geometrie.rs` : le décodage donne l'ordre des pièces, leur orientation et leurs ordres de départ et de passage.
#[allow(dead_code, unused_imports, clippy::all)]
#[path = "../vendor/polysim/src/simulation/types.rs"]
mod types;
#[allow(dead_code, unused_imports, clippy::all)]
#[path = "../vendor/polysim/src/simulation/track.rs"]
mod track;

// La table des circuits du build (identifiants des pièces, hauteur de départ, route ouverte) : la même source.
#[allow(dead_code)]
#[path = "../../../crates/goofy-build/src/tracks.rs"]
mod tracks;

/// Hauteur d'apparition de la voiture au départ de Monaco GP (`ctx.rs` de goofy-build : `start: Some(0.18)`).
const DEPART_MONACO: f64 = 0.18;
/// Hauteur d'apparition par défaut (celle des pièces d'origine, `CircuitData::start_height`).
const DEPART_DEFAUT: f64 = 0.35;
/// Pièces d'origine de référence : un point de passage et une arrivée (leur type de détecteur est celui du mod).
const ID_POINT_DE_PASSAGE: u32 = 52;
const ID_ARRIVEE: u32 = 76;

/// Un circuit du mod, tel que `CircuitData` de goofy-build le décrit.
struct Circuit {
    /// Préfixe des maillages et nom de la scène du `.glb` (`Spa`, `Monaco`...).
    nom: String,
    /// Nom du dossier et du modèle (`spa`, `monaco`...).
    cle: String,
    /// Route, départ, point de passage, arrivée.
    ids: [u32; 4],
    /// Route avec la pit lane ouverte : identifiant et maillage.
    route_ouverte: Option<(u32, String)>,
    hauteur_depart: f64,
    largeur_portes: f64,
    /// Murs invisibles, dans un maillage à part (`<nom>RoadInvisible`), collés à la route.
    murs_caches: bool,
    /// Le circuit apporte son terrain : pas de montagnes.
    terrain: bool,
}

/// Vrai pour `monaco` et les circuits de `tracks::CIRCUITS` (leurs pistes utilisent des pièces du mod).
pub fn est_circuit_mod(nom: &str) -> bool {
    nom == "monaco" || tracks::CIRCUITS.iter().any(|c| c.key == nom)
}

/// Vrai comme `js::truthy` du build : présent, ni `null`, ni `false`, ni 0, ni vide.
fn vrai(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn lire_json(chemin: &Path) -> Result<Value> {
    let texte = fs::read_to_string(chemin).with_context(|| format!("lecture de {}", chemin.display()))?;
    serde_json::from_str(&texte).with_context(|| format!("{} n'est pas du JSON valide", chemin.display()))
}

/// Les circuits dans l'ordre du jeu (celui de `Ctx::load_from`) : Monaco GP, puis `tracks::CIRCUITS`.
fn circuits(racine: &Path) -> Result<Vec<Circuit>> {
    let dossier = |cle: &str| racine.join("assets/tracks").join(cle);
    let mut liste = Vec::new();

    let decrire = |nom: &str, cle: &str, hauteur: f64, route_ouverte: Option<(u32, String)>| -> Result<Circuit> {
        let json = lire_json(&dossier(cle).join(format!("{cle}.json")))?;
        let id = |champ: &str| -> Result<u32> {
            json["ids"][champ]
                .as_u64()
                .map(|v| v as u32)
                .with_context(|| format!("{cle}.json : pas de ids.{champ}"))
        };
        Ok(Circuit {
            nom: nom.into(),
            cle: cle.into(),
            ids: [id("road")?, id("start")?, id("checkpoint")?, id("finish")?],
            route_ouverte,
            hauteur_depart: hauteur,
            largeur_portes: json["gateWidth"].as_f64().with_context(|| format!("{cle}.json : pas de gateWidth"))?,
            murs_caches: vrai(json.get("hidden")),
            terrain: vrai(json.get("terrain")),
        })
    };

    // Monaco GP : la route ouverte est annoncée par son JSON (`openRoad`)
    let monaco = lire_json(&dossier("monaco").join("monaco.json"))?;
    let ouverte = monaco["openRoad"].as_u64().map(|id| (id as u32, "MonacoRoadOpen".to_string()));
    liste.push(decrire("Monaco", "monaco", DEPART_MONACO, ouverte)?);
    for c in &tracks::CIRCUITS {
        // sur les autres circuits, la route ouverte est la route sans le mur invisible qui ferme la pit lane
        let ouverte = c.open_road.map(|id| (id, format!("{}Road", c.mesh)));
        liste.push(decrire(c.mesh, c.key, c.start_height.unwrap_or(DEPART_DEFAUT), ouverte)?);
    }
    Ok(liste)
}

// ---------------------------------------------------------------- lecture du .glb

struct Glb {
    json: Value,
    bin: Vec<u8>,
}

fn lire_glb(chemin: &Path) -> Result<Glb> {
    let octets = fs::read(chemin).with_context(|| format!("lecture de {}", chemin.display()))?;
    let u32_at = |o: usize| -> Result<usize> {
        let b = octets.get(o..o + 4).context("glb tronqué")?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    if octets.get(0..4) != Some(b"glTF") {
        bail!("{} n'est pas un .glb", chemin.display());
    }
    let (mut json, mut bin) = (None, Vec::new());
    let mut o = 12;
    while o + 8 <= octets.len() {
        let taille = u32_at(o)?;
        let genre = &octets[o + 4..o + 8];
        let corps = octets.get(o + 8..o + 8 + taille).context("morceau de glb tronqué")?;
        match genre {
            b"JSON" => json = Some(serde_json::from_slice(corps).context("JSON du glb")?),
            b"BIN\0" => bin = corps.to_vec(),
            _ => {}
        }
        o += 8 + taille.div_ceil(4) * 4;
    }
    Ok(Glb { json: json.context("glb sans morceau JSON")?, bin })
}

impl Glb {
    /// Les positions (x, y, z de chaque sommet, triangles non indexés) du nœud `noeud` de la scène `scene` :
    /// les primitives de son maillage mises bout à bout, comme le jeu fusionne les enfants du groupe.
    fn sommets(&self, scene: &str, noeud: &str) -> Result<Vec<f32>> {
        let j = &self.json;
        let scene_json = j["scenes"]
            .as_array()
            .and_then(|s| s.iter().find(|s| s["name"] == scene))
            .with_context(|| format!("scène « {scene} » absente"))?;
        let noeuds = j["nodes"].as_array().context("glb sans nodes")?;
        let n = scene_json["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| i.as_u64().and_then(|i| noeuds.get(i as usize)))
            .find(|n| n["name"] == noeud)
            .with_context(|| format!("maillage « {noeud} » absent de la scène « {scene} »"))?;
        // le jeu applique la matrice locale du nœud : aucun maillage du mod n'en a, on le vérifie
        for champ in ["matrix", "translation", "rotation", "scale", "children"] {
            if n.get(champ).is_some() {
                bail!("{noeud} : champ « {champ} » non pris en charge");
            }
        }
        let maillage = &j["meshes"][n["mesh"].as_u64().context("nœud sans maillage")? as usize];
        let mut sommets = Vec::new();
        for p in maillage["primitives"].as_array().context("maillage sans primitives")? {
            if p.get("indices").is_some() || p["mode"].as_u64().is_some_and(|m| m != 4) {
                bail!("{noeud} : seuls les triangles non indexés sont pris en charge");
            }
            let acc = &j["accessors"][p["attributes"]["POSITION"].as_u64().context("sans POSITION")? as usize];
            if acc["componentType"] != 5126 || acc["type"] != "VEC3" {
                bail!("{noeud} : positions attendues en VEC3 flottants");
            }
            let vue = &j["bufferViews"][acc["bufferView"].as_u64().context("accessor sans bufferView")? as usize];
            let debut = vue["byteOffset"].as_u64().unwrap_or(0) as usize + acc["byteOffset"].as_u64().unwrap_or(0) as usize;
            let pas = vue["byteStride"].as_u64().unwrap_or(12) as usize;
            let nombre = acc["count"].as_u64().context("accessor sans count")? as usize;
            for k in 0..nombre {
                let a = debut + k * pas;
                let b = self.bin.get(a..a + 12).with_context(|| format!("{noeud} : données hors du glb"))?;
                for c in 0..3 {
                    sommets.push(f32::from_le_bytes([b[4 * c], b[4 * c + 1], b[4 * c + 2], b[4 * c + 3]]));
                }
            }
        }
        if sommets.len() % 9 != 0 {
            bail!("{noeud} : le nombre de sommets n'est pas un multiple de 3");
        }
        Ok(sommets)
    }
}

// ---------------------------------------------------------------- les pièces

fn somme(sommets: &[f32]) -> String {
    let mut h = Sha256::new();
    for v in sommets {
        h.update(v.to_le_bytes());
    }
    h.finalize().iter().map(|o| format!("{o:02x}")).collect()
}

/// Une pièce d'un circuit du mod avec ce qu'il faut pour la mettre dans un fichier de piste de Godot.
#[derive(Clone, Debug)]
pub struct PieceCircuit {
    /// Clé du circuit (`spa`, `monaco`...).
    pub cle: String,
    /// La pièce telle que le jeu l'envoie au moteur (maillage de collision, détecteur, décalage de départ).
    pub piece: TrackPart,
    /// Nom du maillage d'affichage dans `assets/tracks/<cle>/<cle>.glb` (la route sans ses murs invisibles).
    pub maillage: String,
    /// Route d'un circuit qui apporte son terrain (pas de montagne autour).
    pub terrain: bool,
}

/// Les pièces de tous les circuits, dans l'ordre où le jeu les envoie au moteur, avec les identifiants des
/// pièces dont le circuit apporte son terrain. Chaque maillage est vérifié contre `checksums.json`.
pub fn pieces(racine: &Path) -> Result<ExtraParts> {
    Ok(extra_parts(&pieces_par_circuit(racine)?))
}

fn extra_parts(detail: &[PieceCircuit]) -> ExtraParts {
    ExtraParts {
        parts: detail.iter().map(|p| p.piece.clone()).collect(),
        own_land_ids: detail.iter().filter(|p| p.terrain).map(|p| p.piece.id).collect(),
    }
}

/// Comme [`pieces`], pièce par pièce, avec le circuit et le maillage d'affichage de chacune.
pub fn pieces_par_circuit(racine: &Path) -> Result<Vec<PieceCircuit>> {
    // les types de détecteur du moteur d'origine (point de passage, arrivée) : ceux que le mod utilise aussi
    let origine = load_assets(SIM_DATA);
    let type_de = |id: u32| -> Result<i32> {
        origine
            .track_parts
            .iter()
            .find(|p| p.id == id)
            .and_then(|p| p.detector.as_ref())
            .map(|d| d.detector_type)
            .with_context(|| format!("pièce d'origine {id} sans détecteur"))
    };
    let (type_point, type_arrivee) = (type_de(ID_POINT_DE_PASSAGE)?, type_de(ID_ARRIVEE)?);

    let mut pieces = Vec::new();
    for c in circuits(racine)? {
        let dossier = racine.join("assets/tracks").join(&c.cle);
        let glb = lire_glb(&dossier.join(format!("{}.glb", c.cle)))?;
        let sommes = lire_json(&dossier.join("checksums.json")).unwrap_or(Value::Null);
        let [route, depart, point, arrivee] = c.ids;
        let n = &c.nom;
        let porte = |type_: i32| Detector {
            detector_type: type_,
            center: [0.0, 3.5, 0.0],
            size: [c.largeur_portes as f32, 7.0, 1.0],
        };

        // `affichage` : le maillage du .glb qui montre la pièce ; `terrain` : la route d'un circuit à terrain propre
        let mut ajouter = |id: u32, maillages: &[String], affichage: &str, terrain: bool, detecteur: Option<Detector>, decalage: Option<[f32; 3]>| -> Result<()> {
            let mut vertices = Vec::new();
            for m in maillages {
                vertices.extend(glb.sommets(n, m)?);
            }
            // le jeu contrôle la même somme au chargement de chaque pièce
            if let Some(attendue) = sommes.get(id.to_string()).and_then(Value::as_str) {
                let obtenue = somme(&vertices);
                if obtenue != attendue {
                    bail!("pièce {id} ({}) : somme {obtenue} au lieu de {attendue} : le maillage diffère de celui du jeu", maillages.join("+"));
                }
            }
            let piece = TrackPart { id, vertices, detector: detecteur, start_offset: decalage };
            pieces.push(PieceCircuit { cle: c.cle.clone(), piece, maillage: affichage.to_string(), terrain });
            Ok(())
        };

        let mut maillages_route = vec![format!("{n}Road")];
        if c.murs_caches {
            maillages_route.push(format!("{n}RoadInvisible"));
        }
        // la collision de la route comprend ses murs invisibles, l'affichage non
        ajouter(route, &maillages_route, &maillages_route[0], c.terrain, None, None)?;
        if let Some((id, maillage)) = &c.route_ouverte {
            ajouter(*id, std::slice::from_ref(maillage), maillage, c.terrain, None, None)?;
        }
        let (m_depart, m_point, m_arrivee) = (format!("{n}Start"), format!("{n}Checkpoint"), format!("{n}Finish"));
        ajouter(depart, std::slice::from_ref(&m_depart), &m_depart, false, None, Some([0.0, c.hauteur_depart as f32, 0.0]))?;
        ajouter(point, std::slice::from_ref(&m_point), &m_point, false, Some(porte(type_point)), None)?;
        ajouter(arrivee, std::slice::from_ref(&m_arrivee), &m_arrivee, false, Some(porte(type_arrivee)), None)?;
    }
    Ok(pieces)
}

/// Les pièces par circuit, gardées par [`enregistrer`] pour [`convertir`].
static DETAIL: OnceLock<Vec<PieceCircuit>> = OnceLock::new();

/// Enregistre les pièces du mod dans polysim (une fois par processus). À appeler avant le premier
/// chargement d'une piste du mod, et avant tout autre usage de polysim dans le processus.
pub fn enregistrer(racine: &Path) -> Result<()> {
    static ETAT: OnceLock<std::result::Result<(), String>> = OnceLock::new();
    ETAT.get_or_init(|| {
        let detail = pieces_par_circuit(racine).map_err(|e| format!("{e:#}"))?;
        if register_extra_parts(extra_parts(&detail)) {
            let _ = DETAIL.set(detail);
            Ok(())
        } else {
            Err("polysim a déjà chargé ses assets : les pièces du mod doivent être enregistrées avant toute autre piste".into())
        }
    })
    .clone()
    .map_err(|e| anyhow!(e))
}

// ---------------------------------------------------------------- fichiers de piste de Godot

/// Pièce standard de PolyTrack, pour les pistes qui en utilisent (Killer Loop).
fn type_standard(id: u32) -> Result<TypePiece> {
    // pièces standard refaites pour Godot par goofy-pieces (aucune donnée de game/base)
    let p = goofy_pieces::piece(id).with_context(|| format!("pièce standard {id} pas encore refaite pour Godot (goofy-pieces)"))?;
    Ok(TypePiece {
        id,
        triangles: p.triangles,
        frottement: 1.0,
        marge: strox::piste::MARGE_TRIANGLES,
        detecteur: p.detecteur.map(|(genre, centre, taille)| Detecteur { genre, centre, taille }),
        depart: p.depart,
        affichage: p.affichage,
        sable: None,
    })
}

/// Le sable des routes des circuits du mod, par identifiant de pièce (la route et la route ouverte d'un circuit ont le
/// même) : les tableaux exacts que le jeu donne à `sand_add_part` (`goofy_circuits::sand::sand_data`, la fonction qui
/// fabrique aussi `apex-sand.js`).
pub fn sable_des_circuits(racine: &Path) -> Result<BTreeMap<u32, DonneesSable>> {
    let donnees = goofy_circuits::sand::sand_data(&racine.join("assets")).context("données de sable des circuits")?;
    Ok(donnees.into_iter().map(|(id, d)| (id, DonneesSable { fine: d.fine, sable: d.sand, demi: d.half, bord: d.edge })).collect())
}

/// Le type de pièce d'un fichier de piste pour une pièce du mod, avec son sable s'il en a.
fn type_du_mod(p: &PieceCircuit, sable: &BTreeMap<u32, DonneesSable>) -> TypePiece {
    let t = &p.piece;
    TypePiece {
        id: t.id,
        triangles: t.vertices.chunks_exact(9).map(|v| [[v[0], v[1], v[2]], [v[3], v[4], v[5]], [v[6], v[7], v[8]]]).collect(),
        frottement: 1.0,
        marge: strox::piste::MARGE_TRIANGLES,
        detecteur: t.detector.as_ref().map(|d| Detecteur { genre: d.detector_type, centre: d.center, taille: d.size }),
        depart: t.start_offset,
        affichage: format!("circuits/{0}/{0}.glb#{1}", p.cle, p.maillage),
        sable: sable.get(&t.id).cloned(),
    }
}

/// Les clés des pistes du mod (`assets/tracks/<cle>.track`), Killer Loop compris.
pub fn cles_des_pistes() -> Vec<&'static str> {
    tracks::MOD_TRACKS.iter().map(|t| t.key()).collect()
}

/// Convertit la piste `cle` (`assets/tracks/<cle>.track`) en fichier de piste de Godot : les pièces posées dans
/// l'ordre du décodage de polysim (celui du tampon de 19 octets que le jeu envoie au moteur), les types de
/// pièce du circuit (route ouverte comprise), le sol `y = 0`, et pas de montagne.
///
/// Refuse les pistes qui posent des pièces standard de PolyTrack tant que `goofy-pieces` n'est pas branchée.
pub fn convertir(racine: &Path, cle: &str) -> Result<PisteFichier> {
    let mod_track = tracks::MOD_TRACKS.iter().find(|t| t.key() == cle).with_context(|| format!("piste inconnue : {cle}"))?;
    enregistrer(racine)?;
    let detail = DETAIL.get().context("pièces du mod non enregistrées")?;
    let code = fs::read_to_string(racine.join("assets/tracks").join(format!("{cle}.track"))).with_context(|| format!("lecture de {cle}.track"))?;
    let info = track::decode_track(code.trim()).with_context(|| format!("décodage de {cle}.track"))?;

    let mut pieces = Vec::new();
    for partie in &info.parts {
        for b in &partie.blocks {
            pieces.push(PieceFichier {
                id: u32::from(partie.id),
                x: b.x as i32 + info.min_x,
                y: b.y as i32 + info.min_y,
                z: b.z as i32 + info.min_z,
                axe: b.dir as u8,
                rotation: b.rotation,
                // ordre du point de passage, ou ordre de départ pour une pièce de départ
                ordre: b.cp_order.map(u32::from).or(b.start_order),
            });
        }
    }

    // les types : ceux du circuit d'abord (route ouverte comprise), puis ceux que la piste pose en plus
    let mut ids: Vec<u32> = detail.iter().filter(|p| p.cle == cle).map(|p| p.piece.id).collect();
    for p in &pieces {
        if !ids.contains(&p.id) {
            ids.push(p.id);
        }
    }
    let sable = sable_des_circuits(racine)?;
    let mut types = Vec::new();
    for id in ids {
        types.push(match detail.iter().find(|p| p.piece.id == id) {
            Some(p) => type_du_mod(p, &sable),
            None => type_standard(id).with_context(|| format!("piste {cle}"))?,
        });
    }
    Ok(PisteFichier {
        nom: mod_track.name.to_string(),
        cle: cle.to_string(),
        auteur: mod_track.author.to_string(),
        // le circuit a son décor ; sans décor (Coaster, Killer Loop), Godot prend l'été par défaut
        environnement: String::new(),
        types,
        pieces,
        sol: Some(Sol { y: 0.0, frottement: 1.0, marge: strox::piste::MARGE_TRIANGLES }),
    })
}

// ---------------------------------------------------------------- pistes officielles

/// Les pistes officielles de PolyTrack, dans l'ordre du menu : (clé, nom affiché, environnement du fichier).
pub fn pistes_officielles() -> Vec<(String, String, &'static str)> {
    let mut liste = Vec::new();
    for (prefixe, nombre, nom, environnement) in [("summer", 7, "Été", "ete"), ("winter", 5, "Hiver", "hiver"), ("desert", 5, "Désert", "desert")] {
        for i in 1..=nombre {
            liste.push((format!("{prefixe}{i}"), format!("{nom} {i}"), environnement));
        }
    }
    liste
}

/// Convertit une piste officielle (`game/base/tracks/official/<cle>.track`, seul le placement des pièces est lu) en
/// fichier de piste de Godot : toutes les pièces viennent de `goofy-pieces`, le terrain est celui de Godot
/// (`environnement`), sol `y = 0`, pas de montagne.
///
/// `Ok(Err(ids))` : la piste n'est pas convertible, `goofy-pieces` n'a pas encore ces pièces (triées, sans doublon).
pub fn convertir_officielle(racine: &Path, cle: &str) -> Result<std::result::Result<PisteFichier, Vec<u32>>> {
    let (_, nom, environnement) = pistes_officielles().into_iter().find(|(c, _, _)| c == cle).with_context(|| format!("piste officielle inconnue : {cle}"))?;
    enregistrer(racine)?;
    let chemin = racine.join("game/base/tracks/official").join(format!("{cle}.track"));
    let code = fs::read_to_string(&chemin).with_context(|| format!("lecture de {}", chemin.display()))?;
    let info = track::decode_track(code.trim()).with_context(|| format!("décodage de {cle}.track"))?;

    let mut pieces = Vec::new();
    for partie in &info.parts {
        for b in &partie.blocks {
            pieces.push(PieceFichier {
                id: u32::from(partie.id),
                x: b.x as i32 + info.min_x,
                y: b.y as i32 + info.min_y,
                z: b.z as i32 + info.min_z,
                axe: b.dir as u8,
                rotation: b.rotation,
                ordre: b.cp_order.map(u32::from).or(b.start_order),
            });
        }
    }
    let mut ids: Vec<u32> = Vec::new();
    for p in &pieces {
        if !ids.contains(&p.id) {
            ids.push(p.id);
        }
    }
    let mut manquantes: Vec<u32> = ids.iter().copied().filter(|&id| goofy_pieces::piece(id).is_none()).collect();
    if !manquantes.is_empty() {
        manquantes.sort_unstable();
        return Ok(Err(manquantes));
    }
    let types = ids.into_iter().map(type_standard).collect::<Result<Vec<_>>>()?;
    Ok(Ok(PisteFichier {
        nom,
        cle: cle.to_string(),
        auteur: "PolyTrack".to_string(),
        environnement: environnement.to_string(),
        types,
        pieces,
        sol: Some(Sol { y: 0.0, frottement: 1.0, marge: strox::piste::MARGE_TRIANGLES }),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn racine() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn les_maillages_ont_les_sommes_du_jeu() {
        let extra = pieces(&racine()).unwrap();
        // 7 circuits x 4 pièces + 2 routes ouvertes (Monaco, Forest)
        assert_eq!(extra.parts.len(), 30);
        assert_eq!(extra.own_land_ids, [228, 227]);
        let route_spa = extra.parts.iter().find(|p| p.id == 236).unwrap();
        assert!(route_spa.vertices.len() > 100_000);
        assert!(extra.parts.iter().find(|p| p.id == 237).unwrap().start_offset.is_some());
    }
}
