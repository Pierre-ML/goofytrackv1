//! Scénarios d'entrées déterministes : une liste de (pas de début, commandes) et une durée en pas.
//! Les commandes d'un segment restent appliquées jusqu'au segment suivant. 1 pas = 1 ms.

use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::{Commandes, pistes::Piste};

pub struct Scenario {
    pub nom: &'static str,
    /// Segments triés par pas de début ; le premier commence au pas 0.
    pub segments: Vec<(u32, Commandes)>,
    /// Durée totale en pas.
    pub duree: u32,
}

impl Scenario {
    /// Commandes à appliquer au pas `k` (le pas 0 est le premier appel du moteur).
    pub fn commandes_au_pas(&self, k: u32) -> Commandes {
        self.segments
            .iter()
            .rev()
            .find(|(debut, _)| *debut <= k)
            .map(|(_, c)| *c)
            .unwrap_or_default()
    }
}

fn c(up: bool, right: bool, down: bool, left: bool) -> Commandes {
    Commandes { up, right, down, left, reset: false }
}

const RIEN: fn() -> Commandes = || c(false, false, false, false);
const UP: fn() -> Commandes = || c(true, false, false, false);

fn sc(nom: &'static str, segments: Vec<(u32, Commandes)>, duree_ms: u32) -> Scenario {
    Scenario { nom, segments, duree: duree_ms }
}

/// Noms de tous les scénarios, dans l'ordre d'exécution.
pub fn noms() -> Vec<&'static str> {
    tous().iter().map(|s| s.nom).collect()
}

pub fn tous() -> Vec<Scenario> {
    let mut slalom = Vec::new();
    for i in 0..(12_000 / 700 + 1) {
        let gauche = i % 2 == 0;
        slalom.push((i * 700, c(true, !gauche, false, gauche)));
    }
    let mut pulse = Vec::new();
    for i in 0..(10_000 / 40) {
        pulse.push((i * 40, UP()));
        pulse.push((i * 40 + 20, RIEN()));
    }
    vec![
        sc("repos", vec![(0, RIEN())], 5_000),
        sc("acceleration", vec![(0, UP())], 15_000),
        sc("freinage", vec![(0, UP()), (6_000, c(false, false, true, false))], 12_000),
        sc("marche_arriere", vec![(0, c(false, false, true, false))], 8_000),
        sc("roue_libre", vec![(0, UP()), (6_000, RIEN())], 14_000),
        sc("virage_gauche", vec![(0, UP()), (4_000, c(true, false, false, true))], 12_000),
        sc("virage_droite", vec![(0, UP()), (4_000, c(true, true, false, false))], 12_000),
        sc(
            "braquage_arret",
            vec![(0, c(false, false, false, true)), (2_000, c(false, true, false, false)), (4_000, RIEN())],
            5_000,
        ),
        sc("slalom", slalom, 12_000),
        sc("freinage_en_virage", vec![(0, UP()), (5_000, c(false, false, true, true))], 9_000),
        sc("pulse", pulse, 10_000),
    ]
}

// ───────────────────────── Scénario « pilote » ─────────────────────────
//
// Les commandes d'un tour conduit par `pilote` sont enregistrées dans `courses/<piste>/pilote.cmd` : des lignes
// `pas,up,right,down,left,reset` (une par changement de commande, 0/1) et un en-tête `# duree=<pas>`. Le scénario
// `pilote` les rejoue ensuite en boucle ouverte : mêmes commandes pas à pas dans les deux moteurs.

/// Durée maximale par défaut d'un tour du pilote, en secondes.
pub const DUREE_PILOTE_DEFAUT: f64 = 400.0;

/// Écrit un scénario au format `pilote.cmd`.
pub fn ecrire_cmd(chemin: &Path, sc: &Scenario, resume: &str) -> Result<()> {
    let mut s = format!("# {resume}\n# duree={}\n", sc.duree);
    for (pas, c) in &sc.segments {
        s.push_str(&format!("{pas},{},{},{},{},{}\n", c.up as u8, c.right as u8, c.down as u8, c.left as u8, c.reset as u8));
    }
    std::fs::write(chemin, s).with_context(|| format!("écriture de {}", chemin.display()))
}

/// Lit un fichier `pilote.cmd`.
pub fn lire_cmd(chemin: &Path) -> Result<Scenario> {
    let texte = std::fs::read_to_string(chemin).with_context(|| format!("lecture de {}", chemin.display()))?;
    let (mut segments, mut duree) = (Vec::new(), None);
    for (n, ligne) in texte.lines().enumerate() {
        let ligne = ligne.trim();
        if let Some(d) = ligne.strip_prefix("# duree=") {
            duree = Some(d.trim().parse::<u32>().with_context(|| format!("{}:{} : durée", chemin.display(), n + 1))?);
            continue;
        }
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let v: Vec<u32> = ligne
            .split(',')
            .map(|x| x.trim().parse())
            .collect::<std::result::Result<_, _>>()
            .with_context(|| format!("{}:{} : entiers attendus", chemin.display(), n + 1))?;
        if v.len() != 6 {
            bail!("{}:{} : 6 champs attendus (pas,up,right,down,left,reset)", chemin.display(), n + 1);
        }
        segments.push((v[0], Commandes { up: v[1] != 0, right: v[2] != 0, down: v[3] != 0, left: v[4] != 0, reset: v[5] != 0 }));
    }
    if segments.first().is_none_or(|(p, _)| *p != 0) {
        bail!("{} : le premier segment doit commencer au pas 0", chemin.display());
    }
    let duree = duree.with_context(|| format!("{} : ligne « # duree=… » manquante", chemin.display()))?;
    Ok(sc("pilote", segments, duree))
}

/// Le scénario `pilote` d'une piste : lu dans `<sortie>/<piste>/pilote.cmd`, ou généré (moteur d'origine
/// conduit par `pilote::conduire`) si le fichier manque ou si `regenerer`.
pub fn pilote(piste: &Piste, wasm: &Path, sortie: &Path, regenerer: bool, duree_max_s: f64) -> Result<Scenario> {
    let dossier = sortie.join(&piste.nom);
    let chemin = dossier.join("pilote.cmd");
    if !regenerer && chemin.is_file() {
        return lire_cmd(&chemin);
    }
    println!("Pilote automatique sur {} : conduite du moteur d'origine (jusqu'à {duree_max_s} s)…", piste.nom);
    let r = crate::pilote::conduire(wasm, &piste.code, duree_max_s)?;
    println!("  {}", r.resume());
    let mut segments: Vec<(u32, Commandes)> = Vec::new();
    for (k, c) in r.commandes.iter().enumerate() {
        if segments.last().is_none_or(|(_, p)| p != c) {
            segments.push((k as u32, *c));
        }
    }
    if segments.is_empty() {
        bail!("le pilote n'a joué aucun pas");
    }
    let s = sc("pilote", segments, r.commandes.len() as u32);
    std::fs::create_dir_all(&dossier)?;
    ecrire_cmd(&chemin, &s, &r.resume())?;
    Ok(s)
}

/// Scénarios choisis par `--scenario` : un nom, `pilote`, ou `tous` (les scénarios fixes, plus `pilote` sauf sur
/// la piste plate, qui n'a ni circuit ni arrivée à viser).
pub fn selection(nom: &str, piste: &Piste, wasm: &Path, sortie: &Path, regenerer: bool, duree_max_s: f64) -> Result<Vec<Scenario>> {
    let mut fixes = tous();
    match nom {
        "tous" => {
            if piste.nom != "plate" {
                fixes.push(pilote(piste, wasm, sortie, regenerer, duree_max_s)?);
            }
            Ok(fixes)
        }
        "pilote" => Ok(vec![pilote(piste, wasm, sortie, regenerer, duree_max_s)?]),
        _ => {
            fixes.retain(|s| s.nom == nom);
            if fixes.is_empty() {
                bail!("scénario inconnu : {nom} (disponibles : {}, pilote)", noms().join(", "));
            }
            Ok(fixes)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_aller_retour() {
        let dossier = std::env::temp_dir().join("goofy-physics-ref-test-cmd");
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join("pilote.cmd");
        let s = sc(
            "pilote",
            vec![(0, UP()), (250, c(true, true, false, false)), (900, c(false, false, true, true)), (1200, RIEN())],
            2000,
        );
        ecrire_cmd(&chemin, &s, "essai").unwrap();
        let l = lire_cmd(&chemin).unwrap();
        assert_eq!((l.nom, l.duree, &l.segments), ("pilote", 2000, &s.segments));
        for k in [0, 249, 250, 899, 900, 1199, 1200, 1999] {
            assert_eq!(l.commandes_au_pas(k), s.commandes_au_pas(k));
        }
        std::fs::remove_file(&chemin).unwrap();
    }

    #[test]
    fn cmd_refuse_un_fichier_sans_duree() {
        let dossier = std::env::temp_dir().join("goofy-physics-ref-test-cmd2");
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join("pilote.cmd");
        std::fs::write(&chemin, "0,1,0,0,0,0\n").unwrap();
        assert!(lire_cmd(&chemin).is_err());
        std::fs::remove_file(&chemin).unwrap();
    }
}
