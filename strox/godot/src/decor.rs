//! Les décors générés par `goofy-logic` (la ville de Monaco, les villes tirées des cartes OSM, Forest Speedway), rendus
//! affichables dans Godot : la géométrie reste calculée en Rust (celle du jeu, au bit près), Godot ne fait que l'afficher.
//!
//! - `encodage` : le JSON du circuit mis à plat comme le font `apex-monaco.js` et `apex-town.js` (sans Godot) ;
//! - `construire` : le décor d'un circuit, en tableaux de sommets prêts pour un `ArrayMesh` (sans Godot, testé en natif) ;
//! - `DecorCircuit` : la classe Godot qui emballe le tout.
//!
//! goofy-logic rend deux maillages par circuit, des triangles à plat avec une couleur linéaire par sommet : « sol »
//! (le terrain : relief, rues, eau, parcs) et « decor » (tout ce qui est posé dessus : bâtiments, arbres, tribunes,
//! yachts…). Il n'y a pas de matériaux par nom dans le jeu : les couleurs sont dans les sommets, et le jeu les affiche
//! avec un seul matériau (couleurs de sommets, réception d'ombre ; seul « decor » en projette).
//!
//! Le repère est celui du jeu (mètres, y vers le haut, main droite) : le même que celui de Godot. Seul le sens des
//! triangles change : three.js tourne à l'envers (face avant dans le sens inverse des aiguilles d'une montre), Godot dans
//! le sens des aiguilles d'une montre ; les sommets 2 et 3 de chaque triangle sont donc échangés.
//!
//! Hors de ce module : les montagnes, forêts et rochers d'`apex-scenery.js` (voir le README).

pub mod encodage;

use godot::classes::ArrayMesh;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::prelude::*;
use serde_json::Value;

/// Les tableaux d'un maillage, trois nombres par sommet, des triangles à plat (neuf nombres par triangle).
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Maillage {
    pub positions: Vec<f32>,
    pub normales: Vec<f32>,
    pub couleurs: Vec<f32>,
}

impl Maillage {
    /// Les tableaux de goofy-logic, avec le sens des triangles de Godot (sommets 2 et 3 échangés).
    fn depuis(positions: &[f32], normales: &[f32], couleurs: &[f32]) -> Maillage {
        let echange = |t: &[f32]| -> Vec<f32> {
            let mut s = t.to_vec();
            for triangle in s.chunks_exact_mut(9) {
                for k in 0..3 {
                    triangle.swap(3 + k, 6 + k);
                }
            }
            s
        };
        Maillage { positions: echange(positions), normales: echange(normales), couleurs: echange(couleurs) }
    }

    pub fn triangles(&self) -> usize {
        self.positions.len() / 9
    }
}

/// Un décor construit : les deux maillages et ce qui a été dessiné (nom, nombre).
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Decor {
    pub sol: Maillage,
    pub objets: Maillage,
    pub stats: Vec<(&'static str, f64)>,
}

/// Les circuits dont le décor est généré par goofy-logic : `monaco` (apex-monaco.js) et les villes de apex-town.js.
pub const CIRCUITS: [&str; 6] = ["monaco", "spa", "montbeliard", "strasbourg", "dijon", "forest"];

/// Le décor du circuit `cle`, à partir du texte JSON de son fichier (`tracks/<cle>.json` du jeu). `Err` si le circuit
/// n'a pas de décor généré, si le JSON est illisible ou si goofy-logic ne peut pas l'utiliser.
pub fn construire(cle: &str, json: &[u8]) -> Result<Decor, String> {
    if !CIRCUITS.contains(&cle) {
        return Err(format!("pas de décor généré pour « {cle} » (connus : {})", CIRCUITS.join(", ")));
    }
    let donnees: Value = serde_json::from_slice(json).map_err(|e| format!("JSON du circuit « {cle} » illisible : {e}"))?;
    if cle == "monaco" {
        let entree = encodage::monaco(&donnees);
        let ville = goofy_logic::monaco::build(&entree).ok_or("goofy-logic refuse le circuit de Monaco (données invalides)")?;
        let (sol, objets) = (&ville.terrain, &ville.objects);
        Ok(Decor {
            sol: Maillage::depuis(&sol.positions, &sol.normals, &sol.colors),
            objets: Maillage::depuis(&objets.positions, &objets.normals, &objets.colors),
            stats: vec![
                ("batiments", ville.stats.buildings),
                ("arbres", ville.stats.trees),
                ("yachts", ville.stats.yachts),
                ("garages", ville.stats.garages),
            ],
        })
    } else {
        let entree = encodage::ville(&donnees)?;
        let ville = goofy_logic::town::construire(&entree).ok_or_else(|| format!("goofy-logic refuse le circuit « {cle} » (données vides ou trop courtes)"))?;
        let (sol, objets, s) = (&ville.terrain, &ville.objects, &ville.stats);
        Ok(Decor {
            sol: Maillage::depuis(&sol.positions, &sol.normals, &sol.colors),
            objets: Maillage::depuis(&objets.positions, &objets.normals, &objets.colors),
            stats: vec![
                ("batiments", s.buildings),
                ("detailles", s.detailed),
                ("arbres", s.trees),
                ("sapins", s.firs),
                ("tribunes", s.stands),
                ("rochers", s.rocks),
                ("lampadaires", s.lamps),
                ("garages", s.garages),
            ],
        })
    }
}

/// Un `ArrayMesh` d'une seule surface de triangles (sommets, normales, couleurs de sommets), ou `None` s'il est vide.
fn en_maillage_godot(m: &Maillage) -> Option<Gd<ArrayMesh>> {
    if m.positions.is_empty() {
        return None;
    }
    let vecteurs = |t: &[f32]| -> PackedVector3Array { t.chunks_exact(3).map(|c| Vector3::new(c[0], c[1], c[2])).collect() };
    let couleurs: PackedColorArray = m.couleurs.chunks_exact(3).map(|c| Color::from_rgba(c[0], c[1], c[2], 1.0)).collect();
    let mut tableaux = VarArray::new();
    tableaux.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    tableaux.set(ArrayType::VERTEX.ord() as usize, &vecteurs(&m.positions).to_variant());
    tableaux.set(ArrayType::NORMAL.ord() as usize, &vecteurs(&m.normales).to_variant());
    tableaux.set(ArrayType::COLOR.ord() as usize, &couleurs.to_variant());
    let mut maillage = ArrayMesh::new_gd();
    maillage.add_surface_from_arrays(PrimitiveType::TRIANGLES, &tableaux);
    Some(maillage)
}

/// Le décor d'un circuit, construit par goofy-logic.
#[derive(GodotClass)]
#[class(init, base=RefCounted)]
struct DecorCircuit {
    /// Ce que la dernière construction a dessiné (voir `statistiques`).
    stats: VarDictionary,
    base: Base<RefCounted>,
}

#[godot_api]
impl DecorCircuit {
    /// Les clés des circuits qui ont un décor généré.
    #[func]
    fn circuits() -> PackedStringArray {
        CIRCUITS.iter().map(|c| GString::from(*c)).collect()
    }

    /// Construit le décor du circuit `cle` (`monaco`, `spa`, `montbeliard`, `strasbourg`, `dijon`, `forest`) à partir
    /// des octets de son JSON (`res://assets/decors/<cle>/<cle>.json`, lus avec `FileAccess.get_file_as_bytes`).
    ///
    /// Rend un `Array` de `Dictionary` : `maillage` (`ArrayMesh`, une surface de triangles avec normales et couleurs de
    /// sommets linéaires), `materiau` (`"sol"` ou `"decor"` : le rôle ; une seule matière suffit, les couleurs sont
    /// dans les sommets) et `ombre` (le maillage projette de l'ombre : vrai pour `"decor"`). Vide, avec une erreur
    /// dans la console, si le décor ne peut pas être construit.
    #[func]
    fn construire(&mut self, cle: GString, donnees: PackedByteArray) -> VarArray {
        let mut resultat = VarArray::new();
        self.stats = VarDictionary::new();
        match construire(&cle.to_string(), donnees.as_slice()) {
            Ok(decor) => {
                for (nom, valeur) in &decor.stats {
                    self.stats.set(*nom, *valeur);
                }
                for (role, maillage, ombre) in [("sol", &decor.sol, false), ("decor", &decor.objets, true)] {
                    if let Some(m) = en_maillage_godot(maillage) {
                        resultat.push(&vdict! { "maillage" => &m.to_variant(), "materiau" => role, "ombre" => ombre }.to_variant());
                    }
                }
            }
            Err(erreur) => godot_error!("DecorCircuit.construire : {erreur}"),
        }
        resultat
    }

    /// Ce que la dernière construction a dessiné : `batiments`, `arbres`, `garages` et (Monaco) `yachts`, ou
    /// (villes) `detailles`, `sapins`, `tribunes`, `rochers`, `lampadaires`.
    #[func]
    fn statistiques(&self) -> VarDictionary {
        self.stats.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fichier(cle: &str) -> Vec<u8> {
        let chemin = format!("{}/../../godot/assets/decors/{cle}/{cle}.json", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&chemin).unwrap_or_else(|e| panic!("{chemin} : {e}"))
    }

    #[test]
    fn chaque_circuit_donne_un_decor() {
        for cle in CIRCUITS {
            let decor = construire(cle, &fichier(cle)).unwrap_or_else(|e| panic!("{cle} : {e}"));
            for m in [&decor.sol, &decor.objets] {
                assert_eq!(m.positions.len() % 9, 0, "{cle}");
                assert_eq!(m.positions.len(), m.normales.len(), "{cle}");
                assert_eq!(m.positions.len(), m.couleurs.len(), "{cle}");
                assert!(m.positions.iter().chain(&m.normales).chain(&m.couleurs).all(|v| v.is_finite()), "{cle}");
            }
            assert!(decor.objets.triangles() > 1000, "{cle} : {} triangles d'objets", decor.objets.triangles());
            println!("{cle} : sol {} triangles, objets {} triangles, {:?}", decor.sol.triangles(), decor.objets.triangles(), decor.stats);
        }
    }

    #[test]
    fn meme_entree_meme_decor() {
        for cle in ["monaco", "forest"] {
            let json = fichier(cle);
            assert_eq!(construire(cle, &json).unwrap(), construire(cle, &json).unwrap(), "{cle}");
        }
    }

    #[test]
    fn identique_au_jeu_sans_le_changement_de_sens() {
        // goofy-logic appelé directement (comme le jeu, par le tableau à plat) : mêmes sommets, sommets 2 et 3 échangés
        let json = fichier("monaco");
        let donnees: Value = serde_json::from_slice(&json).unwrap();
        let direct = goofy_logic::monaco::build(&encodage::monaco(&donnees)).unwrap();
        let decor = construire("monaco", &json).unwrap();
        assert_eq!(decor.objets.positions.len(), direct.objects.positions.len());
        let (a, b) = (&decor.objets.positions, &direct.objects.positions);
        assert_eq!(a[0..3], b[0..3]);
        assert_eq!(a[3..6], b[6..9]);
        assert_eq!(a[6..9], b[3..6]);
    }

    #[test]
    fn refuse_ce_qui_n_a_pas_de_decor() {
        assert!(construire("coaster", b"{}").is_err());
        assert!(construire("monaco", b"pas du json").is_err());
        assert!(construire("monaco", b"{}").is_err());
        assert!(construire("spa", b"{}").is_err());
    }
}
