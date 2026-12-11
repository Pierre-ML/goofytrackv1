//! Comparaison des 227 octets de l'état : moteur d'origine (wasm sous polysim) contre `strox-wasm`
//! compilé en natif (le même code Rust que `strox_physics.wasm`, appelé directement).
//!
//! [`BancStrox`] reçoit exactement ce que le worker du jeu (et polysim) envoie au module d'origine :
//! la coque de la voiture, toutes les configurations de pièces (`assets()` de polysim, pièces du mod
//! comprises), puis `createCarModel` avec la montagne, le tampon des pièces et le départ.

use anyhow::Result;
use strox_physics::{Detecteur, Moteur, etat::TAILLE_ETAT};

use crate::{Banc, Commandes, geometrie, scenarios::Scenario};

/// Identifiant de la voiture des deux bancs.
const ID: u32 = 0;

/// `strox-wasm` en natif, initialisé comme le worker initialise le module d'origine.
pub struct BancStrox {
    pub moteur: Moteur,
    tampon: [u8; TAILLE_ETAT],
    /// Tampon des pièces passé à `createCarModel`.
    pub pieces: Vec<u8>,
}

/// Un moteur `strox-wasm` initialisé comme le worker (coque, toutes les pièces connues de polysim).
pub fn moteur_initialise() -> Moteur {
    let a = polysim::data_reader::assets();
    let mut m = Moteur::nouveau();
    m.initialiser_coque(a.car_mass_offset, &a.car_collision_vertices);
    for p in &a.track_parts {
        let d = p.detector.as_ref().map(|d| Detecteur { genre: d.detector_type, centre: d.center, taille: d.size });
        m.ajouter_configuration(p.id, &p.vertices, d, p.start_offset);
    }
    m
}

impl BancStrox {
    pub fn nouveau(code_piste: &str) -> Result<BancStrox> {
        let mut moteur = moteur_initialise();
        let d = geometrie::donnees_creation(code_piste)?;
        moteur.creer_voiture(ID, &d.montagne, d.montagne_decalage, &d.pieces, d.depart_position, d.depart_rotation);
        Ok(BancStrox { moteur, tampon: [0; TAILLE_ETAT], pieces: d.pieces })
    }

    /// Un pas ; renvoie le tampon de 227 octets (la fin garde ce qu'elle contenait, comme dans le jeu).
    pub fn pas(&mut self, c: Commandes) -> &[u8; TAILLE_ETAT] {
        let c = strox::Commandes { haut: c.up, droite: c.right, bas: c.down, gauche: c.left, reset: c.reset };
        self.moteur.mettre_a_jour(ID, c, &mut self.tampon);
        &self.tampon
    }
}

/// Les champs de l'état, décodés depuis les 227 octets (identifiant compris).
#[derive(Clone, Debug, PartialEq)]
pub struct Champs {
    pub frames: u32,
    pub drapeaux: u8,
    pub arrivee: Option<u32>,
    pub prochain: u16,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    /// Plages d'octets `(nom, début, fin)` de chaque champ, pour nommer le premier octet différent.
    pub plages: Vec<(&'static str, usize, usize)>,
    /// Nombre d'octets utiles.
    pub longueur: usize,
    /// Octet des commandes (bits 0 à 4) et des feux stop (bit 5).
    pub commandes: u8,
}

/// Décode le tampon (format : `strox_physics::etat`).
pub fn decoder(o: &[u8]) -> Champs {
    let mut plages = Vec::new();
    let mut n = 0usize;
    let mut champ = |nom: &'static str, taille: usize, n: &mut usize| {
        plages.push((nom, *n, *n + taille));
        *n += taille;
        *n - taille
    };
    let f = |a: usize| f32::from_le_bytes([o[a], o[a + 1], o[a + 2], o[a + 3]]);
    let u24 = |a: usize| u32::from_le_bytes([o[a], o[a + 1], o[a + 2], 0]);
    champ("identifiant", 4, &mut n);
    let a = champ("frames", 3, &mut n);
    let frames = u24(a);
    champ("vitesse", 4, &mut n);
    let a = champ("drapeaux", 1, &mut n);
    let drapeaux = o[a];
    let arrivee = (drapeaux & 2 != 0).then(|| u24(champ("arrivée", 3, &mut n)));
    let a = champ("point de passage", 2, &mut n);
    let prochain = u16::from_le_bytes([o[a], o[a + 1]]);
    let a = champ("position", 12, &mut n);
    let position = [f(a), f(a + 4), f(a + 8)];
    let a = champ("rotation", 16, &mut n);
    let rotation = [f(a), f(a + 4), f(a + 8), f(a + 12)];
    let a = champ("nombre d'impulsions", 1, &mut n);
    let k = (o[a] as usize).min(4);
    champ("impulsions", 4 * k, &mut n);
    let roues = (0..4).filter(|i| drapeaux & (8 << i) != 0).count();
    champ("contacts des roues", 24 * roues, &mut n);
    champ("suspension", 16, &mut n);
    champ("vitesse de suspension", 16, &mut n);
    champ("rotation des roues", 16, &mut n);
    champ("glissement", 16, &mut n);
    champ("braquage", 4, &mut n);
    let a = champ("commandes", 1, &mut n);
    let commandes = o[a];
    Champs { frames, drapeaux, arrivee, prochain, position, rotation, commandes, plages, longueur: n }
}

impl Champs {
    /// Nom du champ qui contient l'octet `i`.
    pub fn champ_de(&self, i: usize) -> &'static str {
        self.plages.iter().find(|(_, a, b)| (*a..*b).contains(&i)).map_or("fin du tampon", |p| p.0)
    }
}

/// Résultat de la comparaison d'une course.
#[derive(Debug, Default)]
pub struct RapportOctets {
    pub pas: u32,
    /// Pas où les 227 octets sont identiques.
    pub pas_identiques: u32,
    /// Premier pas où les octets diffèrent, avec l'octet et le champ.
    pub premier_ecart: Option<(u32, usize, &'static str)>,
    /// Premier pas où la position ou l'orientation (physique) diffèrent au bit près.
    pub premier_ecart_physique: Option<u32>,
    /// Premier pas où la partie « jeu » de l'état (identifiant, compteur, drapeaux de course, arrivée, point de
    /// passage, commandes) diffère alors que la position et l'orientation sont identiques jusque-là : une
    /// erreur de la logique de jeu de `strox-wasm`, pas de la physique.
    pub premier_ecart_jeu: Option<(u32, &'static str)>,
    /// Franchissements (pas, nouvel index) et arrivée (pas, `finishFrames`) des deux moteurs.
    pub passages_origine: Vec<(u32, u16)>,
    pub passages_strox: Vec<(u32, u16)>,
    pub arrivee_origine: Option<(u32, u32)>,
    pub arrivee_strox: Option<(u32, u32)>,
    /// La détection de `strox-wasm` rejouée sur la trajectoire du moteur d'origine : mêmes
    /// franchissements et même arrivée que l'original ?
    pub passages_rejoues: Vec<(u32, u16)>,
    pub arrivee_rejouee: Option<(u32, u32)>,
    /// Écart de position (m) au dernier pas.
    pub ecart_final: f64,
}

impl RapportOctets {
    /// La détection rejouée sur la trajectoire d'origine donne exactement les mêmes événements.
    pub fn detection_concorde(&self) -> bool {
        self.passages_rejoues == self.passages_origine && self.arrivee_rejouee == self.arrivee_origine
    }

    pub fn resume(&self) -> String {
        let ecart = |e: &Option<(u32, usize, &str)>| e.map_or("aucun".to_string(), |(p, o, c)| format!("pas {p} (octet {o}, {c})"));
        let liste = |l: &[(u32, u16)]| l.iter().map(|(p, i)| format!("{i}@{p}")).collect::<Vec<_>>().join(" ");
        let fin = |a: &Option<(u32, u32)>| a.map_or("-".to_string(), |(p, f)| format!("pas {p} ({f})"));
        format!(
            "  octets identiques : {}/{} pas ; premier écart : {} ; premier écart de position/orientation : {} ; \
             premier écart de la partie jeu : {}\n  points de passage origine [{}] strox [{}] rejoués [{}] ; arrivée origine {} strox {} rejouée {} ; \
             détection rejouée : {} ; écart final {:.4} m",
            self.pas_identiques,
            self.pas,
            ecart(&self.premier_ecart),
            self.premier_ecart_physique.map_or("aucun".into(), |p| format!("pas {p}")),
            self.premier_ecart_jeu.map_or("aucun".to_string(), |(p, c)| format!("pas {p} ({c})")),
            liste(&self.passages_origine),
            liste(&self.passages_strox),
            liste(&self.passages_rejoues),
            fin(&self.arrivee_origine),
            fin(&self.arrivee_strox),
            fin(&self.arrivee_rejouee),
            if self.detection_concorde() { "identique" } else { "DIFFÉRENTE" },
            self.ecart_final
        )
    }
}

/// Rejoue `scenario` dans les deux moteurs et compare les 227 octets pas à pas. `pas_max` limite la
/// durée (0 : tout le scénario). S'arrête quelques pas après l'arrivée de l'original.
pub fn comparer(chemin_wasm: &std::path::Path, code_piste: &str, scenario: &Scenario, pas_max: u32) -> Result<RapportOctets> {
    let mut origine = Banc::nouveau(chemin_wasm, code_piste)?;
    let mut strox = BancStrox::nouveau(code_piste)?;
    let mut rejeu = strox.moteur.nouvelle_course(&strox.pieces);
    let duree = if pas_max == 0 { scenario.duree } else { scenario.duree.min(pas_max) };
    let mut r = RapportOctets::default();
    let (mut po, mut ps) = (0u16, 0u16);
    let mut fin_dans: Option<u32> = None;
    for k in 0..duree {
        let c = scenario.commandes_au_pas(k);
        origine.pas(c)?;
        let a: [u8; TAILLE_ETAT] = origine.etat_brut().try_into()?;
        let b = *strox.pas(c);
        let (ca, cb) = (decoder(&a), decoder(&b));
        r.pas += 1;
        let physique_egale = ca.position.map(f32::to_bits) == cb.position.map(f32::to_bits) && ca.rotation.map(f32::to_bits) == cb.rotation.map(f32::to_bits);
        if a == b {
            r.pas_identiques += 1;
        } else {
            let i = (0..TAILLE_ETAT).find(|&i| a[i] != b[i]).unwrap_or(0);
            r.premier_ecart.get_or_insert((k, i, ca.champ_de(i)));
        }
        if !physique_egale {
            r.premier_ecart_physique.get_or_insert(k);
        }
        if r.premier_ecart_physique.is_none() && r.premier_ecart_jeu.is_none() {
            let jeu = [
                ("identifiant", a[..4] == b[..4]),
                ("frames", ca.frames == cb.frames),
                ("drapeaux de course", ca.drapeaux & 7 == cb.drapeaux & 7),
                ("arrivée", ca.arrivee == cb.arrivee),
                ("point de passage", ca.prochain == cb.prochain),
                ("commandes", ca.commandes & 0x1f == cb.commandes & 0x1f),
            ];
            r.premier_ecart_jeu = jeu.iter().find(|(_, egal)| !egal).map(|(nom, _)| (k, *nom));
        }
        if ca.prochain != po {
            po = ca.prochain;
            r.passages_origine.push((k, po));
        }
        if cb.prochain != ps {
            ps = cb.prochain;
            r.passages_strox.push((k, ps));
        }
        if r.arrivee_origine.is_none() {
            r.arrivee_origine = ca.arrivee.map(|f| (k, f));
        }
        if r.arrivee_strox.is_none() {
            r.arrivee_strox = cb.arrivee.map(|f| (k, f));
        }
        // la détection de strox-wasm sur la position et l'orientation publiées par l'original
        let avant = rejeu.prochain;
        rejeu.apres_pas(ca.frames, ca.position, ca.rotation);
        if rejeu.prochain != avant {
            r.passages_rejoues.push((k, rejeu.prochain));
        }
        if r.arrivee_rejouee.is_none() {
            r.arrivee_rejouee = rejeu.arrivee.map(|f| (k, f));
        }
        let d: f64 = (0..3).map(|i| (f64::from(ca.position[i]) - f64::from(cb.position[i])).powi(2)).sum::<f64>().sqrt();
        r.ecart_final = d;
        if ca.arrivee.is_some() && fin_dans.is_none() {
            fin_dans = Some(k + 3);
        }
        if fin_dans == Some(k) {
            break;
        }
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pistes, scenarios};
    use std::path::Path;

    fn wasm() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game/base/goofytrack_physics.wasm")
    }

    /// Piste plate (100 dalles, comme les courses de référence), 3 000 premiers pas de chaque scénario :
    /// les 227 octets sont identiques à chaque pas. Seule exception, `repos` : à l'arrêt, l'aide au
    /// contre-braquage de Strox s'écarte de 1e-9 rad (écart de la physique, connu, voir le README de
    /// `strox`) ; la partie « jeu » de l'état (compteur, drapeaux, points de passage) reste identique.
    #[test]
    fn octets_identiques_sur_la_piste_plate() {
        let p = pistes::plate(100).unwrap();
        for sc in scenarios::tous() {
            let r = comparer(&wasm(), &p.code, &sc, 3000).unwrap();
            println!("{} :\n{}", sc.nom, r.resume());
            if sc.nom == "repos" {
                let (pas, _, champ) = r.premier_ecart.expect("écart connu");
                assert!(pas > 0 && champ == "braquage", "{}", r.resume());
            } else {
                assert_eq!(r.pas_identiques, r.pas, "{} : {}", sc.nom, r.resume());
            }
            assert!(r.detection_concorde() && r.premier_ecart_jeu.is_none(), "{}", r.resume());
        }
    }

    /// Le moteur du jeu (`strox-wasm`) donne exactement la physique de `strox` utilisé seul, avec la
    /// piste de `construire_piste` : l'intégration n'ajoute aucun écart.
    #[test]
    fn meme_physique_que_strox_seul() {
        let p = pistes::plate(100).unwrap();
        let geo = geometrie::geometrie(&p.code).unwrap();
        for sc in scenarios::tous() {
            let mut seul = strox::Simulation::nouvelle(geometrie::construire_piste(&geo), geo.depart_position, geo.depart_rotation);
            let mut jeu = BancStrox::nouveau(&p.code).unwrap();
            for k in 0..2000 {
                let c = sc.commandes_au_pas(k);
                let a = seul.pas(strox::Commandes { haut: c.up, droite: c.right, bas: c.down, gauche: c.left, reset: false });
                jeu.pas(c);
                let b = jeu.moteur.voiture(0).unwrap().simulation().etat();
                let bits = |e: &strox::Etat| {
                    let mut v: Vec<u32> = e.position.iter().chain(&e.rotation).map(|x| x.to_bits()).collect();
                    v.extend([e.vitesse_kmh.to_bits(), e.braquage.to_bits()]);
                    v
                };
                assert_eq!(bits(&a), bits(&b), "{} pas {k}", sc.nom);
            }
        }
    }

    /// `reset` sans point de passage franchi : sans effet, dans les deux moteurs (mêmes octets).
    #[test]
    fn reset_sans_point_de_passage() {
        let p = pistes::plate(100).unwrap();
        let c = |up: bool, reset: bool| Commandes { up, right: false, down: false, left: false, reset };
        let sc = Scenario {
            nom: "reset",
            segments: vec![(0, c(true, false)), (300, c(false, true)), (303, c(true, false)), (700, c(true, true)), (701, c(true, false))],
            duree: 1200,
        };
        let r = comparer(&wasm(), &p.code, &sc, 0).unwrap();
        println!("{}", r.resume());
        assert_eq!(r.pas_identiques, r.pas, "{}", r.resume());
    }
}
