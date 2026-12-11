//! Le terrain autour d'une piste, pour Godot : un sol qui s'étend loin, des collines, un anneau de montagnes et un
//! second massif au-delà de l'emprise de la piste, des forêts, des rochers et des cactus. Tout est **visuel** :
//! pas de collision, la physique ne change pas. La géométrie est la nôtre (celle de PolyTrack n'est pas reprise) ;
//! seul le style s'inspire de celui du mod (herbe, roche et neige selon la pente et l'altitude).
//!
//! - `bruit` : bruit de valeur et hasard déterministes (aucune source non déterministe) ;
//! - `relief` : la fonction hauteur(x, z), les couleurs par pente et altitude, les environnements ;
//! - `sol` : le maillage du sol en anneaux autour de l'emprise ;
//! - `objets` : arbres, rochers, cactus ;
//! - `TerrainCircuit` : la classe Godot qui emballe le tout.
//!
//! Le repère est celui du jeu (mètres, y vers le haut, main droite), identique à celui de Godot. Le sol plat de la
//! scène (y = 0) reste sous la piste : le terrain commence `MARGE` (30 m) au-delà des bornes, et son relief
//! (exactement nul jusqu'à 40 m) ne passe jamais sous ni au-dessus de la piste.

pub mod bruit;
pub mod objets;
pub mod relief;
pub mod sol;

use godot::classes::ArrayMesh;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::prelude::*;
use objets::{Decomptes, Soupe};
use relief::{Emprise, Environnement, Relief};
use sol::MaillageIndexe;

/// Un terrain construit : le sol (maillage indexé), ce qui y pousse (triangles à plat) et les décomptes.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Terrain {
    pub sol: MaillageIndexe,
    pub objets: Soupe,
    pub decomptes: Decomptes,
}

impl Terrain {
    pub fn sommets(&self) -> usize {
        self.sol.positions.len() + self.objets.sommets()
    }
}

/// La graine de 64 bits donnée par Godot, repliée sur 32 bits.
fn graine32(graine: i64) -> u32 {
    let g = graine as u64;
    (g ^ (g >> 32)) as u32
}

/// Construit le terrain de l'environnement `env` autour de la boîte [bornes_min, bornes_max] (mètres ; seuls x et z
/// comptent : le sol est à y = 0). Les bornes sont remises dans l'ordre si besoin ; `Err` si elles ne sont pas finies.
pub fn construire(env: Environnement, bornes_min: [f32; 3], bornes_max: [f32; 3], graine: i64) -> Result<Terrain, String> {
    if !bornes_min.iter().chain(&bornes_max).all(|v| v.is_finite()) {
        return Err("bornes non finies".into());
    }
    let emprise = Emprise {
        min: [bornes_min[0].min(bornes_max[0]), bornes_min[2].min(bornes_max[2])],
        max: [bornes_min[0].max(bornes_max[0]), bornes_min[2].max(bornes_max[2])],
    };
    let graine = graine32(graine);
    let relief = Relief::nouveau(env, emprise, graine);
    let (objets, decomptes) = objets::semer(&relief, graine);
    Ok(Terrain { sol: sol::construire(&relief), objets, decomptes })
}

fn vecteurs(t: impl Iterator<Item = [f32; 3]>) -> PackedVector3Array {
    t.map(|c| Vector3::new(c[0], c[1], c[2])).collect()
}

fn en_tableaux(positions: PackedVector3Array, normales: PackedVector3Array, couleurs: PackedColorArray, indices: Option<PackedInt32Array>) -> Gd<ArrayMesh> {
    let mut tableaux = VarArray::new();
    tableaux.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    tableaux.set(ArrayType::VERTEX.ord() as usize, &positions.to_variant());
    tableaux.set(ArrayType::NORMAL.ord() as usize, &normales.to_variant());
    tableaux.set(ArrayType::COLOR.ord() as usize, &couleurs.to_variant());
    if let Some(indices) = indices {
        tableaux.set(ArrayType::INDEX.ord() as usize, &indices.to_variant());
    }
    let mut maillage = ArrayMesh::new_gd();
    maillage.add_surface_from_arrays(PrimitiveType::TRIANGLES, &tableaux);
    maillage
}

fn couleurs(t: impl Iterator<Item = [f32; 3]>) -> PackedColorArray {
    t.map(|c| Color::from_rgba(c[0], c[1], c[2], 1.0)).collect()
}

fn maillage_sol(m: &MaillageIndexe) -> Option<Gd<ArrayMesh>> {
    if m.indices.is_empty() {
        return None;
    }
    let indices: PackedInt32Array = m.indices.iter().map(|&i| i as i32).collect();
    Some(en_tableaux(vecteurs(m.positions.iter().copied()), vecteurs(m.normales.iter().copied()), couleurs(m.couleurs.iter().copied()), Some(indices)))
}

fn maillage_objets(s: &Soupe) -> Option<Gd<ArrayMesh>> {
    if s.positions.is_empty() {
        return None;
    }
    let triplets = |t: &[f32]| t.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>();
    Some(en_tableaux(vecteurs(triplets(&s.positions).into_iter()), vecteurs(triplets(&s.normales).into_iter()), couleurs(triplets(&s.couleurs).into_iter()), None))
}

/// Le terrain d'un circuit : sol, collines, montagnes, forêts, rochers, cactus. Visuel seulement.
#[derive(GodotClass)]
#[class(init, base=RefCounted)]
struct TerrainCircuit {
    /// Ce que la dernière construction a produit (voir `statistiques`).
    stats: VarDictionary,
    base: Base<RefCounted>,
}

#[godot_api]
impl TerrainCircuit {
    /// Les environnements connus : `ete`, `hiver`, `desert`, `riviera`.
    #[func]
    fn environnements() -> PackedStringArray {
        ["ete", "hiver", "desert", "riviera"].iter().map(|c| GString::from(*c)).collect()
    }

    /// Construit le terrain de l'`environnement` autour de la boîte `bornes_min`-`bornes_max` (l'emprise de la piste,
    /// en mètres ; seuls x et z comptent, le sol est à y = 0). Rien n'est dessiné à moins de 30 m de la boîte, et le
    /// relief n'y commence qu'à 40 m : le sol plat de la scène reste sous la piste. `graine` fixe tous les tirages :
    /// mêmes arguments, même terrain.
    ///
    /// Rend un `Array` de `Dictionary` `{maillage: ArrayMesh, materiau: String, ombre: bool}`, comme `DecorCircuit` :
    /// `"sol"` (le terrain, indexé, normales lissées, couleurs de sommets linéaires ; ne projette pas d'ombre) et
    /// `"decor"` (arbres, rochers, cactus ; projette de l'ombre). Une matière suffit : `StandardMaterial3D` avec
    /// `vertex_color_use_as_albedo`. Vide, avec une erreur en console, si l'environnement est inconnu.
    #[func]
    fn construire(&mut self, environnement: GString, bornes_min: Vector3, bornes_max: Vector3, graine: i64) -> VarArray {
        let mut resultat = VarArray::new();
        self.stats = VarDictionary::new();
        let Some(env) = Environnement::depuis_nom(&environnement.to_string()) else {
            godot_error!("TerrainCircuit.construire : environnement « {environnement} » inconnu (ete, hiver, desert, riviera)");
            return resultat;
        };
        let (a, b) = ([bornes_min.x, bornes_min.y, bornes_min.z], [bornes_max.x, bornes_max.y, bornes_max.z]);
        match construire(env, a, b, graine) {
            Ok(t) => {
                self.stats.set("sommets", t.sommets() as i64);
                self.stats.set("arbres", t.decomptes.arbres as i64);
                self.stats.set("rochers", t.decomptes.rochers as i64);
                self.stats.set("cactus", t.decomptes.cactus as i64);
                if let Some(m) = maillage_sol(&t.sol) {
                    resultat.push(&vdict! { "maillage" => &m.to_variant(), "materiau" => "sol", "ombre" => false }.to_variant());
                }
                if let Some(m) = maillage_objets(&t.objets) {
                    resultat.push(&vdict! { "maillage" => &m.to_variant(), "materiau" => "decor", "ombre" => true }.to_variant());
                }
            }
            Err(e) => godot_error!("TerrainCircuit.construire : {e}"),
        }
        resultat
    }

    /// Ce que la dernière construction a produit : `sommets` (total), `arbres`, `rochers`, `cactus`.
    #[func]
    fn statistiques(&self) -> VarDictionary {
        self.stats.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    const ENVS: [Environnement; 4] = [Environnement::Ete, Environnement::Hiver, Environnement::Desert, Environnement::Riviera];
    const MIN: [f32; 3] = [-150.0, 0.0, -150.0];
    const MAX: [f32; 3] = [150.0, 12.0, 150.0];

    #[test]
    fn meme_graine_meme_terrain_autre_graine_autre_terrain() {
        for env in ENVS {
            let (a, b) = (construire(env, MIN, MAX, 7).unwrap(), construire(env, MIN, MAX, 7).unwrap());
            assert_eq!(a, b, "{env:?}");
            let c = construire(env, MIN, MAX, 8).unwrap();
            assert_ne!(a.sol.positions, c.sol.positions, "{env:?} : la graine ne change rien");
        }
    }

    /// Distance (xz) entre un point et l'emprise.
    fn distance(x: f32, z: f32, min: [f32; 3], max: [f32; 3]) -> f32 {
        Emprise { min: [min[0], min[2]], max: [max[0], max[2]] }.distance(x, z)
    }

    #[test]
    fn rien_dans_l_emprise_ni_dans_la_marge() {
        let cas = [(MIN, MAX), ([-40.0, 0.0, 10.0], [900.0, 30.0, 260.0]), ([5.0, 0.0, 5.0], [6.0, 1.0, 6.0])];
        for env in ENVS {
            for (min, max) in cas {
                let t = construire(env, min, max, 1).unwrap();
                let proche = |x: f32, z: f32| distance(x, z, min, max) < relief::MARGE - 1e-3;
                for p in &t.sol.positions {
                    assert!(!proche(p[0], p[2]), "{env:?} : sommet de sol dans la marge {p:?}");
                    assert!(p[1] >= 0.0, "{env:?} : sol sous y = 0");
                    // le relief reste nul jusqu'à 40 m de la piste
                    if distance(p[0], p[2], min, max) <= 40.0 {
                        assert_eq!(p[1], 0.0);
                    }
                }
                for p in t.objets.positions.chunks_exact(3) {
                    assert!(!proche(p[0], p[2]), "{env:?} : objet dans la marge {p:?}");
                }
                // les objets sont tous à l'extérieur : aucun triangle de sol ne recouvre non plus l'emprise
                for tri in t.sol.indices.chunks_exact(3) {
                    let c = tri.iter().fold([0.0f32; 2], |s, &i| [s[0] + t.sol.positions[i as usize][0] / 3.0, s[1] + t.sol.positions[i as usize][2] / 3.0]);
                    assert!(distance(c[0], c[1], min, max) >= relief::MARGE - 1e-3);
                }
            }
        }
    }

    #[test]
    fn maillages_sains_et_dans_le_budget() {
        for env in ENVS {
            let debut = Instant::now();
            let t = construire(env, MIN, MAX, 3).unwrap();
            let duree = debut.elapsed();
            assert!(t.sommets() < 1_000_000, "{env:?} : {} sommets", t.sommets());
            assert!(t.sol.indices.iter().all(|&i| (i as usize) < t.sol.positions.len()));
            assert!(t.sol.positions.iter().chain(&t.sol.normales).chain(&t.sol.couleurs).all(|c| c.iter().all(|v| v.is_finite())));
            assert!(t.objets.positions.iter().chain(&t.objets.normales).chain(&t.objets.couleurs).all(|v| v.is_finite()));
            assert!(t.sol.normales.iter().all(|n| n[1] > 0.0), "{env:?} : une normale vers le bas");
            let haut = t.sol.positions.iter().fold(0.0f32, |m, p| m.max(p[1]));
            println!("{env:?} : {} sommets (sol {}, objets {}), {:?}, hauteur max {haut:.0} m, {duree:?}", t.sommets(), t.sol.positions.len(), t.objets.sommets(), t.decomptes);
            assert!(t.decomptes.rochers > 50, "{env:?}");
            match env {
                Environnement::Desert => assert!(t.decomptes.cactus > 10 && t.decomptes.arbres == 0),
                _ => assert!(t.decomptes.arbres > 200, "{env:?} : {} arbres", t.decomptes.arbres),
            }
        }
    }

    #[test]
    fn grande_emprise_reste_dans_le_budget() {
        let debut = Instant::now();
        let t = construire(Environnement::Ete, [-1000.0, 0.0, -1000.0], [1000.0, 50.0, 1000.0], 5).unwrap();
        println!("2 km x 2 km : {} sommets, {:?}", t.sommets(), debut.elapsed());
        assert!(t.sommets() < 1_000_000);
    }

    #[test]
    fn refuse_des_bornes_non_finies() {
        assert!(construire(Environnement::Ete, [f32::NAN, 0.0, 0.0], MAX, 0).is_err());
        // bornes inversées : remises dans l'ordre
        assert_eq!(construire(Environnement::Hiver, MAX, MIN, 2).unwrap(), construire(Environnement::Hiver, MIN, MAX, 2).unwrap());
        assert!(Environnement::depuis_nom("lune").is_none());
    }
}
