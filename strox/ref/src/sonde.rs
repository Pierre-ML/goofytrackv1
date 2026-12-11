//! Sonde de la mémoire du moteur physique d'origine (`goofytrack_physics.wasm`, PolyTrack 0.6.3).
//!
//! Le wasm embarque Bullet 2.82 compilé par Emscripten (wasm32, `btScalar` = f32). Dans cette
//! compilation, `ATTRIBUTE_ALIGNED16` est vide : un `btVector3` fait 16 octets (4 floats) mais n'est
//! aligné que sur 4 octets à l'intérieur des structures, et les objets ne sont pas forcément
//! alignés sur 16 (le véhicule de la 2e voiture d'un même worker ne l'est pas).
//!
//! Ce module ne lit que la mémoire linéaire (données), jamais le code. Les décalages ci-dessous
//! viennent de la disposition publique des classes de Bullet 2.82 et ont été vérifiés en
//! exécutant le wasm (voir RAPPORT.md de la sonde) :
//!
//! - `btRigidBody` du châssis (base = pointeur de vtable) : transform monde à +4 (origine +52),
//!   transform d'interpolation à +68 (origine +116), vitesse linéaire +312, angulaire +328…
//! - `btRaycastVehicle` : pointeur du châssis à +116, axes +120/+124/+128, tableau de roues +132.
//! - `btWheelInfo` : 284 octets par roue.
//! - `btDiscreteDynamicsWorld` : retrouvé par le lanceur de rayons du véhicule (+100), puis +4.
//!
//! Valeurs lues (voiture de PolyTrack 0.6.3) : masse 400 kg, inertie locale (508.97, 575.47,
//! 118.64), amortissements 0.1/0.1, gravité −9.82, roues : repos 0.12 m, rayon 0.331 m, raideur 50,
//! amortissement 200 (compression) / 1.35 (détente), adhérence 3, roulis 0.5, propulsion arrière.
//! Les commandes que [`lire_commandes`] renvoie suivent, d'après les mesures (v = km/h de l'état
//! précédent) : moteur arrière 4000 N (marche arrière −2000·min(1, 1 + v/100) sous 1 km/h), frein 10
//! (plafond d'impulsion par pas) sur les 4 roues au-dessus de 1 km/h, braquage avant
//! s·155·max(|v|, 46)^−1.55 avec s qui varie de 0.01 par pas, plus une aide au contre-braquage.
//!
//! Aucune dépendance autre que `std`.

/// Taille d'un `btWheelInfo` dans cette compilation.
pub const TAILLE_ROUE: usize = 284;

// --- btCollisionObject / btRigidBody (décalages depuis la vtable du corps) ---
const CO_TRANSFORM: usize = 4; // btTransform m_worldTransform (base 3x16 octets + origine)
const CO_ORIGINE: usize = 52; // m_worldTransform.m_origin
const CO_ORIGINE_INTERP: usize = 116; // m_interpolationWorldTransform.m_origin
const CO_FROTTEMENT_ANISO: usize = 164; // m_anisotropicFriction
const CO_SEUIL_CONTACT: usize = 184; // m_contactProcessingThreshold
const CO_FORME: usize = 192; // m_collisionShape
const CO_DRAPEAUX: usize = 204; // m_collisionFlags
const CO_ACTIVATION: usize = 216; // m_activationState1
const CO_FROTTEMENT: usize = 224; // m_friction
const CO_RESTITUTION: usize = 228; // m_restitution
const CO_FROTTEMENT_ROULEMENT: usize = 232; // m_rollingFriction
const CO_TYPE_INTERNE: usize = 236; // m_internalType (2 = corps rigide)
const CO_CCD_RAYON: usize = 248; // m_ccdSweptSphereRadius
const CO_CCD_SEUIL: usize = 252; // m_ccdMotionThreshold
const CO_REVISION: usize = 260; // m_updateRevision
const RB_INERTIE_INV_MONDE: usize = 264; // m_invInertiaTensorWorld (3 lignes de 16 octets)
const RB_VITESSE: usize = 312; // m_linearVelocity
const RB_VITESSE_ANG: usize = 328; // m_angularVelocity
const RB_MASSE_INV: usize = 344; // m_inverseMass
const RB_FACTEUR_LIN: usize = 348; // m_linearFactor
const RB_GRAVITE: usize = 364; // m_gravity (force = masse x accélération)
const RB_GRAVITE_ACC: usize = 380; // m_gravity_acceleration
const RB_INERTIE_INV_LOCALE: usize = 396; // m_invInertiaLocal
const RB_FORCE: usize = 412; // m_totalForce
const RB_COUPLE: usize = 428; // m_totalTorque
const RB_AMORT_LIN: usize = 444; // m_linearDamping
const RB_AMORT_ANG: usize = 448; // m_angularDamping
const RB_AMORT_SUPPL: usize = 452; // m_additionalDamping (bool)
const RB_SOMMEIL_LIN: usize = 472; // m_linearSleepingThreshold
const RB_SOMMEIL_ANG: usize = 476; // m_angularSleepingThreshold
const RB_ETAT_MOUVEMENT: usize = 480; // m_optionalMotionState
const RB_DRAPEAUX: usize = 504; // m_rigidbodyFlags
const RB_FACTEUR_ANG: usize = 544; // m_angularFactor
const RB_MASSE_INV_VEC: usize = 560; // m_invMass

// --- btConvexHullShape (décalages depuis la vtable de la forme) ---
const FO_TYPE: usize = 4; // m_shapeType (4 = enveloppe convexe, 28 = plan statique)
const FO_ECHELLE: usize = 12; // m_localScaling
const FO_MARGE: usize = 44; // m_collisionMargin
const FO_AABB_MIN: usize = 56; // m_localAabbMin (btPolyhedralConvexAabbCachingShape)
const FO_AABB_MAX: usize = 72; // m_localAabbMax
const FO_NB_POINTS: usize = 96; // m_unscaledPoints.m_size
const FO_POINTS: usize = 104; // m_unscaledPoints.m_data

// --- btRaycastVehicle (décalages depuis la vtable du véhicule) ---
const VE_AVANT_WS: usize = 4 + 12; // m_forwardWS.m_data
const VE_ESSIEU_WS: usize = 24 + 12; // m_axle.m_data
const VE_IMPULSION_AVANT: usize = 44 + 12; // m_forwardImpulse.m_data
const VE_IMPULSION_COTE: usize = 64 + 12; // m_sideImpulse.m_data
const VE_RAYONS: usize = 100; // m_vehicleRaycaster
const VE_TANGAGE: usize = 104; // m_pitchControl
const VE_BRAQUAGE: usize = 108; // m_steeringValue
const VE_VITESSE_KMH: usize = 112; // m_currentVehicleSpeedKmHour
const VE_CHASSIS: usize = 116; // m_chassisBody
const VE_AXES: usize = 120; // m_indexRightAxis, m_indexUpAxis, m_indexForwardAxis
const VE_NB_ROUES: usize = 136; // m_wheelInfo.m_size
const VE_ROUES: usize = 144; // m_wheelInfo.m_data

// --- btWheelInfo (décalages depuis le début de la roue) ---
const RO_NORMALE_CONTACT: usize = 0; // m_raycastInfo.m_contactNormalWS
const RO_POINT_CONTACT: usize = 16; // m_raycastInfo.m_contactPointWS
const RO_LONGUEUR: usize = 32; // m_raycastInfo.m_suspensionLength
const RO_EN_CONTACT: usize = 84; // m_raycastInfo.m_isInContact (bool)
const RO_ATTACHE: usize = 156; // m_chassisConnectionPointCS
const RO_DIRECTION: usize = 172; // m_wheelDirectionCS
const RO_ESSIEU: usize = 188; // m_wheelAxleCS
const RO_REPOS: usize = 204; // m_suspensionRestLength1
const RO_COURSE_MAX: usize = 208; // m_maxSuspensionTravelCm
const RO_RAYON: usize = 212; // m_wheelsRadius
const RO_RAIDEUR: usize = 216; // m_suspensionStiffness
const RO_AMORT_COMPRESSION: usize = 220; // m_wheelsDampingCompression
const RO_AMORT_DETENTE: usize = 224; // m_wheelsDampingRelaxation
const RO_ADHERENCE: usize = 228; // m_frictionSlip
const RO_BRAQUAGE: usize = 232; // m_steering
const RO_ROTATION: usize = 236; // m_rotation
const RO_DELTA_ROTATION: usize = 240; // m_deltaRotation
const RO_ROULIS: usize = 244; // m_rollInfluence
const RO_FORCE_MAX: usize = 248; // m_maxSuspensionForce
const RO_MOTEUR: usize = 252; // m_engineForce
const RO_FREIN: usize = 256; // m_brake
const RO_AVANT: usize = 260; // m_bIsFrontWheel (bool)
const RO_VITESSE_SUSP: usize = 272; // m_suspensionRelativeVelocity
const RO_FORCE_SUSP: usize = 276; // m_wheelsSuspensionForce
const RO_GLISSEMENT: usize = 280; // m_skidInfo

// --- btDiscreteDynamicsWorld (décalages depuis la vtable du monde) ---
const MO_NB_OBJETS: usize = 8; // m_collisionObjects.m_size
const MO_OBJETS: usize = 16; // m_collisionObjects.m_data
const MO_PAS_DISPATCH: usize = 28; // m_dispatchInfo.m_timeStep
const MO_SOLVEUR: usize = 92; // m_solverInfo (btContactSolverInfoData)
const MO_GRAVITE: usize = 248; // m_gravity
const MO_TEMPS_LOCAL: usize = 264; // m_localTime
const MO_PAS_FIXE: usize = 268; // m_fixedTimeStep
const MO_NB_ACTIONS: usize = 280; // m_actions.m_size

/// Adresses (dans la mémoire linéaire) des structures de la voiture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Adresses {
    /// `btRigidBody` du châssis (adresse de sa vtable).
    pub corps: usize,
    /// `btDefaultMotionState` du châssis.
    pub etat_mouvement: usize,
    /// Forme de collision du châssis (`btConvexHullShape`).
    pub forme: usize,
    /// `btRaycastVehicle` (adresse de sa vtable).
    pub vehicule: usize,
    /// Premier `btWheelInfo` (les 4 roues se suivent tous les [`TAILLE_ROUE`] octets).
    pub roues: usize,
    /// `btDiscreteDynamicsWorld` (via `btDefaultVehicleRaycaster::m_dynamicsWorld`), si valide.
    pub monde: Option<usize>,
}

/// Réglages fixes d'une roue (`btWheelInfo`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReglagesRoue {
    /// m_chassisConnectionPointCS : point d'attache dans le repère du châssis (m).
    pub attache: [f32; 3],
    /// m_wheelDirectionCS : direction de la suspension (vers le bas).
    pub direction: [f32; 3],
    /// m_wheelAxleCS : essieu.
    pub essieu: [f32; 3],
    /// m_suspensionRestLength1 : longueur de suspension au repos (m).
    pub longueur_repos: f32,
    /// m_maxSuspensionTravelCm : course maximale (cm).
    pub course_max_cm: f32,
    /// m_wheelsRadius : rayon de roue (m).
    pub rayon: f32,
    /// m_suspensionStiffness : raideur (par unité de masse du châssis).
    pub raideur: f32,
    /// m_wheelsDampingCompression : amortissement quand la suspension se comprime.
    pub amortissement_compression: f32,
    /// m_wheelsDampingRelaxation : amortissement quand elle se détend.
    pub amortissement_detente: f32,
    /// m_frictionSlip : coefficient d'adhérence.
    pub adherence: f32,
    /// m_rollInfluence : influence du roulis (hauteur d'application des impulsions latérales).
    pub influence_roulis: f32,
    /// m_maxSuspensionForce : force de suspension maximale (N).
    pub force_suspension_max: f32,
    /// m_bIsFrontWheel.
    pub avant: bool,
}

/// Réglages du châssis (`btRigidBody` + forme).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReglagesCorps {
    /// 1 / m_inverseMass (kg).
    pub masse: f32,
    /// m_inverseMass.
    pub masse_inverse: f32,
    /// Diagonale du tenseur d'inertie local (inverse de m_invInertiaLocal), kg·m².
    pub inertie_locale: [f32; 3],
    /// m_invInertiaLocal.
    pub inertie_inverse_locale: [f32; 3],
    /// m_linearDamping, m_angularDamping.
    pub amortissement_lineaire: f32,
    pub amortissement_angulaire: f32,
    /// m_additionalDamping.
    pub amortissement_supplementaire: bool,
    /// m_friction, m_restitution, m_rollingFriction.
    pub frottement: f32,
    pub restitution: f32,
    pub frottement_roulement: f32,
    /// m_anisotropicFriction.
    pub frottement_anisotrope: [f32; 3],
    /// m_contactProcessingThreshold.
    pub seuil_traitement_contact: f32,
    /// m_gravity (force, N) et m_gravity_acceleration (m/s²).
    pub gravite_force: [f32; 3],
    pub gravite: [f32; 3],
    /// m_linearFactor, m_angularFactor.
    pub facteur_lineaire: [f32; 3],
    pub facteur_angulaire: [f32; 3],
    /// m_linearSleepingThreshold, m_angularSleepingThreshold.
    pub seuil_sommeil_lineaire: f32,
    pub seuil_sommeil_angulaire: f32,
    /// m_activationState1 (4 = DISABLE_DEACTIVATION).
    pub etat_activation: u32,
    /// m_collisionFlags, m_rigidbodyFlags.
    pub drapeaux_collision: u32,
    pub drapeaux_corps: u32,
    /// m_ccdSweptSphereRadius, m_ccdMotionThreshold (0 = pas de CCD).
    pub ccd_rayon: f32,
    pub ccd_seuil: f32,
    /// Forme : m_shapeType (4 = btConvexHullShape).
    pub type_forme: u32,
    /// Forme : marge de collision, échelle, boîte englobante locale (avec marge).
    pub marge: f32,
    pub echelle: [f32; 3],
    pub aabb_min: [f32; 3],
    pub aabb_max: [f32; 3],
    /// Forme : points de l'enveloppe convexe (repère du châssis, sans échelle).
    pub points_enveloppe: Vec<[f32; 3]>,
}

/// Réglages du monde (`btDiscreteDynamicsWorld` + `btContactSolverInfo`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReglagesMonde {
    /// m_gravity du monde.
    pub gravite: [f32; 3],
    /// m_localTime, m_fixedTimeStep (0 et 0 = pas variable : stepSimulation(dt, 0)).
    pub temps_local: f32,
    pub pas_fixe: f32,
    /// m_dispatchInfo.m_timeStep et m_solverInfo.m_timeStep : dernier pas interne (s).
    pub pas_dispatch: f32,
    pub pas_solveur: f32,
    /// btContactSolverInfoData.
    pub tau: f32,
    pub amortissement: f32,
    pub frottement: f32,
    pub restitution: f32,
    pub iterations: u32,
    pub reduction_erreur_max: f32,
    pub sor: f32,
    pub erp: f32,
    pub erp2: f32,
    pub cfm_global: f32,
    pub impulsion_separee: u32,
    pub seuil_penetration_impulsion_separee: f32,
    pub erp_rotation_impulsion_separee: f32,
    pub marge_lineaire: f32,
    pub facteur_demarrage_a_chaud: f32,
    pub mode_solveur: u32,
    pub seuil_restitution_repos: u32,
    pub taille_lot_min: u32,
    pub force_gyroscopique_max: f32,
    /// Nombre d'objets de collision et d'actions dans le monde.
    pub nb_objets: u32,
    pub nb_actions: u32,
}

/// Tous les réglages lus.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reglages {
    pub corps: ReglagesCorps,
    pub roues: [ReglagesRoue; 4],
    /// m_indexRightAxis, m_indexUpAxis, m_indexForwardAxis.
    pub axes: [u32; 3],
    pub monde: Option<ReglagesMonde>,
}

/// Commandes appliquées à une roue au dernier pas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CommandeRoue {
    /// m_engineForce (N).
    pub engine_force: f32,
    /// m_brake : plafond d'impulsion de freinage par pas (N·s), pas une force.
    pub brake: f32,
    /// m_steering (rad).
    pub steering: f32,
}

/// État variable d'une roue.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EtatRoue {
    pub en_contact: bool,
    pub normale_contact: [f32; 3],
    pub point_contact: [f32; 3],
    pub longueur_suspension: f32,
    pub vitesse_suspension: f32,
    pub force_suspension: f32,
    pub rotation: f32,
    pub delta_rotation: f32,
    pub glissement: f32,
    /// Impulsions de frottement du dernier pas (m_forwardImpulse, m_sideImpulse) et leurs
    /// directions (m_forwardWS, m_axle).
    pub impulsion_avant: f32,
    pub impulsion_cote: f32,
    pub direction_avant: [f32; 3],
    pub direction_essieu: [f32; 3],
}

/// État variable du châssis et du véhicule.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dynamique {
    pub position: [f32; 3],
    /// Lignes de la base de m_worldTransform.
    pub base: [[f32; 3]; 3],
    pub vitesse: [f32; 3],
    pub vitesse_angulaire: [f32; 3],
    pub force_totale: [f32; 3],
    pub couple_total: [f32; 3],
    pub revision: u32,
    pub vitesse_kmh: f32,
    pub braquage_vehicule: f32,
    pub tangage: f32,
    pub roues: [EtatRoue; 4],
}

fn f32a(m: &[u8], a: usize) -> f32 {
    match m.get(a..a + 4) {
        Some(b) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        None => f32::NAN,
    }
}

fn u32a(m: &[u8], a: usize) -> u32 {
    match m.get(a..a + 4) {
        Some(b) => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        None => 0,
    }
}

fn v3(m: &[u8], a: usize) -> [f32; 3] {
    [f32a(m, a), f32a(m, a + 4), f32a(m, a + 8)]
}

fn meme_bits(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

fn inverse(v: f32) -> f32 {
    if v != 0.0 { 1.0 / v } else { 0.0 }
}

/// Le corps de vtable `b` a-t-il l'allure du châssis à la position donnée ?
fn est_chassis(m: &[u8], b: usize, p: [f32; 3]) -> bool {
    if b + RB_MASSE_INV_VEC + 12 > m.len() {
        return false;
    }
    let o = v3(m, b + CO_ORIGINE);
    let oi = v3(m, b + CO_ORIGINE_INTERP);
    let mi = f32a(m, b + RB_MASSE_INV);
    let mv = v3(m, b + RB_MASSE_INV_VEC);
    (0..3).all(|i| meme_bits(o[i], p[i]) && meme_bits(oi[i], p[i]))
        && u32a(m, b + CO_TYPE_INTERNE) == 2
        && mi > 0.0
        && mi < 1.0
        && mv.iter().all(|&x| meme_bits(x, mi))
}

/// Le tableau de roues à l'adresse `r` a-t-il l'allure de 4 `btWheelInfo` (rayon, longueur au
/// repos et raideur positifs et raisonnables) ?
fn roues_plausibles(m: &[u8], r: usize) -> bool {
    r != 0
        && r + 4 * TAILLE_ROUE <= m.len()
        && (0..4).all(|i| {
            let w = r + i * TAILLE_ROUE;
            let (rayon, repos, raideur) = (f32a(m, w + RO_RAYON), f32a(m, w + RO_REPOS), f32a(m, w + RO_RAIDEUR));
            rayon > 0.0 && rayon < 10.0 && repos > 0.0 && repos < 10.0 && raideur > 0.0 && raideur < 1.0e6
        })
}

/// Retrouve les structures de la voiture à partir de sa position (celle de l'état officiel de
/// 227 octets, bit pour bit). Renvoie `None` si zéro ou plusieurs châssis correspondent, ou si le
/// véhicule n'est pas trouvé.
pub fn trouver(memoire: &[u8], position_voiture: [f32; 3]) -> Option<Adresses> {
    let m = memoire;
    let [x, y, z] = position_voiture.map(f32::to_bits);
    // 1. Le châssis : la position apparaît à +52 (transform monde) et +116 (interpolation).
    let mut corps = None;
    let mut a = 0;
    while a + 12 <= m.len() {
        if u32a(m, a) == x && u32a(m, a + 4) == y && u32a(m, a + 8) == z && a >= CO_ORIGINE {
            let b = a - CO_ORIGINE;
            if est_chassis(m, b, position_voiture) {
                if corps.is_some() {
                    return None; // deux voitures au même endroit
                }
                corps = Some(b);
            }
        }
        a += 4;
    }
    let corps = corps?;
    // 2. Le véhicule : un pointeur vers le châssis suivi des trois indices d'axes et d'un
    //    tableau de 4 roues.
    let cible = corps as u32;
    let mut vehicule = None;
    let mut a = VE_CHASSIS;
    while a + 32 <= m.len() {
        if u32a(m, a) == cible {
            let v = a - VE_CHASSIS;
            let axes = [u32a(m, a + 4), u32a(m, a + 8), u32a(m, a + 12)];
            let distincts = axes.iter().all(|&i| i < 3) && axes[0] != axes[1] && axes[1] != axes[2] && axes[0] != axes[2];
            if distincts && u32a(m, v + VE_NB_ROUES) == 4 && roues_plausibles(m, u32a(m, v + VE_ROUES) as usize) {
                vehicule = Some(v);
                break;
            }
        }
        a += 4;
    }
    let vehicule = vehicule?;
    let roues = u32a(m, vehicule + VE_ROUES) as usize;
    if roues == 0 || roues + 4 * TAILLE_ROUE > m.len() {
        return None;
    }
    // 3. Le monde, via le lanceur de rayons (btDefaultVehicleRaycaster : vtable, m_dynamicsWorld).
    let lanceur = u32a(m, vehicule + VE_RAYONS) as usize;
    let monde = Some(u32a(m, lanceur + 4) as usize).filter(|&w| {
        w != 0 && w + MO_NB_ACTIONS + 4 <= m.len() && {
            // le monde contient le châssis et son tableau d'actions n'est pas vide
            let n = u32a(m, w + MO_NB_OBJETS) as usize;
            let d = u32a(m, w + MO_OBJETS) as usize;
            n < 100_000 && (0..n).any(|i| u32a(m, d + 4 * i) == cible) && u32a(m, w + MO_NB_ACTIONS) >= 1
        }
    });
    Some(Adresses {
        corps,
        etat_mouvement: u32a(m, corps + RB_ETAT_MOUVEMENT) as usize,
        forme: u32a(m, corps + CO_FORME) as usize,
        vehicule,
        roues,
        monde,
    })
}

fn lire_roue(m: &[u8], r: usize) -> ReglagesRoue {
    ReglagesRoue {
        attache: v3(m, r + RO_ATTACHE),
        direction: v3(m, r + RO_DIRECTION),
        essieu: v3(m, r + RO_ESSIEU),
        longueur_repos: f32a(m, r + RO_REPOS),
        course_max_cm: f32a(m, r + RO_COURSE_MAX),
        rayon: f32a(m, r + RO_RAYON),
        raideur: f32a(m, r + RO_RAIDEUR),
        amortissement_compression: f32a(m, r + RO_AMORT_COMPRESSION),
        amortissement_detente: f32a(m, r + RO_AMORT_DETENTE),
        adherence: f32a(m, r + RO_ADHERENCE),
        influence_roulis: f32a(m, r + RO_ROULIS),
        force_suspension_max: f32a(m, r + RO_FORCE_MAX),
        avant: m.get(r + RO_AVANT).copied().unwrap_or(0) != 0,
    }
}

/// Lit tous les réglages fixes.
pub fn lire_reglages(memoire: &[u8], a: &Adresses) -> Reglages {
    let m = memoire;
    let b = a.corps;
    let f = a.forme;
    let inertie_inverse_locale = v3(m, b + RB_INERTIE_INV_LOCALE);
    let masse_inverse = f32a(m, b + RB_MASSE_INV);
    let nb_points = (u32a(m, f + FO_NB_POINTS) as usize).min(4096);
    let points = u32a(m, f + FO_POINTS) as usize;
    let corps = ReglagesCorps {
        masse: inverse(masse_inverse),
        masse_inverse,
        inertie_locale: inertie_inverse_locale.map(inverse),
        inertie_inverse_locale,
        amortissement_lineaire: f32a(m, b + RB_AMORT_LIN),
        amortissement_angulaire: f32a(m, b + RB_AMORT_ANG),
        amortissement_supplementaire: m.get(b + RB_AMORT_SUPPL).copied().unwrap_or(0) != 0,
        frottement: f32a(m, b + CO_FROTTEMENT),
        restitution: f32a(m, b + CO_RESTITUTION),
        frottement_roulement: f32a(m, b + CO_FROTTEMENT_ROULEMENT),
        frottement_anisotrope: v3(m, b + CO_FROTTEMENT_ANISO),
        seuil_traitement_contact: f32a(m, b + CO_SEUIL_CONTACT),
        gravite_force: v3(m, b + RB_GRAVITE),
        gravite: v3(m, b + RB_GRAVITE_ACC),
        facteur_lineaire: v3(m, b + RB_FACTEUR_LIN),
        facteur_angulaire: v3(m, b + RB_FACTEUR_ANG),
        seuil_sommeil_lineaire: f32a(m, b + RB_SOMMEIL_LIN),
        seuil_sommeil_angulaire: f32a(m, b + RB_SOMMEIL_ANG),
        etat_activation: u32a(m, b + CO_ACTIVATION),
        drapeaux_collision: u32a(m, b + CO_DRAPEAUX),
        drapeaux_corps: u32a(m, b + RB_DRAPEAUX),
        ccd_rayon: f32a(m, b + CO_CCD_RAYON),
        ccd_seuil: f32a(m, b + CO_CCD_SEUIL),
        type_forme: u32a(m, f + FO_TYPE),
        marge: f32a(m, f + FO_MARGE),
        echelle: v3(m, f + FO_ECHELLE),
        aabb_min: v3(m, f + FO_AABB_MIN),
        aabb_max: v3(m, f + FO_AABB_MAX),
        points_enveloppe: (0..nb_points).map(|i| v3(m, points + 16 * i)).collect(),
    };
    let roues = [0, 1, 2, 3].map(|i| lire_roue(m, a.roues + i * TAILLE_ROUE));
    let v = a.vehicule;
    let axes = [u32a(m, v + VE_AXES), u32a(m, v + VE_AXES + 4), u32a(m, v + VE_AXES + 8)];
    let monde = a.monde.map(|w| {
        let s = w + MO_SOLVEUR;
        ReglagesMonde {
            gravite: v3(m, w + MO_GRAVITE),
            temps_local: f32a(m, w + MO_TEMPS_LOCAL),
            pas_fixe: f32a(m, w + MO_PAS_FIXE),
            pas_dispatch: f32a(m, w + MO_PAS_DISPATCH),
            pas_solveur: f32a(m, s + 12),
            tau: f32a(m, s),
            amortissement: f32a(m, s + 4),
            frottement: f32a(m, s + 8),
            restitution: f32a(m, s + 16),
            iterations: u32a(m, s + 20),
            reduction_erreur_max: f32a(m, s + 24),
            sor: f32a(m, s + 28),
            erp: f32a(m, s + 32),
            erp2: f32a(m, s + 36),
            cfm_global: f32a(m, s + 40),
            impulsion_separee: u32a(m, s + 44),
            seuil_penetration_impulsion_separee: f32a(m, s + 48),
            erp_rotation_impulsion_separee: f32a(m, s + 52),
            marge_lineaire: f32a(m, s + 56),
            facteur_demarrage_a_chaud: f32a(m, s + 60),
            mode_solveur: u32a(m, s + 64),
            seuil_restitution_repos: u32a(m, s + 68),
            taille_lot_min: u32a(m, s + 72),
            force_gyroscopique_max: f32a(m, s + 76),
            nb_objets: u32a(m, w + MO_NB_OBJETS),
            nb_actions: u32a(m, w + MO_NB_ACTIONS),
        }
    });
    Reglages { corps, roues, axes, monde }
}

/// Lit les commandes de chaque roue (force moteur, frein, braquage) laissées par le dernier pas.
pub fn lire_commandes(memoire: &[u8], a: &Adresses) -> [CommandeRoue; 4] {
    [0, 1, 2, 3].map(|i| {
        let r = a.roues + i * TAILLE_ROUE;
        CommandeRoue {
            engine_force: f32a(memoire, r + RO_MOTEUR),
            brake: f32a(memoire, r + RO_FREIN),
            steering: f32a(memoire, r + RO_BRAQUAGE),
        }
    })
}

/// Lit l'état variable du châssis, du véhicule et des roues.
pub fn lire_dynamique(memoire: &[u8], a: &Adresses) -> Dynamique {
    let m = memoire;
    let b = a.corps;
    let v = a.vehicule;
    let tableau = |decalage: usize| u32a(m, v + decalage) as usize;
    let (av, es, ia, ic) = (tableau(VE_AVANT_WS), tableau(VE_ESSIEU_WS), tableau(VE_IMPULSION_AVANT), tableau(VE_IMPULSION_COTE));
    let roues = [0, 1, 2, 3].map(|i| {
        let r = a.roues + i * TAILLE_ROUE;
        EtatRoue {
            en_contact: m.get(r + RO_EN_CONTACT).copied().unwrap_or(0) != 0,
            normale_contact: v3(m, r + RO_NORMALE_CONTACT),
            point_contact: v3(m, r + RO_POINT_CONTACT),
            longueur_suspension: f32a(m, r + RO_LONGUEUR),
            vitesse_suspension: f32a(m, r + RO_VITESSE_SUSP),
            force_suspension: f32a(m, r + RO_FORCE_SUSP),
            rotation: f32a(m, r + RO_ROTATION),
            delta_rotation: f32a(m, r + RO_DELTA_ROTATION),
            glissement: f32a(m, r + RO_GLISSEMENT),
            impulsion_avant: if ia != 0 { f32a(m, ia + 4 * i) } else { 0.0 },
            impulsion_cote: if ic != 0 { f32a(m, ic + 4 * i) } else { 0.0 },
            direction_avant: if av != 0 { v3(m, av + 16 * i) } else { [0.0; 3] },
            direction_essieu: if es != 0 { v3(m, es + 16 * i) } else { [0.0; 3] },
        }
    });
    Dynamique {
        position: v3(m, b + CO_ORIGINE),
        base: [v3(m, b + CO_TRANSFORM), v3(m, b + CO_TRANSFORM + 16), v3(m, b + CO_TRANSFORM + 32)],
        vitesse: v3(m, b + RB_VITESSE),
        vitesse_angulaire: v3(m, b + RB_VITESSE_ANG),
        force_totale: v3(m, b + RB_FORCE),
        couple_total: v3(m, b + RB_COUPLE),
        revision: u32a(m, b + CO_REVISION),
        vitesse_kmh: f32a(m, v + VE_VITESSE_KMH),
        braquage_vehicule: f32a(m, v + VE_BRAQUAGE),
        tangage: f32a(m, v + VE_TANGAGE),
        roues,
    }
}

/// Tenseur d'inertie inverse dans le monde (m_invInertiaTensorWorld), lignes.
pub fn inertie_inverse_monde(memoire: &[u8], a: &Adresses) -> [[f32; 3]; 3] {
    let b = a.corps + RB_INERTIE_INV_MONDE;
    [v3(memoire, b), v3(memoire, b + 16), v3(memoire, b + 32)]
}
