//! Collisions entre voitures : les obstacles du worker de physique (les autres voitures) et la pose des voitures
//! distantes. Appelle `collide.rs`, le port de `game/mod/apex-collide.js`.
//!
//! Repère : celui de la physique, en mètres ; la direction d'une voiture est vue de dessus, (fx, fz) unitaire, l'avant de
//! la voiture étant +z dans son propre repère. Les voitures sont des rectangles de 1,72 m sur 3,94 m.

use crate::collide as c;

/// Ce que [`Obstacle::sonder`] a trouvé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sonde {
    /// Trop loin (plus de 5 m) ou à une autre hauteur (plus de 0,9 m).
    Loin,
    /// Proche mais sans contact.
    Proche,
    /// Contact, mais l'autre voiture est apparue dans la nôtre et n'est pas encore solide.
    NonArme,
    /// Contact solide : [`Obstacle::reponse`] donne la poussée.
    Contact,
}

impl Sonde {
    fn depuis_code(code: i32) -> Sonde {
        match code {
            c::PROBE_FAR => Sonde::Loin,
            c::PROBE_APART => Sonde::Proche,
            c::PROBE_UNARMED => Sonde::NonArme,
            _ => Sonde::Contact,
        }
    }

    /// `true` pour un contact solide.
    pub fn est_contact(self) -> bool {
        self == Sonde::Contact
    }
}

/// La poussée d'un contact, rendue par [`Obstacle::reponse`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReponseContact {
    /// Il y a une poussée à appliquer à la voiture (sinon `dvx`, `dvz` et `rotation` sont nuls).
    pub pousse: bool,
    /// Vitesse gagnée, en m/s, sur x et sur z : à ajouter à la vitesse linéaire de la voiture.
    pub dvx: f64,
    pub dvz: f64,
    /// Vitesse de rotation gagnée autour de la verticale, en rad/s : à ajouter à la vitesse angulaire en y.
    pub rotation: f64,
    /// Volume du bruit de choc si ce contact vient de commencer (0 à 4000), sinon `None`.
    pub bruit: Option<f64>,
}

/// La voiture du joueur vue du dessus pour les collisions : x, y, z (comme la physique les donne) puis la direction
/// unitaire (fx, fz) (voir [`direction_voiture`]).
pub type VoiturePropre = [f64; 5];

/// Une autre voiture (distante) du point de vue du worker de physique : son enregistrement `OB_*` de `collide.rs`, avancé
/// à chaque pas entre deux messages de la page.
#[derive(Clone, Debug)]
pub struct Obstacle {
    bloc: [f64; c::OB_LEN],
    /// Le dernier contact trouvé pour cette voiture (sortie de passage, profondeur…), que `reponse` relit.
    contact: [f64; 5],
}

impl Obstacle {
    /// Un obstacle dont on ne connaît que la vitesse (m/s, sur x et sur z). À la création, et quand la voiture repart de
    /// zéro (nouvelle manche, réapparition).
    pub fn nouveau(vx: f64, vz: f64) -> Obstacle {
        let mut bloc = [0.0f64; c::OB_LEN];
        c::collide_ob_new(bloc.as_mut_ptr(), vx, vz);
        Obstacle {
            bloc,
            contact: [0.0, 0.0, 0.0, 0.0, -1.0],
        }
    }

    /// Un message de la page sur la voiture : où elle est (x, y, z), où elle pointe (fx, fz), sa vitesse (vx, vz en m/s) et
    /// sa rotation (rad/s). À appeler à chaque message, pas à chaque pas.
    #[allow(clippy::too_many_arguments)]
    pub fn mettre_a_jour(&mut self, x: f64, y: f64, z: f64, fx: f64, fz: f64, vx: f64, vz: f64, rotation: f64) {
        c::collide_ob_update(self.bloc.as_mut_ptr(), x, y, z, fx, fz, vx, vz, rotation);
    }

    /// Rend la voiture traversable jusqu'à ce qu'elle soit dégagée de la nôtre (après une réapparition de notre voiture).
    pub fn desarmer(&mut self) {
        c::collide_ob_disarm(self.bloc.as_mut_ptr());
    }

    /// Un pas de physique (1 ms) pour cet obstacle, après le pas de la voiture : il avance seul entre deux messages
    /// (jusqu'à 120 pas), puis est testé contre `propre`. Sur `NonArme` et `Contact` la sortie de passage est gardée pour
    /// [`reponse`](Self::reponse).
    pub fn sonder(&mut self, propre: &VoiturePropre) -> Sonde {
        let code = c::collide_ob_probe(self.bloc.as_mut_ptr(), propre.as_ptr());
        self.contact = c::read_contact();
        Sonde::depuis_code(code)
    }

    /// La poussée que la voiture reçoit d'un contact (juste après un [`sonder`](Self::sonder) qui a rendu `Contact`).
    /// `lvx`, `lvz` : sa vitesse linéaire (m/s) ; `avy` : sa rotation autour de la verticale (rad/s) ; `inv_masse` (1/kg) et
    /// `inv_inertie_y` (1/(kg·m²)) comme la physique les garde. La poussée est à ajouter à la vitesse de la voiture avant
    /// le pas suivant ; la réaction attendue de l'autre voiture est notée dans l'obstacle.
    #[allow(clippy::too_many_arguments)]
    pub fn reponse(&mut self, propre: &VoiturePropre, lvx: f64, lvz: f64, avy: f64, inv_masse: f64, inv_inertie_y: f64) -> ReponseContact {
        c::write_contact(self.contact);
        let mut sortie = [0.0f64; 4];
        let pousse = c::collide_ob_response(
            self.bloc.as_mut_ptr(),
            propre.as_ptr(),
            lvx,
            lvz,
            avy,
            inv_masse,
            inv_inertie_y,
            sortie.as_mut_ptr(),
        ) != 0;
        let bruit = if sortie[3] >= 0.0 { Some(sortie[3]) } else { None };
        if pousse {
            ReponseContact {
                pousse,
                dvx: sortie[0],
                dvz: sortie[1],
                rotation: sortie[2],
                bruit,
            }
        } else {
            ReponseContact {
                pousse,
                dvx: 0.0,
                dvz: 0.0,
                rotation: 0.0,
                bruit,
            }
        }
    }

    /// Le bloc `OB_*` brut (pour les comparaisons de parité et les sauvegardes d'état).
    pub fn bloc(&self) -> &[f64; c::OB_LEN] {
        &self.bloc
    }

    /// Le même, modifiable : pour remettre un obstacle dans un état voulu (tests de parité). Les champs sont ceux de `OB_*`
    /// dans `collide.rs` : x, y, z, fx, fz, vx, vz, rotation, réaction attendue (px, pz), décalage (cx, cz), âge, armé,
    /// côté.
    pub fn bloc_mut(&mut self) -> &mut [f64; c::OB_LEN] {
        &mut self.bloc
    }
}

/// La direction d'une voiture vue de dessus, depuis son quaternion (x, y, z, w) : (fx, fz) unitaire. Si la voiture est
/// sur le nez (direction presque verticale), rend `derniere`, la dernière direction connue. À appeler à chaque pas, avant
/// `sonder`.
pub fn direction_voiture(quaternion: [f64; 4], derniere: [f64; 2]) -> [f64; 2] {
    let mut sortie = derniere;
    c::collide_heading(quaternion[0], quaternion[1], quaternion[2], quaternion[3], sortie.as_mut_ptr());
    sortie
}

/// La distance entre deux points : `Math.hypot(ax - bx, ay - by, az - bz)`. Sert à détecter une réapparition (un saut
/// de plus de quelques mètres entre deux pas).
pub fn distance3(a: [f64; 3], b: [f64; 3]) -> f64 {
    c::collide_distance3(a[0], a[1], a[2], b[0], b[1], b[2])
}

/// Une position (mètres) et une orientation (quaternion x, y, z, w) d'une voiture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub position: [f64; 3],
    pub orientation: [f64; 4],
}

/// La vitesse linéaire (m/s) et la vitesse de rotation (rad/s, repère du monde, au plus 6) d'une voiture distante d'après deux
/// messages successifs `avant` et `apres`, séparés de `dt` secondes. À appeler à chaque nouveau message.
pub fn vitesse_et_rotation(avant: &Pose, apres: &Pose, dt: f64) -> ([f64; 3], [f64; 3]) {
    let mut io = [0.0f64; 21];
    io[0..3].copy_from_slice(&avant.position);
    io[3..7].copy_from_slice(&avant.orientation);
    io[7..10].copy_from_slice(&apres.position);
    io[10..14].copy_from_slice(&apres.orientation);
    io[14] = dt;
    c::collide_velocity(io.as_mut_ptr());
    ([io[15], io[16], io[17]], [io[18], io[19], io[20]])
}

/// L'horloge de la voiture distante (`frames`, ms de course) contre la nôtre (`maintenant`, ms) : la plus petite différence
/// vue est le trajet le plus rapide. Rend le nouveau décalage ; partir de `f64::INFINITY`. À appeler à chaque message.
pub fn decalage_horloge(decalage: f64, maintenant: f64, frames: f64) -> f64 {
    c::collide_offset(decalage, maintenant, frames)
}

/// De combien la voiture distante est dessinée en avance sur son dernier message, en secondes (0 à 0,25). À appeler à chaque
/// image avec l'horloge locale (`maintenant`, ms).
pub fn avance(maintenant: f64, decalage: f64, frames: f64) -> f64 {
    c::collide_ahead(maintenant, decalage, frames)
}

/// La pose où dessiner une voiture distante, à chaque image : `dernier` est son dernier message, `vitesse` et `rotation`
/// ceux de [`vitesse_et_rotation`], `affichee` la pose montrée à l'image précédente, `avance` celle de [`avance`] (secondes),
/// `dt` le temps de l'image (secondes). Avec `saut` la pose saute à la prédiction, sinon elle s'en rapproche en douceur.
pub fn placer(dernier: &Pose, vitesse: [f64; 3], rotation: [f64; 3], affichee: &Pose, avance: f64, dt: f64, saut: bool) -> Pose {
    let mut io = [0.0f64; 20];
    io[0..3].copy_from_slice(&dernier.position);
    io[3..7].copy_from_slice(&dernier.orientation);
    io[7..10].copy_from_slice(&vitesse);
    io[10..13].copy_from_slice(&rotation);
    io[13..16].copy_from_slice(&affichee.position);
    io[16..20].copy_from_slice(&affichee.orientation);
    c::collide_place(io.as_mut_ptr(), avance, dt, saut as i32);
    Pose {
        position: [io[13], io[14], io[15]],
        orientation: [io[16], io[17], io[18], io[19]],
    }
}
