//! L'état de 227 octets que `updateCarModel` écrit après chaque pas (APPELS.md §1.6 ; décodeur :
//! `car_state.rs` de polysim, `m.VO` du jeu). Petit-boutiste, flottants en `f32` :
//!
//! | champ | taille |
//! |---|---|
//! | identifiant de la voiture | u32 |
//! | `frames` | u24 |
//! | `speedKmh` | f32 |
//! | drapeaux : bit 0 `hasStarted`, 1 arrivée, 2 `hasCheckpointToRespawnAt`, 3 à 6 contact des roues | u8 |
//! | `finishFrames` (seulement si le bit 1 est mis) | u24 |
//! | `nextCheckpointIndex` | u16 |
//! | position, quaternion | 3 + 4 f32 |
//! | nombre d'impulsions de collision (4 au plus), puis les impulsions | u8 + n f32 |
//! | pour chaque roue en contact : point et normale de contact | 6 f32 |
//! | longueur de suspension, vitesse de suspension, rotation par pas, glissement (4 roues chacun) | 16 f32 |
//! | braquage | f32 |
//! | commandes reçues (bits 0 à 4 : haut, droite, bas, gauche, reset), bit 5 feux stop | u8 |
//!
//! Comme l'original, seuls les octets utiles sont écrits : la fin du tampon garde ce qu'il contenait.

use strox::{Commandes, Etat};

use crate::Voiture;

/// Taille maximale de l'état, identifiant compris.
pub const TAILLE_ETAT: usize = 227;
/// Nombre maximal d'impulsions de collision dans l'état.
pub const IMPULSIONS_MAX: usize = 4;

struct Ecrivain<'a> {
    o: &'a mut [u8],
    n: usize,
}

impl Ecrivain<'_> {
    fn octets(&mut self, b: &[u8]) {
        let fin = (self.n + b.len()).min(self.o.len());
        let k = fin.saturating_sub(self.n);
        self.o[self.n..fin].copy_from_slice(&b[..k]);
        self.n += b.len();
    }
    fn u8(&mut self, v: u8) {
        self.octets(&[v]);
    }
    fn u16(&mut self, v: u16) {
        self.octets(&v.to_le_bytes());
    }
    fn u24(&mut self, v: u32) {
        self.octets(&v.to_le_bytes()[..3]);
    }
    fn f32(&mut self, v: f32) {
        self.octets(&v.to_le_bytes());
    }
    fn f32s(&mut self, v: &[f32]) {
        for x in v {
            self.f32(*x);
        }
    }
}

/// Impulsions de collision de la coque : l'impulsion appliquée de chaque point de contact, manifold
/// par manifold dans l'ordre du répartiteur, 4 au plus. Mesuré dans le moteur d'origine (summer1,
/// scénarios `marche_arriere`, `slalom`, `pulse`, `freinage` : mêmes valeurs au bit près, y compris
/// les points sans impulsion, qui donnent 0).
pub fn impulsions(v: &Voiture) -> Vec<f32> {
    v.simulation()
        .manifolds()
        .flat_map(|m| m.points[..m.nombre].iter().map(|p| p.impulsion))
        .take(IMPULSIONS_MAX)
        .collect()
}

/// Écrit l'état de la voiture `id` dans `sortie` ; renvoie le nombre d'octets de l'état.
pub fn ecrire(sortie: &mut [u8], id: u32, v: &Voiture, etat: &Etat, commandes: Commandes) -> usize {
    let course = v.course();
    let roues = &v.simulation().vehicule().roues;
    let mut w = Ecrivain { o: sortie, n: 0 };
    w.octets(&id.to_le_bytes());
    w.u24(v.frames() & 0xff_ffff);
    w.f32(etat.vitesse_kmh);
    let mut drapeaux = 1u8; // hasStarted : toujours vrai dans le moteur d'origine
    if course.arrivee.is_some() {
        drapeaux |= 2;
    }
    if course.reapparition.is_some() {
        drapeaux |= 4;
    }
    for (i, r) in roues.iter().take(4).enumerate() {
        if r.en_contact {
            drapeaux |= 8 << i;
        }
    }
    w.u8(drapeaux);
    if let Some(f) = course.arrivee {
        w.u24(f & 0xff_ffff);
    }
    w.u16(course.prochain);
    w.f32s(&etat.position);
    w.f32s(&etat.rotation);
    let imp = impulsions(v);
    w.u8(imp.len() as u8);
    w.f32s(&imp);
    for r in roues.iter().take(4).filter(|r| r.en_contact) {
        w.f32s(&r.point_contact.tab());
        w.f32s(&r.normale_contact.tab());
    }
    let par_roue = |f: &dyn Fn(&strox::vehicule::Roue) -> f32| -> [f32; 4] { [0, 1, 2, 3].map(|i| roues.get(i).map_or(0.0, f)) };
    w.f32s(&par_roue(&|r| r.longueur_suspension));
    w.f32s(&par_roue(&|r| r.vitesse_suspension));
    w.f32s(&par_roue(&|r| r.delta_rotation));
    w.f32s(&par_roue(&|r| r.glissement));
    w.f32(etat.braquage);
    let c = commandes;
    let octet = c.haut as u8 | (c.droite as u8) << 1 | (c.bas as u8) << 2 | (c.gauche as u8) << 3 | (c.reset as u8) << 4 | (etat.feu_stop as u8) << 5;
    w.u8(octet);
    w.n
}
