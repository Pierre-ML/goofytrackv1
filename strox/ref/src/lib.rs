//! Banc d'essai du moteur physique d'origine de PolyTrack (wasm Bullet), rejoué sous wasmtime
//! grâce à `polysim` (copie vendue dans `vendor/polysim`, avec accès à la mémoire du wasm).
//!
//! Un [`Banc`] fait avancer la voiture d'un pas de 1 ms à la fois. Après chaque pas, on peut lire
//! l'état décodé ([`EtatDecode`]) et toute la mémoire linéaire du wasm ([`Banc::memoire`]) : c'est
//! par là qu'un autre module peut lire les structures internes de Bullet.

pub mod analyse;
pub mod comparaison;
pub mod geometrie;
pub mod octets;
pub mod pilote;
pub mod pistes;
pub mod scenarios;
pub mod sonde;

// `crate::data_reader` : les modules de polysim inclus par `geometrie` y font référence.
pub use polysim::data_reader;

use std::path::Path;

use anyhow::{Context, Result};
use polysim::{
    physics::{PolyTrackPhysics, create_engine},
    simulation::{CarState, PlayerController, PreparedTrack, SimulationWorker},
};

/// Les 5 commandes booléennes d'un pas : `up`, `right`, `down`, `left`, `reset`.
pub type Commandes = PlayerController;

/// État officiel de la voiture, décodé depuis le tampon de 227 octets.
pub type EtatDecode = CarState;

/// Durée d'un pas de simulation, en secondes.
pub const DT: f64 = 0.001;

/// Taille du tampon d'état officiel (4 octets d'identifiant de voiture + l'état).
pub const TAILLE_ETAT: usize = 227;

/// Identifiant de la voiture unique du banc.
const ID_VOITURE: u32 = 0;

/// Une voiture sur une piste, dans une instance du wasm.
pub struct Banc {
    worker: SimulationWorker,
    pas: u64,
}

impl Banc {
    /// Charge le wasm (`chemin_wasm`), prépare la piste (code d'export PolyTrack `PolyTrack24…`)
    /// et pose la voiture au départ. Aucun pas n'est encore joué.
    pub fn nouveau(chemin_wasm: &Path, code_piste: &str) -> Result<Self> {
        let moteur = create_engine();
        let chemin = chemin_wasm
            .to_str()
            .context("chemin du wasm non UTF-8")?;
        let (physique, _module) = PolyTrackPhysics::from_file(&moteur, chemin)
            .with_context(|| format!("chargement de {}", chemin_wasm.display()))?;
        let piste = PreparedTrack::from_export_string(code_piste.trim())
            .context("décodage du code de la piste")?;
        let mut worker = SimulationWorker::new(physique, piste)?;
        worker.init()?;
        worker.create_car(ID_VOITURE)?;
        Ok(Self { worker, pas: 0 })
    }

    /// Joue un pas de 1 ms avec ces commandes et renvoie l'état décodé.
    pub fn pas(&mut self, commandes: Commandes) -> Result<EtatDecode> {
        self.worker.set_car_controls(ID_VOITURE, commandes)?;
        let etat = self.worker.update_car(ID_VOITURE)?;
        self.pas += 1;
        Ok(etat)
    }

    /// Joue un pas, puis appelle `rappel(mémoire du wasm, état décodé)` avant de rendre la main.
    pub fn pas_avec<F: FnMut(&[u8], &EtatDecode)>(
        &mut self,
        commandes: Commandes,
        mut rappel: F,
    ) -> Result<EtatDecode> {
        let etat = self.pas(commandes)?;
        rappel(self.memoire(), &etat);
        Ok(etat)
    }

    /// Mémoire linéaire complète du wasm, en lecture seule, telle qu'après le dernier pas.
    ///
    /// La tranche emprunte le banc : elle ne vit que jusqu'au prochain pas. Les adresses des
    /// structures Bullet sont des index dans cette tranche (le wasm est en 32 bits).
    pub fn memoire(&self) -> &[u8] {
        self.worker.memory()
    }

    /// Adresse, dans [`Banc::memoire`], du tampon d'état de 227 octets.
    pub fn adresse_etat(&self) -> usize {
        self.worker.state_buffer_ptr()
    }

    /// Les 227 octets bruts de l'état officiel après le dernier pas.
    pub fn etat_brut(&self) -> &[u8] {
        let a = self.adresse_etat();
        &self.memoire()[a..a + TAILLE_ETAT]
    }

    /// Nombre de pas joués depuis le départ.
    pub fn pas_joues(&self) -> u64 {
        self.pas
    }
}
