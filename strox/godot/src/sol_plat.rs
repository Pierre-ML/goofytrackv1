//! Le sol plat, la sérialisation exacte de l'état et le scénario de commandes de référence.
//! Aucune dépendance à Godot : le binaire natif et l'extension appellent ces mêmes fonctions.

use strox::{Commandes, Etat, Piste, Simulation};

/// Nombre de pas du scénario de référence (6 s de simulation).
pub const PAS_SCENARIO: u32 = 6000;

/// Taille d'un état sérialisé par [`etat_en_octets`].
pub const TAILLE_ETAT: usize = 85;

/// Taille d'un enregistrement du fichier de référence : l'octet des commandes puis l'état.
pub const TAILLE_ENREGISTREMENT: usize = 1 + TAILLE_ETAT;

/// Départ de la piste plate (centre de masse), comme les tests de Strox et les courses de référence.
pub const DEPART_POSITION: [f32; 3] = [3.3065464e-16, 0.35, 758.65];
pub const DEPART_ROTATION: [f32; 4] = [0.0, 1.0, 0.0, 1.2246469e-16];

/// Le sol plat : le plan y = 0 du jeu, plus une dalle de 2 km x 2 km dont le dessus est à y = 0,21.
pub fn piste_plate() -> Piste {
    let mut piste = Piste::nouvelle();
    piste.ajouter_sol(0.0, 1.0);
    let y = 0.21;
    piste.ajouter_triangles(
        &[
            [[-1000.0, y, -1000.0], [-1000.0, y, 1000.0], [1000.0, y, 1000.0]],
            [[-1000.0, y, -1000.0], [1000.0, y, 1000.0], [1000.0, y, -1000.0]],
        ],
        1.0,
    );
    piste
}

/// Une voiture posée au départ du sol plat.
pub fn simulation_sol_plat() -> Simulation {
    Simulation::nouvelle(piste_plate(), DEPART_POSITION, DEPART_ROTATION)
}

/// Octet des commandes : haut = 1, droite = 2, bas = 4, gauche = 8, reset = 16.
pub fn commandes_en_octet(c: Commandes) -> u8 {
    u8::from(c.haut) | u8::from(c.droite) << 1 | u8::from(c.bas) << 2 | u8::from(c.gauche) << 3 | u8::from(c.reset) << 4
}

pub fn commandes_depuis_octet(o: u8) -> Commandes {
    Commandes { haut: o & 1 != 0, droite: o & 2 != 0, bas: o & 4 != 0, gauche: o & 8 != 0, reset: o & 16 != 0 }
}

/// Sérialisation bit à bit de tous les champs de [`Etat`], en little-endian, dans l'ordre :
/// pas (u32), position (3 x f32), rotation (4 x f32), vitesse linéaire (3), vitesse angulaire (3),
/// vitesse km/h, contacts (4 octets 0/1), suspension (4 x f32), braquage, feu stop (1 octet).
pub fn etat_en_octets(e: &Etat) -> Vec<u8> {
    let mut o = Vec::with_capacity(TAILLE_ETAT);
    let flottants = |valeurs: &[f32], o: &mut Vec<u8>| {
        for f in valeurs {
            o.extend_from_slice(&f.to_bits().to_le_bytes());
        }
    };
    o.extend_from_slice(&e.pas.to_le_bytes());
    flottants(&e.position, &mut o);
    flottants(&e.rotation, &mut o);
    flottants(&e.vitesse_lineaire, &mut o);
    flottants(&e.vitesse_angulaire, &mut o);
    flottants(&[e.vitesse_kmh], &mut o);
    o.extend(e.contacts.iter().map(|&c| u8::from(c)));
    flottants(&e.suspension, &mut o);
    flottants(&[e.braquage], &mut o);
    o.push(u8::from(e.feu_stop));
    debug_assert_eq!(o.len(), TAILLE_ETAT);
    o
}

/// Les commandes du scénario de référence au pas `i` (0 <= i < [`PAS_SCENARIO`]) :
/// gaz, virage à gauche, à droite, accélération, frein, un reset, reprise, frein + virage, slalom.
pub fn commandes_du_scenario(i: u32) -> Commandes {
    let mut c = Commandes::default();
    match i {
        0..500 => c.haut = true,
        500..1500 => {
            c.haut = true;
            c.gauche = true;
        }
        1500..2500 => {
            c.haut = true;
            c.droite = true;
        }
        2500..3000 => c.haut = true,
        3000..3500 => c.bas = true,
        3500 => c.reset = true,
        3501..4500 => c.haut = true,
        4500..5000 => {
            c.haut = true;
            c.bas = true;
            c.gauche = true;
        }
        _ => {
            // slalom : le virage change toutes les 250 pas
            c.haut = true;
            if (i / 250).is_multiple_of(2) {
                c.gauche = true;
            } else {
                c.droite = true;
            }
        }
    }
    c
}

/// Joue le scénario complet avec Strox directement et renvoie le fichier de référence :
/// pour chaque pas, l'octet des commandes puis les octets de l'état.
pub fn jouer_scenario() -> Vec<u8> {
    let mut sim = simulation_sol_plat();
    let mut fichier = Vec::with_capacity(PAS_SCENARIO as usize * TAILLE_ENREGISTREMENT);
    for i in 0..PAS_SCENARIO {
        let c = commandes_du_scenario(i);
        let etat = sim.pas(c);
        fichier.push(commandes_en_octet(c));
        fichier.extend(etat_en_octets(&etat));
    }
    fichier
}

/// Joue une suite de commandes (un octet par pas, codage de [`commandes_en_octet`]) sur le sol plat et
/// renvoie le fichier de référence : pour chaque pas, l'octet des commandes puis les octets de l'état.
pub fn jouer_commandes(octets: &[u8]) -> Vec<u8> {
    let mut sim = simulation_sol_plat();
    let mut fichier = Vec::with_capacity(octets.len() * TAILLE_ENREGISTREMENT);
    for &o in octets {
        let c = commandes_depuis_octet(o);
        let etat = sim.pas(c);
        fichier.push(commandes_en_octet(c));
        fichier.extend(etat_en_octets(&etat));
    }
    fichier
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jouer_commandes_egale_jouer_scenario() {
        let octets: Vec<u8> = (0..PAS_SCENARIO).map(|i| commandes_en_octet(commandes_du_scenario(i))).collect();
        assert_eq!(jouer_commandes(&octets), jouer_scenario());
    }

    #[test]
    fn octet_des_commandes_aller_retour() {
        for o in 0..32u8 {
            assert_eq!(commandes_en_octet(commandes_depuis_octet(o)), o);
        }
    }

    #[test]
    fn taille_et_champs_de_l_etat() {
        let mut sim = simulation_sol_plat();
        let e = sim.pas(Commandes { haut: true, ..Default::default() });
        let o = etat_en_octets(&e);
        assert_eq!(o.len(), TAILLE_ETAT);
        assert_eq!(u32::from_le_bytes(o[0..4].try_into().unwrap()), 1);
        assert_eq!(f32::from_le_bytes(o[4..8].try_into().unwrap()).to_bits(), e.position[0].to_bits());
        assert_eq!(o[TAILLE_ETAT - 1], u8::from(e.feu_stop));
    }

    #[test]
    fn scenario_deterministe_et_voiture_en_mouvement() {
        let a = jouer_scenario();
        assert_eq!(a.len(), PAS_SCENARIO as usize * TAILLE_ENREGISTREMENT);
        assert_eq!(a, jouer_scenario());
        // la voiture roule : vitesse km/h (champ 14 en flottants) > 10 au pas 400
        let debut = 399 * TAILLE_ENREGISTREMENT + 1;
        let kmh = f32::from_le_bytes(a[debut + 4 + 13 * 4..debut + 4 + 14 * 4].try_into().unwrap());
        assert!(kmh > 10.0, "vitesse {kmh}");
    }
}
