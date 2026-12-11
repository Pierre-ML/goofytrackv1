// Strox, moteur physique de GoofyTrack.
// Copyright (c) 2026 Pierre Mouilleseaux Lhuillier (Shyn), développeur principal.
// Libre d'utilisation et de modification, à condition de citer le développeur principal : voir strox/LICENSE
// (et strox/AUTRES-LICENCES.md pour le code de Bullet et de musl porté ici).

//! Moteur physique de la voiture de GoofyTrack, en Rust pur (std seule, f32 comme Bullet).
//!
//! Réécriture du moteur d'origine de PolyTrack 0.6.3 (wasm Bullet 2.82 : `btRaycastVehicle`,
//! `btRigidBody`, `btSequentialImpulseConstraintSolver`, GJK, `btPersistentManifold`) à partir
//! du code source ouvert de Bullet, avec les réglages et les lois de commande mesurés dans le
//! moteur d'origine (`strox/ref/REGLAGES.md`).
//!
//! Aucune horloge, aucun aléatoire : la seule entrée est la suite des commandes, un appel de
//! [`Simulation::pas`] = un pas de 1 ms (réglable via [`Reglages::pas_de_temps`]).
//!
//! ```
//! use strox::{Commandes, Piste, Simulation};
//! let mut piste = Piste::nouvelle();
//! piste.ajouter_sol(0.0, 1.0);
//! let mut sim = Simulation::nouvelle(piste, [0.0, 0.14, 0.0], [0.0, 0.0, 0.0, 1.0]);
//! for _ in 0..1000 {
//!     sim.pas(Commandes { haut: true, ..Default::default() });
//! }
//! assert!(sim.etat().vitesse_kmh > 50.0);
//! ```

pub mod collision;
pub mod coque;
pub mod corps;
pub mod maths;
pub mod piste;
pub mod reglages;
pub mod solveur;
pub mod vehicule;

pub use piste::{MaillagePiece, Piste};
pub use reglages::{Reglages, ReglagesRoue};

use collision::{Contacts, Manifold};
use coque::Coque;
use corps::Corps;
use maths::{GRAND, Quaternion, Transform, V3};
use vehicule::Vehicule;

/// Vecteur (x, y, z), repère monde du jeu (y vers le haut).
pub type Vec3 = [f32; 3];
/// Quaternion (x, y, z, w).
pub type Quat = [f32; 4];

/// Les 5 commandes tout-ou-rien d'un pas.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Commandes {
    pub haut: bool,
    pub droite: bool,
    pub bas: bool,
    pub gauche: bool,
    pub reset: bool,
}

/// État de la voiture après un pas.
#[derive(Clone, Debug, Default)]
pub struct Etat {
    /// Nombre de pas joués (1 après le premier appel).
    pub pas: u32,
    /// Centre de masse = position de l'état officiel du jeu.
    pub position: Vec3,
    pub rotation: Quat,
    /// m/s, repère monde (vitesse du corps à la fin du pas, impulsions des roues comprises).
    pub vitesse_lineaire: Vec3,
    /// rad/s, repère monde.
    pub vitesse_angulaire: Vec3,
    /// Comme `speedKmh` du jeu : 3,6·|v| avant les impulsions des roues, négative en marche arrière.
    pub vitesse_kmh: f32,
    /// Roues 0, 1 avant, 2, 3 arrière.
    pub contacts: [bool; 4],
    /// Longueur de suspension (`wheelSuspensionLength` du jeu ; 0,12 sans contact).
    pub suspension: [f32; 4],
    /// Angle de braquage des roues avant (`steering` du jeu), rad, positif à gauche.
    pub braquage: f32,
    /// Feux stop : « bas » freine (et ne fait pas reculer) à ce pas (`brakeLightEnabled` du jeu).
    pub feu_stop: bool,
}

/// Une voiture sur une piste.
pub struct Simulation {
    reglages: Reglages,
    piste: Piste,
    coque: Coque,
    corps: Corps,
    vehicule: Vehicule,
    /// Un jeu de points de contact par objet de la piste (existe tant que les boîtes se recoupent),
    /// rangés comme dans le répartiteur de Bullet.
    manifolds: Contacts,
    depart: Transform,
    pas: u32,
    /// Consigne de braquage s ∈ [−1, 1].
    consigne: f32,
    braquage: f32,
    contacts_precedents: [bool; 4],
    /// « bas » a freiné au dernier pas (feux stop).
    freine: bool,
    /// Minuteries du jeu (s) : temps consécutif sans roue au sol, et coupure de la poussée.
    temps_en_l_air: f32,
    temps_coupure: f32,
}

impl Simulation {
    /// `position`/`rotation` : transform de départ tel que le jeu le passe à `createCarModel`.
    /// Le moteur d'origine l'utilise tel quel comme transform du centre de masse (mesuré : la
    /// position de l'état officiel après le premier pas vaut y − 9,82e−6, le décalage de masse
    /// étant déjà dans les points de la coque et des roues).
    pub fn nouvelle(piste: Piste, position: Vec3, rotation: Quat) -> Simulation {
        Self::avec_reglages(piste, position, rotation, Reglages::default())
    }

    pub fn avec_reglages(piste: Piste, position: Vec3, rotation: Quat, reglages: Reglages) -> Simulation {
        let depart = Transform::new(Quaternion::new(rotation[0], rotation[1], rotation[2], rotation[3]), V3::de(position));
        let coque = Coque::nouvelle(&reglages.points_coque, reglages.marge_coque);
        let corps = Corps::nouveau(
            depart,
            reglages.masse,
            V3::de(reglages.inertie_inverse_locale),
            V3::de(reglages.gravite),
            reglages.amortissement_lineaire,
            reglages.amortissement_angulaire,
        );
        let vehicule = Vehicule::nouveau(&reglages.roues, &depart);
        let manifolds = Contacts::nouveau(piste.objets.len());
        Simulation {
            reglages,
            piste,
            coque,
            corps,
            vehicule,
            manifolds,
            depart,
            pas: 0,
            consigne: 0.0,
            braquage: 0.0,
            contacts_precedents: [false; 4],
            temps_en_l_air: 0.0,
            temps_coupure: 0.0,
            freine: false,
        }
    }

    pub fn reglages(&self) -> &Reglages {
        &self.reglages
    }

    /// Change le point de réapparition utilisé par la commande `reset`.
    pub fn definir_reapparition(&mut self, position: Vec3, rotation: Quat) {
        self.depart = Transform::new(Quaternion::new(rotation[0], rotation[1], rotation[2], rotation[3]), V3::de(position));
    }

    /// Replace la voiture au point de réapparition, immobile, roues droites.
    pub fn replacer(&mut self) {
        let r = &self.reglages;
        self.corps = Corps::nouveau(self.depart, r.masse, V3::de(r.inertie_inverse_locale), V3::de(r.gravite), r.amortissement_lineaire, r.amortissement_angulaire);
        self.vehicule = Vehicule::nouveau(&r.roues, &self.depart);
        self.manifolds.vider();
        self.consigne = 0.0;
        self.braquage = 0.0;
        self.contacts_precedents = [false; 4];
        self.temps_en_l_air = 0.0;
        self.temps_coupure = 0.0;
    }

    /// Repart de zéro : voiture au point de réapparition et compteur de pas à 0, comme une simulation neuve
    /// (contrairement à [`Simulation::replacer`], qui garde le compteur : c'est le `reset` du jeu).
    pub fn recommencer(&mut self) {
        self.replacer();
        self.pas = 0;
        self.freine = false;
    }

    /// Joue un pas avec ces commandes et renvoie l'état.
    pub fn pas(&mut self, commandes: Commandes) -> Etat {
        if commandes.reset {
            // Non mesuré dans le moteur d'origine (pas de point de passage sur les pistes d'essai) :
            // on replace la voiture au départ, puis le pas se joue normalement.
            self.replacer();
        }
        self.commandes(commandes);
        self.monde();
        self.contacts_precedents = [0, 1, 2, 3].map(|i| self.vehicule.roues.get(i).is_some_and(|r| r.en_contact));
        self.pas += 1;
        self.etat()
    }

    /// Lois de commande du jeu (mesurées) : moteur, frein, marche arrière, braquage, aide au
    /// contre-braquage, appui aérodynamique (appliqué en premier).
    fn commandes(&mut self, c: Commandes) {
        let r = &self.reglages;
        let v = self.vehicule.vitesse_kmh;
        // Appui aérodynamique, selon le bas du châssis. Il est appliqué AVANT le calcul de l'aide :
        // l'aide lit la vitesse après l'impulsion d'appui (égalité au bit près sur Spa, où la
        // voiture penche ; sur la piste plate l'appui est vertical et l'ordre ne se voit pas).
        if r.appui != 0.0 {
            // Axes haut et avant du châssis : colonnes de la matrice de l'orientation publiée par le
            // jeu (`rotation_publiee`), comme pour l'aide. Avec les colonnes de la base, un ulp
            // d'écart apparaît dès que la voiture penche (premier écart au pas 1388 sur Spa en
            // accélération, 6682 avec l'orientation publiée).
            let axes = maths::Mat3::depuis_quaternion(rotation_publiee(&self.corps.transform));
            let haut = axes.colonne(1);
            // Loi exacte (égalité au bit près avec l'original) : avant le pas de Bullet, le jeu
            // donne au châssis l'impulsion centrale (haut·|v_long|)·(−appui·dt), où v_long est la
            // vitesse le long de l'axe avant du châssis (la composante verticale et latérale ne
            // compte pas). L'impulsion passe ensuite par l'amortissement avec le reste de la
            // vitesse, d'où le rapport 49,995 mesuré.
            let avant = axes.colonne(2);
            let v_long = avant.dot(self.corps.vitesse).abs();
            let impulsion = (haut * v_long) * (-r.appui * r.pas_de_temps);
            self.corps.vitesse += impulsion * self.corps.masse_inverse;
        }
        // Contacts laissés par le pas précédent : tous faux avant le premier lancer de rayons,
        // d'où le frein au tout premier pas.
        let en_l_air = !self.contacts_precedents.iter().any(|x| *x);
        // Amortissement angulaire renforcé quand on freine en l'air (règle du jeu, mesurée : « bas »
        // sans roue au sol au pas précédent ; « haut », « gauche », rien : amortissement normal).
        self.corps.amortissement_angulaire = if en_l_air && c.bas { r.amortissement_angulaire_frein_en_l_air } else { r.amortissement_angulaire };
        let dt = r.pas_de_temps;
        if en_l_air {
            self.temps_en_l_air = (self.temps_en_l_air + dt).min(r.duree_coupure_moteur);
            if self.temps_en_l_air >= r.duree_coupure_moteur {
                self.temps_coupure = r.duree_coupure_moteur;
            }
        } else {
            self.temps_en_l_air = 0.0;
            self.temps_coupure = (self.temps_coupure - dt).max(0.0);
        }
        let poussee = if self.temps_coupure > 0.0 { 0.0 } else { r.force_moteur };
        let freine = c.bas && (v > r.seuil_frein_kmh || en_l_air);
        self.freine = freine;
        let (frein, moteur) = if freine {
            (r.frein, if c.haut { poussee } else { 0.0 })
        } else if c.bas {
            (0.0, -r.force_marche_arriere * (1.0f32).min(1.0 + v / r.echelle_marche_arriere))
        } else if c.haut {
            (0.0, poussee)
        } else {
            (0.0, 0.0)
        };
        let cible = (c.gauche as i32 - c.droite as i32) as f32;
        self.consigne += (cible - self.consigne).clamp(-r.vitesse_braquage, r.vitesse_braquage);
        // Angle max : le jeu divise par la puissance (155 / v^1,55), avec le powf de musl ; la
        // forme 155·v^−1,55 donne un ulp d'écart sur un tiers des pas.
        let angle_max = r.braquage_a / maths::musl::powf(v.abs().max(r.braquage_vitesse_min), -r.braquage_exposant);
        let base = self.consigne * angle_max;
        let roues = self.contacts_precedents;
        // Condition mesurée (REGLAGES §6.1) : au moins une roue avant au sol au pas précédent.
        let contact_ok = roues[0] || roues[1];
        let aide = if v > 0.0 && contact_ok {
            // Angle de dérive, calculé comme dans l'original : atan2f(vlong, −vlat) − π/2, le π/2
            // étant un double. En ligne droite il reste donc f32(π/2) − π/2 = 4,371139e−8 rad
            // (mesuré, constant), et l'angle vaut toujours ≈ −π quand le châssis recule
            // (vlong < 0), quel que soit le signe de vlat.
            // Vitesse locale par la matrice de l'orientation publiée par le jeu au pas précédent
            // (`rotation_publiee`), pas par la base du corps : un ulp d'écart sinon.
            let locale = maths::Mat3::depuis_quaternion(rotation_publiee(&self.corps.transform)).transposee().mul_v(self.corps.vitesse);
            let derive = (f64::from(maths::musl::atan2f(locale.z, -locale.x)) - core::f64::consts::FRAC_PI_2) as f32;
            (derive * (1.0f32).min(v / r.aide_vitesse_pleine)).clamp(-r.aide_max, r.aide_max)
        } else {
            0.0
        };
        let angle = if base * aide <= 0.0 {
            base + aide
        } else if base.abs() >= aide.abs() {
            base
        } else {
            aide
        };
        self.braquage = angle;
        for roue in &mut self.vehicule.roues {
            roue.frein = frein;
            roue.force_moteur = if roue.r.motrice { moteur } else { 0.0 };
            roue.braquage = if roue.r.avant { angle } else { 0.0 };
        }
    }

    /// `stepSimulation(dt, 0)` : un pas interne de Bullet.
    fn monde(&mut self) {
        let dt = self.reglages.pas_de_temps;
        // applyGravity
        let g = self.corps.force_gravite;
        self.corps.force_centrale(g);
        // predictUnconstraintMotion : amortissement
        self.corps.amortir(dt);
        // détection des contacts de la coque
        self.collisions();
        let mut liste: Vec<&mut Manifold> = self.manifolds.ordre_solveur();
        solveur::resoudre(&mut self.corps, &mut liste, &self.reglages);
        self.corps.integrer(dt);
        self.vehicule.mettre_a_jour(&mut self.corps, &self.piste, dt);
        self.corps.effacer_forces();
    }

    fn collisions(&mut self) {
        let seuil_traitement = self.reglages.seuil_traitement_contact.min(GRAND);
        collision::detecter(&self.coque, &self.corps.transform, &self.piste, &mut self.manifolds, self.reglages.frottement_coque, seuil_traitement);
    }

    /// État courant (celui renvoyé par le dernier [`Simulation::pas`]).
    pub fn etat(&self) -> Etat {
        let t = &self.corps.transform_interpolation;
        let q = rotation_publiee(t);
        let mut contacts = [false; 4];
        let mut suspension = [0.0; 4];
        for (i, r) in self.vehicule.roues.iter().take(4).enumerate() {
            contacts[i] = r.en_contact;
            suspension[i] = r.longueur_suspension;
        }
        Etat {
            pas: self.pas,
            position: t.origine.tab(),
            rotation: q.tab(),
            vitesse_lineaire: self.corps.vitesse.tab(),
            vitesse_angulaire: self.corps.vitesse_angulaire.tab(),
            vitesse_kmh: self.vehicule.vitesse_kmh,
            contacts,
            suspension,
            braquage: self.braquage,
            feu_stop: self.freine,
        }
    }

    /// Accès en lecture au véhicule (roues, impulsions) pour l'analyse.
    pub fn vehicule(&self) -> &Vehicule {
        &self.vehicule
    }

    /// Accès en lecture au châssis pour l'analyse.
    pub fn corps(&self) -> &Corps {
        &self.corps
    }

    /// Accès en écriture au châssis, pour les effets ajoutés entre deux pas (le contact voiture contre
    /// voiture du mod modifie les vitesses, comme il le fait dans la mémoire de Bullet).
    pub fn corps_mut(&mut self) -> &mut Corps {
        &mut self.corps
    }

    /// Accès en lecture aux contacts de la coque (un manifold par objet de la piste proche, dans
    /// l'ordre du répartiteur de Bullet).
    pub fn manifolds(&self) -> impl Iterator<Item = &Manifold> {
        self.manifolds.iter()
    }
}

/// Orientation que le jeu publie (quaternion de l'état officiel) et qu'il réutilise au pas suivant
/// pour l'aide au contre-braquage et l'appui. Elle vient de l'état de mouvement
/// (`btDefaultMotionState`) : `synchronizeSingleMotionState` intègre la transform d'interpolation sur
/// une durée nulle (`m_localTime` = 0), ce qui normalise `getRotation()` de la base puis le remet en
/// matrice (`setRotation`) ; le jeu relit ensuite le quaternion de cette matrice (`getRotation`).
/// Vérifié au bit près sur Spa (accélération, 1 500 pas : 0 écart, contre 527 sans ce détour).
pub fn rotation_publiee(t: &Transform) -> Quaternion {
    maths::Mat3::depuis_quaternion(t.rotation().normalise()).rotation()
}

#[cfg(test)]
mod tests;
