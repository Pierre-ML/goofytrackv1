//! Tous les réglages du moteur, avec pour valeurs par défaut celles mesurées dans le moteur
//! d'origine (voir `crates/goofy-physics-ref/REGLAGES.md`).

use crate::Vec3;
use crate::coque::{MARGE_COQUE, POINTS_COQUE};

/// Condition de contact pour l'aide au contre-braquage (contacts du pas précédent).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConditionAide {
    /// La roue 0 (avant gauche) touche.
    Roue0,
    /// Au moins une roue avant touche.
    #[default]
    UneRoueAvant,
    /// Au moins trois roues touchent.
    TroisRoues,
}

/// Loi d'appui aérodynamique. `Amortie` est la loi exacte (égalité au bit près) ; les deux autres,
/// des approximations sous forme de force, restent pour comparaison.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VitesseAppui {
    /// Vitesse du corps au début du pas (après les impulsions du véhicule du pas précédent).
    #[default]
    DebutDePas,
    /// Loi du jeu : avant le pas de Bullet, impulsion centrale `(haut·|v_long|)·(−appui·dt)`, où
    /// `v_long` est la vitesse le long de l'axe avant (matrice reconstruite depuis le quaternion
    /// du châssis) ; l'impulsion est ensuite amortie avec le reste de la vitesse (0,9^0,001).
    Amortie,
    /// `speedKmh` du pas précédent / 3,6.
    EtatPrecedent,
}

/// Réglages d'une roue (`btWheelInfo`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReglagesRoue {
    /// Point d'attache de la suspension, repère du châssis (`m_chassisConnectionPointCS`).
    pub attache: Vec3,
    /// Direction de la suspension (`m_wheelDirectionCS`).
    pub direction: Vec3,
    /// Essieu (`m_wheelAxleCS`).
    pub essieu: Vec3,
    pub longueur_repos: f32,
    pub course_max_cm: f32,
    pub rayon: f32,
    pub raideur: f32,
    pub amortissement_compression: f32,
    pub amortissement_detente: f32,
    /// `m_frictionSlip`.
    pub adherence: f32,
    pub influence_roulis: f32,
    pub force_suspension_max: f32,
    /// Roue directrice (avant).
    pub avant: bool,
    /// Roue motrice (arrière).
    pub motrice: bool,
}

impl ReglagesRoue {
    fn mesuree(attache: Vec3, avant: bool) -> ReglagesRoue {
        ReglagesRoue {
            attache,
            direction: [0.0, -1.0, 0.0],
            essieu: [-1.0, 0.0, 0.0],
            longueur_repos: 0.12,
            course_max_cm: 1000.0,
            rayon: 0.331,
            raideur: 50.0,
            amortissement_compression: 200.0,
            amortissement_detente: 1.35,
            adherence: 3.0,
            influence_roulis: 0.5,
            force_suspension_max: 1e6,
            avant,
            motrice: !avant,
        }
    }
}

/// Tous les réglages. `Default` = valeurs mesurées dans PolyTrack 0.6.3.
#[derive(Clone, Debug, PartialEq)]
pub struct Reglages {
    /// Condition de contact de l'aide au contre-braquage.
    pub condition_aide: ConditionAide,

    // --- châssis (btRigidBody) ---
    pub masse: f32,
    /// `m_invInertiaLocal` lu en mémoire.
    pub inertie_inverse_locale: Vec3,
    pub amortissement_lineaire: f32,
    pub amortissement_angulaire: f32,
    /// Amortissement angulaire quand « bas » est appuyé alors qu'aucune roue ne touchait au pas
    /// précédent (freinage en l'air). Mesuré : w est alors multiplié par 0,4^0,001 au lieu de
    /// 0,9^0,001 (summer1, marche arrière, dès le deuxième pas en l'air, pas 1836) ; « haut »,
    /// « gauche » ou aucune commande en l'air gardent 0,1 (scénarios d'essai, 1 150 pas chacun).
    pub amortissement_angulaire_frein_en_l_air: f32,
    pub gravite: Vec3,
    /// Frottement et restitution de la coque (combinés par produit avec ceux de la piste).
    pub frottement_coque: f32,
    pub restitution_coque: f32,
    /// `m_contactProcessingThreshold` du châssis (0 : seuls les contacts en pénétration comptent).
    pub seuil_traitement_contact: f32,
    /// Points de l'enveloppe convexe (repère du châssis, centre de masse à l'origine).
    pub points_coque: Vec<Vec3>,
    pub marge_coque: f32,

    // --- roues (0, 1 avant ; 2, 3 arrière) ---
    pub roues: [ReglagesRoue; 4],

    // --- monde et solveur ---
    /// Durée d'un pas (s) : un appel de `pas()` = un pas.
    pub pas_de_temps: f32,
    pub iterations: u32,
    pub erp: f32,
    pub erp2: f32,
    pub impulsion_separee: bool,
    pub seuil_impulsion_separee: f32,
    pub erp_rotation_impulsion_separee: f32,
    pub marge_lineaire: f32,
    pub demarrage_a_chaud: bool,
    pub facteur_demarrage_a_chaud: f32,

    // --- lois de commande du jeu ---
    /// Force moteur par roue motrice (N).
    pub force_moteur: f32,
    /// Force de marche arrière par roue motrice à vitesse ≥ 0 (N).
    pub force_marche_arriere: f32,
    /// Vitesse (km/h) à laquelle la force de marche arrière s'annule : −F·min(1, 1 + v/ce nombre).
    pub echelle_marche_arriere: f32,
    /// Plafond d'impulsion de frein par roue et par pas (N·s).
    pub frein: f32,
    /// Seuil de vitesse (km/h) au-dessus duquel « bas » freine au lieu de reculer (« bas » freine
    /// aussi quand aucune roue ne touche, y compris avant le premier pas : d'où le frein au
    /// tout premier pas, même à l'arrêt).
    pub seuil_frein_kmh: f32,
    /// Variation de la consigne de braquage par pas.
    pub vitesse_braquage: f32,
    /// Angle max = a · max(|v|, v_min)^exposant.
    pub braquage_a: f32,
    pub braquage_exposant: f32,
    pub braquage_vitesse_min: f32,
    /// Plafond de l'aide au contre-braquage (rad).
    pub aide_max: f32,
    /// Vitesse (km/h) à laquelle l'aide est entière.
    pub aide_vitesse_pleine: f32,
    /// Appui aérodynamique (N par m/s), selon −y du châssis.
    pub appui: f32,
    pub vitesse_appui: VitesseAppui,
    /// Durée (s) sans aucune roue au sol au bout de laquelle la poussée avant est coupée ; elle
    /// revient après la même durée au sol (cumulée).
    pub duree_coupure_moteur: f32,
}

impl Default for Reglages {
    fn default() -> Reglages {
        Reglages {
            condition_aide: ConditionAide::UneRoueAvant,
            masse: 400.0,
            inertie_inverse_locale: [0.0019647402, 0.0017376974, 0.008428765],
            amortissement_lineaire: 0.1,
            amortissement_angulaire: 0.1,
            amortissement_angulaire_frein_en_l_air: 0.6,
            gravite: [0.0, -9.82, 0.0],
            frottement_coque: 1.0,
            restitution_coque: 0.0,
            seuil_traitement_contact: 0.0,
            points_coque: POINTS_COQUE.to_vec(),
            marge_coque: MARGE_COQUE,
            roues: [
                ReglagesRoue::mesuree([0.627909, 0.27, 1.3478], true),
                ReglagesRoue::mesuree([-0.627909, 0.27, 1.3478], true),
                ReglagesRoue::mesuree([0.720832, 0.27, -1.52686], false),
                ReglagesRoue::mesuree([-0.720832, 0.27, -1.52686], false),
            ],
            pas_de_temps: 0.001,
            iterations: 10,
            erp: 0.2,
            erp2: 0.8,
            impulsion_separee: true,
            seuil_impulsion_separee: -0.04,
            erp_rotation_impulsion_separee: 0.1,
            marge_lineaire: 0.0,
            demarrage_a_chaud: true,
            facteur_demarrage_a_chaud: 0.85,
            force_moteur: 4000.0,
            force_marche_arriere: 2000.0,
            echelle_marche_arriere: 100.0,
            frein: 10.0,
            seuil_frein_kmh: 1.0,
            // 10 par seconde × dt, calculé en f32 par le jeu : 0,0100000007 et non 0,01.
            vitesse_braquage: 10.0 * 0.001,
            braquage_a: 155.0,
            braquage_exposant: -1.55,
            braquage_vitesse_min: 46.0,
            // Un ulp sous 0,41025807 : déduit au bit près des pas où l'aide sature.
            aide_max: 0.41025805,
            aide_vitesse_pleine: 30.0,
            appui: 50.0,
            vitesse_appui: VitesseAppui::Amortie,
            duree_coupure_moteur: 0.2,
        }
    }
}
