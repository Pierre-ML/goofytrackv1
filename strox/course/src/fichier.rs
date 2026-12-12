// Strox, moteur physique de GoofyTrack.
// Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn), développeur principal.
// Libre d'utilisation et de modification, à condition de citer le développeur principal : voir strox/LICENSE
// (et strox/AUTRES-LICENCES.md pour le code de Bullet et de musl porté ici).

//! Le fichier de piste de Godot (`.piste`) : les types de pièce (maillage de collision, détecteur, décalage de
//! départ, maillage d'affichage) et les pièces posées, de quoi construire la piste de Strox sans le code
//! d'export de PolyTrack ni les pièces d'origine. Voir [`crate::SimulationCourse::depuis_fichier`].
//!
//! # Format (version 3, petit-boutiste)
//!
//! ```text
//! "GTPISTE" (7 octets) · version u16
//! nom, cle, auteur            : chaîne = longueur u16 + UTF-8
//! environnement (version 2)   : chaîne ; "" (le circuit a son décor), "ete", "hiver" ou "desert"
//! nombre de types u32, puis pour chaque type :
//!     id u32 · frottement f32 · marge f32 · drapeaux u8 (1 : détecteur, 2 : décalage de départ)
//!     [détecteur : genre i32, centre 3 x f32, taille 3 x f32]
//!     [décalage de départ : 3 x f32]
//!     affichage : chaîne · nombre de triangles u32 · 9 x f32 par triangle
//!     sable (version 3)           : présence u8, puis [fine, sable, demi : chacun nombre u32 + f64 ; bord : présence u8, puis nombre u32 + f64]
//! nombre de pièces u32, puis pour chaque pièce :
//!     id u32 · x i32 · y i32 · z i32 · axe u8 · rotation u8 · présence de l'ordre u8 · ordre u32
//! sol : présence u8, puis [y f32, frottement f32, marge f32]
//! ```
//!
//! Le sable (version 3) : les tableaux que le jeu donne à `sand_add_part` pour les routes des circuits du mod
//! (bacs à gravier et herbe, `game/mod/apex-sand.js`), des f64 écrits tels quels (leurs 8 octets).
//!
//! Les versions 1 (sans environnement) et 2 (sans sable) sont toujours lues : l'environnement est alors "" et le sable `None`.
//!
//! Il n'y a pas de montagne : elle n'est pas reprise (le terrain autour de la piste est celui de Godot).
//!
//! # Compléments au contrat
//!
//! - `ordre` d'une pièce vaut, selon son type : l'ordre du point de passage (`cp_order`) si le type a un
//!   détecteur ; l'ordre de départ (`start_order`) si le type a un décalage de départ. La pose de départ de la
//!   voiture est celle du départ de plus grand ordre (le dernier à égalité), comme dans le jeu.
//! - La marge du sol n'est pas réglable dans Strox (0,01, fixée par `Piste::ajouter_sol`) : elle est écrite
//!   pour mémoire et `depuis_fichier` ne s'en sert pas.
//! - Les types et pièces dont l'identifiant dépasse 255 sont ignorés par `depuis_fichier` (le moteur numérote
//!   ses types sur un octet).

use std::collections::HashMap;

use strox::{MaillagePiece, Piste, Reglages, Simulation, Vec3};

use crate::{Course, Detecteur, DetecteurPose, ORIENTATIONS, PiecePosee, SimulationCourse, TAILLE_TUILE};

/// Début de tout fichier de piste.
pub const MAGIE: &[u8; 7] = b"GTPISTE";
/// Version du format écrite par [`ecrire`] et lue par [`lire`].
pub const VERSION: u16 = 3;

/// Un type de pièce : sa géométrie de collision et ce qui en fait un départ, un point de passage ou une arrivée.
#[derive(Clone, Debug, PartialEq)]
pub struct TypePiece {
    pub id: u32,
    /// Triangles de collision dans le repère de la pièce.
    pub triangles: Vec<[[f32; 3]; 3]>,
    pub frottement: f32,
    /// Marge de collision du maillage (0,01 pour les pièces).
    pub marge: f32,
    pub detecteur: Option<Detecteur>,
    /// Décalage de départ : où la voiture apparaît, dans le repère de la pièce.
    pub depart: Option<[f32; 3]>,
    /// Maillage d'affichage, relatif à `res://assets/` (ex. `circuits/spa/spa.glb#SpaRoad`).
    pub affichage: String,
    /// Le sable de la route (circuits du mod qui ont des bacs à gravier ou de l'herbe) : `None` pour les autres.
    pub sable: Option<DonneesSable>,
}

/// Les tableaux que le jeu donne à `sand_add_part` (`game/mod/apex-sand.js`, `crates/goofy-logic/src/sand.rs`)
/// pour une route de circuit : dans le repère du circuit (mètres, ligne de départ à l'origine).
#[derive(Clone, Debug, PartialEq)]
pub struct DonneesSable {
    /// `x, z, hauteur` de chaque point de la ligne fine, à la suite (3 par point).
    pub fine: Vec<f64>,
    /// `indice, gauche, droite` de chaque bac, à la suite (`[[indice, gauche, droite], ...]` aplati).
    pub sable: Vec<f64>,
    /// `gauche, droite` : demi-largeurs de la route à chaque point (2 par point).
    pub demi: Vec<f64>,
    /// `gauche, droite` : faces des barrières à chaque point (2 par point), s'il y en a.
    pub bord: Option<Vec<f64>>,
}

/// Une pièce posée : tuile (déjà décalée du minimum de la piste), orientation et ordre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceFichier {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// Axe (0 à 5) de la table [`ORIENTATIONS`].
    pub axe: u8,
    /// Rotation (0 à 3) de la table [`ORIENTATIONS`].
    pub rotation: u8,
    /// Ordre du point de passage ou du départ (voir le module).
    pub ordre: Option<u32>,
}

/// Le plan horizontal infini sous la piste.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sol {
    pub y: f32,
    pub frottement: f32,
    pub marge: f32,
}

/// Une piste complète.
#[derive(Clone, Debug, PartialEq)]
pub struct PisteFichier {
    pub nom: String,
    pub cle: String,
    pub auteur: String,
    /// Terrain à construire autour de la piste : "" pour un circuit qui a son propre décor, sinon "ete", "hiver"
    /// ou "desert" (pistes officielles).
    pub environnement: String,
    pub types: Vec<TypePiece>,
    /// Dans l'ordre d'ajout au monde de Strox.
    pub pieces: Vec<PieceFichier>,
    pub sol: Option<Sol>,
}

// ---------------------------------------------------------------- écriture

fn chaine(sortie: &mut Vec<u8>, s: &str) {
    // 65 535 octets au plus (les noms et chemins sont courts) : on tronque proprement sur une frontière de caractère
    let mut n = s.len().min(usize::from(u16::MAX));
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    sortie.extend_from_slice(&(n as u16).to_le_bytes());
    sortie.extend_from_slice(&s.as_bytes()[..n]);
}

fn flottants(sortie: &mut Vec<u8>, valeurs: &[f32]) {
    for v in valeurs {
        sortie.extend_from_slice(&v.to_le_bytes());
    }
}

/// Un tableau de f64 : nombre u32, puis les valeurs (leurs bits).
fn doubles(sortie: &mut Vec<u8>, valeurs: &[f64]) {
    sortie.extend_from_slice(&(valeurs.len() as u32).to_le_bytes());
    for v in valeurs {
        sortie.extend_from_slice(&v.to_le_bytes());
    }
}

/// Le fichier de `piste`, au format décrit dans le module.
pub fn ecrire(piste: &PisteFichier) -> Vec<u8> {
    ecrire_en(piste, VERSION)
}

/// Le fichier de `piste` dans une version du format (1 à [`VERSION`]) : ce que la version n'a pas est omis.
fn ecrire_en(piste: &PisteFichier, version: u16) -> Vec<u8> {
    let triangles: usize = piste.types.iter().map(|t| t.triangles.len()).sum();
    let mut o = Vec::with_capacity(64 + triangles * 36 + piste.pieces.len() * 23);
    o.extend_from_slice(MAGIE);
    o.extend_from_slice(&version.to_le_bytes());
    chaine(&mut o, &piste.nom);
    chaine(&mut o, &piste.cle);
    chaine(&mut o, &piste.auteur);
    if version >= 2 {
        chaine(&mut o, &piste.environnement);
    }
    o.extend_from_slice(&(piste.types.len() as u32).to_le_bytes());
    for t in &piste.types {
        o.extend_from_slice(&t.id.to_le_bytes());
        flottants(&mut o, &[t.frottement, t.marge]);
        o.push(u8::from(t.detecteur.is_some()) | u8::from(t.depart.is_some()) << 1);
        if let Some(d) = &t.detecteur {
            o.extend_from_slice(&d.genre.to_le_bytes());
            flottants(&mut o, &d.centre);
            flottants(&mut o, &d.taille);
        }
        if let Some(d) = &t.depart {
            flottants(&mut o, d);
        }
        chaine(&mut o, &t.affichage);
        o.extend_from_slice(&(t.triangles.len() as u32).to_le_bytes());
        for tri in &t.triangles {
            for s in tri {
                flottants(&mut o, s);
            }
        }
        if version < 3 {
            continue;
        }
        match &t.sable {
            Some(s) => {
                o.push(1);
                doubles(&mut o, &s.fine);
                doubles(&mut o, &s.sable);
                doubles(&mut o, &s.demi);
                match &s.bord {
                    Some(b) => {
                        o.push(1);
                        doubles(&mut o, b);
                    }
                    None => o.push(0),
                }
            }
            None => o.push(0),
        }
    }
    o.extend_from_slice(&(piste.pieces.len() as u32).to_le_bytes());
    for p in &piste.pieces {
        o.extend_from_slice(&p.id.to_le_bytes());
        for v in [p.x, p.y, p.z] {
            o.extend_from_slice(&v.to_le_bytes());
        }
        o.extend_from_slice(&[p.axe, p.rotation, u8::from(p.ordre.is_some())]);
        o.extend_from_slice(&p.ordre.unwrap_or(0).to_le_bytes());
    }
    match &piste.sol {
        Some(s) => {
            o.push(1);
            flottants(&mut o, &[s.y, s.frottement, s.marge]);
        }
        None => o.push(0),
    }
    o
}

// ---------------------------------------------------------------- lecture

struct Lecteur<'a> {
    octets: &'a [u8],
    au: usize,
}

impl<'a> Lecteur<'a> {
    fn prendre(&mut self, n: usize) -> Result<&'a [u8], String> {
        let fin = self.au.checked_add(n).filter(|&f| f <= self.octets.len());
        let Some(fin) = fin else {
            return Err(format!("fichier de piste tronqué (octet {}, {n} attendus)", self.au));
        };
        let morceau = &self.octets[self.au..fin];
        self.au = fin;
        Ok(morceau)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.prendre(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.prendre(2)?.try_into().unwrap()))
    }

    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.prendre(4)?.try_into().unwrap()))
    }

    fn i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.prendre(4)?.try_into().unwrap()))
    }

    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_le_bytes(self.prendre(4)?.try_into().unwrap()))
    }

    fn f64(&mut self) -> Result<f64, String> {
        Ok(f64::from_le_bytes(self.prendre(8)?.try_into().unwrap()))
    }

    fn doubles(&mut self) -> Result<Vec<f64>, String> {
        let n = self.nombre(8)?;
        (0..n).map(|_| self.f64()).collect()
    }

    fn vec3(&mut self) -> Result<[f32; 3], String> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }

    fn chaine(&mut self) -> Result<String, String> {
        let n = usize::from(self.u16()?);
        String::from_utf8(self.prendre(n)?.to_vec()).map_err(|_| "chaîne UTF-8 invalide dans le fichier de piste".to_string())
    }

    /// Un nombre d'éléments de `taille` octets au moins : refusé s'il ne peut pas tenir dans la suite du fichier.
    fn nombre(&mut self, taille: usize) -> Result<usize, String> {
        let n = self.u32()? as usize;
        if n.checked_mul(taille).is_none_or(|t| t > self.octets.len() - self.au) {
            return Err(format!("fichier de piste incohérent : {n} éléments annoncés, la fin du fichier est trop proche"));
        }
        Ok(n)
    }
}

/// Le sable d'un type de pièce (version 3).
fn lire_sable(r: &mut Lecteur, id: u32) -> Result<Option<DonneesSable>, String> {
    match r.u8()? {
        0 => Ok(None),
        1 => {
            let (fine, sable, demi) = (r.doubles()?, r.doubles()?, r.doubles()?);
            let bord = match r.u8()? {
                0 => None,
                1 => Some(r.doubles()?),
                n => return Err(format!("type de pièce {id} : présence {n} du bord de sable inconnue")),
            };
            Ok(Some(DonneesSable { fine, sable, demi, bord }))
        }
        n => Err(format!("type de pièce {id} : présence {n} du sable inconnue")),
    }
}

/// Lit un fichier de piste. Les erreurs (magie, version, fichier tronqué) sont décrites en français.
pub fn lire(octets: &[u8]) -> Result<PisteFichier, String> {
    let mut r = Lecteur { octets, au: 0 };
    if r.prendre(MAGIE.len()).map_err(|_| "ce n'est pas un fichier de piste (trop court)".to_string())? != MAGIE {
        return Err("ce n'est pas un fichier de piste (en-tête GTPISTE absent)".into());
    }
    let version = r.u16()?;
    if !(1..=VERSION).contains(&version) {
        return Err(format!("version {version} du fichier de piste non prise en charge (attendue : {VERSION})"));
    }
    let (nom, cle, auteur) = (r.chaine()?, r.chaine()?, r.chaine()?);
    let environnement = if version >= 2 { r.chaine()? } else { String::new() };
    let mut types = Vec::new();
    for _ in 0..r.nombre(19)? {
        let id = r.u32()?;
        let (frottement, marge) = (r.f32()?, r.f32()?);
        let drapeaux = r.u8()?;
        if drapeaux & !3 != 0 {
            return Err(format!("type de pièce {id} : drapeaux {drapeaux} inconnus"));
        }
        let detecteur = if drapeaux & 1 != 0 { Some(Detecteur { genre: r.i32()?, centre: r.vec3()?, taille: r.vec3()? }) } else { None };
        let depart = if drapeaux & 2 != 0 { Some(r.vec3()?) } else { None };
        let affichage = r.chaine()?;
        let mut triangles = Vec::new();
        for _ in 0..r.nombre(36)? {
            triangles.push([r.vec3()?, r.vec3()?, r.vec3()?]);
        }
        let sable = if version >= 3 { lire_sable(&mut r, id)? } else { None };
        types.push(TypePiece { id, triangles, frottement, marge, detecteur, depart, affichage, sable });
    }
    let mut pieces = Vec::new();
    for _ in 0..r.nombre(23)? {
        let id = r.u32()?;
        let (x, y, z) = (r.i32()?, r.i32()?, r.i32()?);
        let (axe, rotation, a_ordre) = (r.u8()?, r.u8()?, r.u8()?);
        let ordre = r.u32()?;
        pieces.push(PieceFichier { id, x, y, z, axe, rotation, ordre: (a_ordre != 0).then_some(ordre) });
    }
    let sol = match r.u8()? {
        0 => None,
        1 => Some(Sol { y: r.f32()?, frottement: r.f32()?, marge: r.f32()? }),
        n => return Err(format!("sol : présence {n} inconnue")),
    };
    if r.au != octets.len() {
        return Err(format!("fichier de piste : {} octets en trop à la fin", octets.len() - r.au));
    }
    Ok(PisteFichier { nom, cle, auteur, environnement, types, pieces, sol })
}

// ---------------------------------------------------------------- construction

/// Pose de départ de la voiture (centre de masse et orientation), calculée comme le jeu : orientation de la
/// pièce de départ composée avec un demi-tour autour de y (calcul en double, `sin π` de JS), décalage tourné
/// puis ajouté à la tuile × 5 m. À défaut de départ : (0 ; 0,35 ; 0) et le demi-tour seul.
fn pose_de_depart(piste: &PisteFichier, types: &HashMap<u32, &TypePiece>) -> (Vec3, [f32; 4]) {
    const SIN_PI: f64 = 1.224_646_799_147_353_2e-16;
    let mut meilleur: Option<(u32, &PieceFichier, [f32; 3])> = None;
    for p in &piste.pieces {
        let Some(decalage) = types.get(&p.id).and_then(|t| t.depart) else { continue };
        let ordre = p.ordre.unwrap_or(0);
        // `>=` : à égalité, le dernier gagne
        if meilleur.is_none_or(|(o, _, _)| ordre >= o) {
            meilleur = Some((ordre, p, decalage));
        }
    }
    let y_demi_tour = [0.0, 1.0, 0.0, SIN_PI];
    let Some((_, p, decalage)) = meilleur else {
        return ([0.0, 0.35, 0.0], y_demi_tour.map(|v| v as f32));
    };
    let q = ORIENTATIONS.get(usize::from(p.axe)).and_then(|a| a.get(usize::from(p.rotation))).copied().unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let q = multiplier(q, y_demi_tour);
    let d = appliquer(decalage.map(f64::from), q);
    let t = TAILLE_TUILE;
    let position = [(f64::from(p.x) * t + d[0]) as f32, (f64::from(p.y) * t + d[1]) as f32, (f64::from(p.z) * t + d[2]) as f32];
    (position, q.map(|v| v as f32))
}

/// `Quaternion.multiplyQuaternions` de Three.js, dans le même ordre d'opérations.
fn multiplier(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let [x, y, z, w] = a;
    let [bx, by, bz, bw] = b;
    [x * bw + w * bx + y * bz - z * by, y * bw + w * by + z * bx - x * bz, z * bw + w * bz + x * by - y * bx, w * bw - x * bx - y * by - z * bz]
}

/// `Vector3.applyQuaternion` de Three.js, dans le même ordre d'opérations.
fn appliquer(v: [f64; 3], q: [f64; 4]) -> [f64; 3] {
    let [x, y, z] = v;
    let [qx, qy, qz, qw] = q;
    let tx = 2.0 * (qy * z - qz * y);
    let ty = 2.0 * (qz * x - qx * z);
    let tz = 2.0 * (qx * y - qy * x);
    [x + qw * tx + qy * tz - qz * ty, y + qw * ty + qz * tx - qx * tz, z + qw * tz + qx * ty - qy * tx]
}

impl SimulationCourse {
    /// Une voiture sur la piste d'un fichier de Godot, avec les réglages par défaut de Strox.
    ///
    /// Même construction que [`crate::Catalogue::piste`] : une pièce = un objet de collision (maillage du
    /// type, partagé, posé à tuile × 5 m avec l'une des 24 orientations, frottement et marge du type), dans
    /// l'ordre du fichier, puis le sol s'il y en a un ; pas de montagne. Les pièces d'un type inconnu sont
    /// sautées. La voiture est posée sur le départ de plus grand ordre (calcul de `pose_de_depart`).
    pub fn depuis_fichier(piste: &PisteFichier) -> SimulationCourse {
        let types: HashMap<u32, &TypePiece> = piste.types.iter().filter(|t| u8::try_from(t.id).is_ok()).map(|t| (t.id, t)).collect();
        let mut maillages: HashMap<u32, MaillagePiece> = HashMap::new();
        let mut monde = Piste::nouvelle();
        let mut detecteurs = Vec::new();
        for p in &piste.pieces {
            let Some(type_) = types.get(&p.id) else { continue };
            let posee = PiecePosee {
                id: p.id as u8,
                tuile: [p.x, p.y, p.z],
                rotation: p.rotation,
                axe: p.axe,
                // l'ordre d'un départ n'est pas un ordre de point de passage
                ordre: if type_.depart.is_some() { -1 } else { p.ordre.map_or(-1, |o| o as i32) },
            };
            let maillage = maillages.entry(p.id).or_insert_with(|| MaillagePiece::nouveau(&type_.triangles));
            monde.ajouter_maillage(maillage, posee.position(), posee.orientation(), type_.frottement, type_.marge);
            if let Some(d) = &type_.detecteur {
                detecteurs.push(DetecteurPose::nouveau(d, posee.ordre, posee.position(), posee.orientation()));
            }
        }
        if let Some(s) = &piste.sol {
            monde.ajouter_sol(s.y, s.frottement);
        }
        let (position, rotation) = pose_de_depart(piste, &types);
        let sim = Simulation::avec_reglages(monde, position, rotation, Reglages::default());
        SimulationCourse { sim, frames: 0, course: Course::nouvelle(detecteurs), reset_precedent: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strox::Commandes;

    /// Des valeurs qui trahissent un arrondi ou un changement de signe du zéro.
    fn sable_exemple() -> DonneesSable {
        DonneesSable {
            fine: vec![0.0, -0.0, 0.1 + 0.2, 1e-300, -12.345_678_901_234_567, f64::MAX, 5.0, 6.0, 7.5],
            sable: vec![3.0, 1.5, 2.25, 8.0, -0.5, 4.0],
            demi: vec![7.5, 7.5, 9.0, 9.0, 1.0 / 3.0, 2.0 / 3.0],
            bord: Some(vec![8.0, 8.5, 9.0, 9.5, 10.0, 10.5]),
        }
    }

    fn exemple() -> PisteFichier {
        let dalle = vec![[[-10.0, 0.21, -10.0], [10.0, 0.21, 10.0], [10.0, 0.21, -10.0]], [[-10.0, 0.21, -10.0], [-10.0, 0.21, 10.0], [10.0, 0.21, 10.0]]];
        PisteFichier {
            nom: "Essai é".into(),
            cle: "essai".into(),
            auteur: "moi".into(),
            environnement: "hiver".into(),
            types: vec![
                TypePiece { id: 233, triangles: dalle.clone(), frottement: 1.0, marge: 0.01, detecteur: None, depart: Some([0.0, 0.35, 0.0]), affichage: "circuits/essai/essai.glb#EssaiStart".into(), sable: Some(sable_exemple()) },
                TypePiece {
                    id: 234,
                    triangles: dalle.clone(),
                    frottement: 1.0,
                    marge: 0.01,
                    detecteur: Some(Detecteur { genre: 0, centre: [0.0, 3.5, 0.0], taille: [20.0, 7.0, 1.0] }),
                    depart: None,
                    affichage: String::new(),
                    sable: None,
                },
            ],
            pieces: vec![
                PieceFichier { id: 233, x: 0, y: 0, z: 0, axe: 0, rotation: 0, ordre: Some(0) },
                PieceFichier { id: 234, x: 0, y: 0, z: -8, axe: 0, rotation: 2, ordre: Some(0) },
                PieceFichier { id: 234, x: -4, y: 1, z: 3, axe: 5, rotation: 3, ordre: None },
            ],
            sol: Some(Sol { y: 0.0, frottement: 1.0, marge: 0.01 }),
        }
    }

    #[test]
    fn aller_retour() {
        let p = exemple();
        let octets = ecrire(&p);
        assert_eq!(&octets[..7], b"GTPISTE");
        assert_eq!(lire(&octets).unwrap(), p);
        let sans_sol = PisteFichier { sol: None, ..p };
        assert_eq!(lire(&ecrire(&sans_sol)).unwrap(), sans_sol);
    }

    /// Les mêmes tableaux, bit à bit (`==` confond 0 et -0).
    fn memes_bits(a: &[f64], b: &[f64]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
    }

    #[test]
    fn sable_aller_retour_bit_a_bit() {
        let p = exemple();
        let lu = lire(&ecrire(&p)).unwrap();
        let (a, b) = (p.types[0].sable.as_ref().unwrap(), lu.types[0].sable.as_ref().unwrap());
        assert!(memes_bits(&a.fine, &b.fine) && memes_bits(&a.sable, &b.sable) && memes_bits(&a.demi, &b.demi));
        assert!(memes_bits(a.bord.as_ref().unwrap(), b.bord.as_ref().unwrap()));
        assert!(lu.types[1].sable.is_none());
        // sans barrières, et avec des tableaux vides
        let mut sans_bord = p.clone();
        sans_bord.types[0].sable = Some(DonneesSable { bord: None, ..sable_exemple() });
        assert_eq!(lire(&ecrire(&sans_bord)).unwrap(), sans_bord);
        sans_bord.types[0].sable = Some(DonneesSable { fine: vec![], sable: vec![], demi: vec![], bord: Some(vec![]) });
        assert_eq!(lire(&ecrire(&sans_bord)).unwrap(), sans_bord);
    }

    #[test]
    fn lit_la_version_1() {
        // une version 1 : ni environnement ni sable
        let mut p = exemple();
        p.environnement = String::new();
        p.types[0].sable = None;
        let octets = ecrire_en(&p, 1);
        assert_eq!(&octets[7..9], &[1, 0]);
        assert_eq!(lire(&octets).unwrap(), p);
    }

    #[test]
    fn lit_la_version_2() {
        // une version 2 : l'environnement, pas de sable (celui du type est omis)
        let p = exemple();
        let octets = ecrire_en(&p, 2);
        assert_eq!(&octets[7..9], &[2, 0]);
        let mut sans_sable = p.clone();
        sans_sable.types[0].sable = None;
        assert_eq!(lire(&octets).unwrap(), sans_sable);
    }

    #[test]
    fn refuse_les_fichiers_abimes() {
        let octets = ecrire(&exemple());
        assert!(lire(b"").is_err());
        assert!(lire(b"AUTRECHOSE").unwrap_err().contains("GTPISTE"));
        let mut v2 = octets.clone();
        v2[7] = VERSION as u8 + 1;
        assert!(lire(&v2).unwrap_err().contains("version"));
        for n in [8, 20, octets.len() / 2, octets.len() - 1] {
            assert!(lire(&octets[..n]).is_err(), "tronqué à {n}");
        }
        let mut trop = octets.clone();
        trop.push(0);
        assert!(lire(&trop).is_err());
    }

    #[test]
    fn construit_et_roule() {
        let mut v = SimulationCourse::depuis_fichier(&exemple());
        // départ : tuile (0, 0, 0) + décalage (0 ; 0,35 ; 0), orientation = demi-tour autour de y
        v.pas(Commandes { haut: true, ..Default::default() });
        let e = v.etat();
        assert!((e.position[1] - 0.35).abs() < 0.2, "{:?}", e.position);
        assert_eq!(v.course().detecteurs.len(), 2);
        // sans ordre dans le fichier, l'ordre du point de passage est -1
        assert_eq!(v.course().detecteurs[0].ordre, 0);
        assert_eq!(v.course().detecteurs[1].ordre, -1);
    }
}
