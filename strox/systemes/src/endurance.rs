//! Endurance : carburant, usure des pneus, stands et filtre des commandes (port d'`apex-endurance.js` et de la partie
//! « stands » d'`apex-room.js`).
//!
//! Dans le jeu, la page calcule à chaque image le carburant et l'usure d'après l'état de la voiture, gère les stands,
//! puis dit au worker de physique ce qu'il doit laisser passer (`limites`) ; le worker filtre les commandes avant chaque
//! pas de 1 ms. Ici tout se fait au pas de 1 ms, dans la simulation : après chaque pas on met à jour carburant, usure
//! et stands (avec `dt = 1 ms`), et les limites obtenues servent au filtre du pas suivant. Le temps des stands
//! (arrêt de plus de 600 ms pour le plein, 4 s pour les pneus, 5 s de stop-and-go) est celui de la course
//! (compteur de pas), jamais l'horloge réelle.
//!
//! Les stands dépendent des données du circuit (`pit` du JSON du circuit : ligne de référence, tronçon de la voie,
//! garages), qui ne sont pas dans un fichier `.piste` : voir [`Stands`] et `SimulationJeu::definir_stands`. Sans elles,
//! la voiture n'est jamais aux stands.

use goofy_logic::natif::endurance::{self, LimitesEndurance, ReglagesEndurance};
use strox::{Commandes, Etat};

/// Total des points des trois jauges de réglage (`BUDGET`).
const POINTS: i64 = 15;
/// Maximum d'une jauge (`MAX`).
const JAUGE_MAX: i64 = 10;
/// Une jauge par défaut : équilibré.
const JAUGE_DEFAUT: i64 = 5;
/// Vitesse (km/h) sous laquelle la voiture est arrêtée aux stands (`STOPPED_KMH`).
const ARRET_KMH: f64 = 3.0;
/// Arrêt (ms) dans son box avant que le plein ne commence.
const PLEIN_APRES_MS: u32 = 600;
/// Arrêt (ms) dans son box pour des pneus neufs (`TYRE_STOP`).
const PNEUS_MS: u32 = 4000;
/// Temps (ms) passé au-dessus de la limite de la voie des stands dans une visite avant une pénalité (`OVER_GRACE`).
const TOLERANCE_MS: f64 = 2000.0;
/// Durée (ms) du stop-and-go (`STOP_GO`).
const STOP_AND_GO_MS: u32 = 5000;
/// Hauteur (m) au-dessus ou au-dessous de la voie des stands qui compte encore comme dedans (`PIT_HEIGHT`).
const HAUTEUR_STANDS: f64 = 6.0;
/// Sections (de 3 m) à chaque bout des stands où l'on ne s'arrête pas sans box à soi (`PIT_BOX_TRIM`).
const BOUT_DE_STANDS: usize = 4;
/// Profondeur (m) de la voie de travail depuis le bord extérieur, où sont les box (`BOX_DEPTH`).
const PROFONDEUR_BOX: f64 = 7.5;

/// Les trois jauges de réglage en points entiers : réservoir, moteur, pneus ; 0 à 10 chacune, 15 en tout. Les valeurs
/// invalides sont rendues valides comme le jeu le fait (`strategyOf`) : arrondies et bornées (non finies : 5), puis
/// les points en trop ou en moins pris ou donnés aux autres jauges.
pub fn jauges_valides(reservoir: f64, moteur: f64, pneus: f64) -> [f64; 3] {
    let mut u = [reservoir, moteur, pneus].map(|v| {
        let r = (v + 0.5).floor(); // `Math.round`
        if r.is_finite() { r.clamp(0.0, JAUGE_MAX as f64) as i64 } else { JAUGE_DEFAUT }
    });
    let mut somme: i64 = u.iter().sum();
    while somme != POINTS {
        let pas: i64 = if somme > POINTS { -1 } else { 1 };
        // la jauge la plus pleine quand on retire, la plus vide quand on ajoute ; la première à égalité
        let choix = (0..3).filter(|&a| if pas < 0 { u[a] > 0 } else { u[a] < JAUGE_MAX }).min_by_key(|&a| pas * u[a]);
        let Some(a) = choix else { break };
        u[a] += pas;
        somme += pas;
    }
    u.map(|v| v as f64)
}

/// Où est la voiture dans les stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneStands {
    /// Dans son box (ou, sans box à soi, au milieu des stands).
    pub dans_box: bool,
    /// Mètres le long de la voie jusqu'à son box ; `None` sans box à soi.
    pub vers_box: Option<f64>,
}

/// Les données des stands d'un circuit, celles de `pit` et de `fine` dans le JSON du circuit (outils de circuits :
/// `tools/pit_lane.js`), dans le repère du circuit (mètres, ligne de départ à l'origine).
#[derive(Clone, Debug, PartialEq)]
pub struct DonneesStands {
    /// La ligne de référence du circuit, un point par section de 3 m : `[x, z, hauteur, demi-largeur gauche, demi-largeur droite]`.
    pub fine: Vec<[f64; 5]>,
    /// Première et dernière sections de la voie des stands (`pit.lane`), la dernière pouvant être avant la première
    /// (le circuit fait la boucle).
    pub voie: [usize; 2],
    /// Les sections où la voie est à pleine largeur (`pit.full`), dans l'ordre.
    pub pleine: Vec<usize>,
    /// Le côté de la route où sont les stands : -1 (gauche) ou 1 (droite) (`pit.side`).
    pub cote: f64,
    /// Distance (m) de l'axe au fond de la voie, à défaut la face de la barrière plus 1,4 m (`pit.inner`).
    pub interieur: Option<f64>,
    /// Distance (m) de l'axe au bord extérieur de la voie (`pit.outer`).
    pub exterieur: f64,
    /// Le box du pilote : début et fin (m le long de la voie depuis sa pleine largeur, `pit.garages[k]`).
    pub garage: Option<[f64; 2]>,
    /// Origine du circuit dans le repère de la piste ; sans elle, l'origine de la route à sable, à défaut 0.
    pub origine: Option<[f64; 3]>,
}

/// Les stands d'un circuit.
#[derive(Clone, Debug)]
pub struct Stands {
    donnees: DonneesStands,
    /// Pour chaque section de la voie, mètres depuis le début de la pleine largeur (négatif avant) ; `None` hors de la voie.
    le_long: Vec<Option<f64>>,
}

impl Stands {
    /// Vérifie les données et prépare les distances le long de la voie (`alongPits`). Erreur en français si un indice
    /// sort de la ligne ou si elle est vide.
    pub fn nouveaux(donnees: DonneesStands) -> Result<Stands, String> {
        let n = donnees.fine.len();
        if n == 0 {
            return Err("stands : la ligne de référence est vide".into());
        }
        if donnees.voie.iter().chain(donnees.pleine.iter()).any(|&i| i >= n) {
            return Err(format!("stands : un indice de section dépasse la ligne ({n} points)"));
        }
        if donnees.pleine.is_empty() {
            return Err("stands : la voie à pleine largeur est vide".into());
        }
        if donnees.cote != 1.0 && donnees.cote != -1.0 {
            return Err("stands : le côté doit valoir -1 ou 1".into());
        }
        let compte = compte_voie(&donnees, n);
        let mut le_long = vec![None; n];
        let (mut d, mut debut) = (0.0, 0.0);
        for k in 0..compte {
            let i = (donnees.voie[0] + k) % n;
            let j = (i + n - 1) % n;
            if k > 0 {
                d += (donnees.fine[i][0] - donnees.fine[j][0]).hypot(donnees.fine[i][1] - donnees.fine[j][1]);
            }
            if i == donnees.pleine[0] {
                debut = d;
            }
            le_long[i] = Some(d);
        }
        for v in le_long.iter_mut().flatten() {
            *v -= debut;
        }
        Ok(Stands { donnees, le_long })
    }

    pub fn donnees(&self) -> &DonneesStands {
        &self.donnees
    }

    /// Où se trouve `position` (repère de la piste) dans les stands (`pitAt`) ; `origine` : celle du circuit si les
    /// données n'en ont pas.
    pub fn zone(&self, position: [f64; 3], origine: [f64; 3]) -> Option<ZoneStands> {
        let d = &self.donnees;
        let n = d.fine.len();
        let o = d.origine.unwrap_or(origine);
        let (x, y, z) = (position[0] - o[0], position[1] - o[1], position[2] - o[2]);
        let compte = compte_voie(d, n);
        let (mut meilleur, mut meilleure) = (0, f64::INFINITY);
        for k in 0..compte {
            let i = (d.voie[0] + k) % n;
            let carre = (d.fine[i][0] - x).powi(2) + (d.fine[i][1] - z).powi(2);
            if carre < meilleure {
                meilleure = carre;
                meilleur = i;
            }
        }
        let (a, b, f) = (d.fine[(meilleur + n - 1) % n], d.fine[(meilleur + 1) % n], d.fine[meilleur]);
        let l = match (b[0] - a[0]).hypot(b[1] - a[1]) {
            l if l == 0.0 => 1.0,
            l => l,
        };
        // mètres de l'axe vers les stands, et le long de la route (au-delà : hors de la voie)
        let u = ((x - f[0]) * -(b[1] - a[1]) + (z - f[1]) * (b[0] - a[0])) / l * d.cote;
        let devant = ((x - f[0]) * (b[0] - a[0]) + (z - f[1]) * (b[1] - a[1])) / l;
        let demi = f[if d.cote < 0.0 { 3 } else { 4 }];
        let interieur = d.interieur.unwrap_or((if demi != 0.0 { demi } else { 7.5 }) + 1.4);
        if devant.abs() > 3.0 || (y - f[2]).abs() > HAUTEUR_STANDS || u < interieur - 0.5 || u > d.exterieur + 0.6 {
            return None;
        }
        let Some(garage) = d.garage else {
            // pas de box à soi : n'importe où le long des stands, sauf à leurs bouts
            let k = d.pleine.iter().position(|&i| i == meilleur);
            let au_milieu = k.is_some_and(|k| k >= BOUT_DE_STANDS && k + BOUT_DE_STANDS < d.pleine.len());
            return Some(ZoneStands { dans_box: au_milieu, vers_box: None });
        };
        let le_long = self.le_long[meilleur].unwrap_or(f64::NAN) + devant;
        let vers_box = (garage[0] + garage[1]) / 2.0 - le_long;
        let dans_box = le_long >= garage[0] + 0.5 && le_long <= garage[1] - 0.5 && u >= d.exterieur - PROFONDEUR_BOX;
        Some(ZoneStands { dans_box, vers_box: Some(vers_box) })
    }
}

/// Nombre de sections de la voie : de `voie[0]` à `voie[1]`, en bouclant.
fn compte_voie(d: &DonneesStands, n: usize) -> usize {
    let (a, b) = (d.voie[0] as i64, d.voie[1] as i64);
    let n = n as i64;
    (((b - a) % n + n) % n + 1) as usize
}

/// Ce que la voiture en endurance a de plus, lisible depuis l'extérieur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EtatEndurance {
    /// Carburant restant (litres).
    pub carburant: f64,
    /// Capacité du réservoir (litres).
    pub reservoir: f64,
    /// Usure des pneus : 0 neufs, 1 usés.
    pub usure: f64,
    /// Réservoir vide : la voiture rentre en rampant.
    pub a_sec: bool,
    /// Dans la voie des stands.
    pub aux_stands: bool,
    /// Dans la voie des stands, au-dessus de la limite de 100 km/h.
    pub trop_vite_stands: bool,
    /// Stop-and-go encore à purger.
    pub penalites: u32,
}

/// L'endurance d'une voiture : réglages, carburant, usure, stands.
pub struct EnduranceJeu {
    reglages: ReglagesEndurance,
    carburant: f64,
    usure: f64,
    limites: LimitesEndurance,
    /// Position au pas précédent, pour la distance parcourue (usure) : `None` avant le premier pas.
    derniere: Option<[f64; 3]>,
    /// Position au pas précédent côté physique (vitesse du filtre) : `None` avant le premier pas.
    derniere_physique: Option<[f64; 3]>,
    vitesse: f64,
    pneus_neufs: bool,
    dans_la_voie: bool,
    /// Millisecondes passées au-dessus de la limite dans cette visite.
    depassement: f64,
    signale: bool,
    penalites: u32,
    /// Pas d'où la voiture est arrêtée dans son box (plein, pneus) et d'où elle purge un stop-and-go.
    arret_depuis: Option<u32>,
    purge_depuis: Option<u32>,
    aux_stands: bool,
    trop_vite: bool,
}

impl EnduranceJeu {
    /// Une voiture au départ avec le réservoir plein et des pneus neufs. `rythme` : 1 pour la course de référence de 15
    /// minutes, `15 / minutes` pour une course plus courte (le jeu brûle et use d'autant plus vite).
    pub fn nouvelle(reglages: ReglagesEndurance, rythme: f64) -> EnduranceJeu {
        let reglages = ReglagesEndurance { consommation: reglages.consommation * rythme, usure: reglages.usure * rythme, ..reglages };
        EnduranceJeu {
            carburant: reglages.reservoir,
            usure: 0.0,
            limites: endurance::limites(false, false, 0.0, reglages.gaz, reglages.fatigue_freins),
            reglages,
            derniere: None,
            derniere_physique: None,
            vitesse: 0.0,
            pneus_neufs: false,
            dans_la_voie: false,
            depassement: 0.0,
            signale: false,
            penalites: 0,
            arret_depuis: None,
            purge_depuis: None,
            aux_stands: false,
            trop_vite: false,
        }
    }

    pub fn etat(&self) -> EtatEndurance {
        EtatEndurance {
            carburant: self.carburant,
            reservoir: self.reglages.reservoir,
            usure: self.usure,
            a_sec: self.carburant <= 0.0,
            aux_stands: self.aux_stands,
            trop_vite_stands: self.trop_vite,
            penalites: self.penalites,
        }
    }

    /// Le filtre des commandes avant un pas (`ApexEndurance.controls`) ; `frames` : pas déjà joués.
    pub fn filtrer(&self, c: Commandes, frames: u32) -> Commandes {
        let f = endurance::controles(
            endurance::Commandes { haut: c.haut, droite: c.droite, bas: c.bas, gauche: c.gauche },
            f64::from(frames),
            self.vitesse,
            &self.limites,
        );
        Commandes { haut: f.haut, droite: f.droite, bas: f.bas, gauche: f.gauche, reset: c.reset }
    }

    /// Après un pas : la vitesse que le filtre utilisera (`afterStep` du worker), puis ce que fait la page à chaque image avec
    /// `dt` = 1 ms (`frame`) : carburant, usure, stands, limites du pas suivant. `brutes` : les commandes du pilote avant
    /// les filtres ; `zone` : où est la voiture dans les stands (`None` hors des stands ou sans données).
    pub fn apres_pas(&mut self, brutes: Commandes, etat: &Etat, zone: Option<ZoneStands>) {
        let p = etat.position.map(f64::from);
        // la vitesse de la physique : le déplacement d'un pas (0 au premier pas, 0 pour une réapparition)
        let deplace = self.derniere_physique.map_or(0.0, |d| goofy_logic::natif::distance3(p, d));
        self.vitesse = endurance::vitesse(deplace);
        self.derniere_physique = Some(p);

        let kmh = f64::from(etat.vitesse_kmh).abs();
        let metres = self.derniere.map_or(0.0, |d| goofy_logic::natif::distance3(p, d));
        self.derniere = Some(p);
        self.carburant = endurance::carburant(self.carburant, brutes.haut, self.reglages.consommation, 1.0);
        self.usure = endurance::usure_pneus(self.usure, metres, kmh, brutes.bas, brutes.gauche, brutes.droite, 1.0, self.reglages.usure);

        // la limite de vitesse de la voie des stands : TOLERANCE_MS au-dessus dans une visite, et un stop-and-go est dû
        let maintenant = etat.pas;
        let dans_la_voie = zone.is_some();
        if dans_la_voie && !self.dans_la_voie {
            self.depassement = 0.0;
            self.signale = false;
        }
        self.dans_la_voie = dans_la_voie;
        let trop_vite = dans_la_voie && endurance::trop_vite(kmh);
        if trop_vite {
            self.depassement += 1.0;
            if self.depassement >= TOLERANCE_MS && !self.signale {
                self.signale = true;
                self.penalites += 1;
            }
        }
        // l'arrêt dans son box : le stop-and-go d'abord, puis le plein et les pneus
        let mut retenue = false;
        if zone.is_some_and(|z| z.dans_box) && kmh < ARRET_KMH {
            if self.penalites > 0 {
                let depuis = *self.purge_depuis.get_or_insert(maintenant);
                retenue = true;
                if maintenant - depuis >= STOP_AND_GO_MS {
                    self.penalites -= 1;
                    self.purge_depuis = None;
                    retenue = self.penalites > 0;
                }
                self.arret_depuis = None;
            } else {
                let depuis = *self.arret_depuis.get_or_insert(maintenant);
                let arret = maintenant - depuis;
                if arret > PLEIN_APRES_MS {
                    self.carburant = endurance::plein(self.carburant, self.reglages.reservoir, 1.0);
                }
                if arret >= PNEUS_MS && !self.pneus_neufs {
                    self.usure = 0.0;
                    self.pneus_neufs = true;
                }
            }
        } else {
            self.arret_depuis = None;
            self.purge_depuis = None;
            if !dans_la_voie {
                self.pneus_neufs = false;
            }
        }
        self.aux_stands = dans_la_voie;
        self.trop_vite = trop_vite;
        self.limites = endurance::limites(self.carburant <= 0.0, retenue, self.usure, self.reglages.gaz, self.reglages.fatigue_freins);
    }
}
