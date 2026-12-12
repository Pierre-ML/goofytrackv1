//! Replay d'une course : les commandes jouées pas à pas, avec de quoi vérifier qu'on les rejoue sur la bonne piste.
//!
//! Strox est déterministe : les mêmes commandes sur la même piste redonnent la même course au bit près. Un
//! replay ne garde donc que les commandes (compressées en plages), la clé et l'empreinte de la piste, et, pour
//! l'affichage, le pas d'arrivée et les pas de franchissement des points de passage (ils se recalculent au rejeu).
//!
//! Format binaire (little-endian) :
//!
//! - `"GTRP"`, version `u16` (= [`VERSION`]) ;
//! - clé de la piste : longueur `u16` + octets UTF-8 ;
//! - empreinte de la piste : `u64` ([`empreinte`]) ;
//! - pas d'arrivée : `u8` (0 : aucune, 1 : présente) puis `u32` si présente ;
//! - passages : nombre `u32` puis un `u32` par point de passage ;
//! - plages de commandes : nombre `u32` puis, pour chaque plage, nombre de pas `u32` (au moins 1) et octet de
//!   commandes (bits : [`HAUT`], [`DROITE`], [`BAS`], [`GAUCHE`], [`RESET`]).

use strox::Commandes;

/// Version du format écrite et seule acceptée.
pub const VERSION: u16 = 1;

/// Nombre de pas maximal d'un replay (environ 2 h 46 de course à 1 ms), contre les fichiers truqués.
pub const PAS_MAX: usize = 10_000_000;

pub const HAUT: u8 = 1;
pub const DROITE: u8 = 2;
pub const BAS: u8 = 4;
pub const GAUCHE: u8 = 8;
pub const RESET: u8 = 16;

/// Les commandes d'un pas en un octet.
pub fn commandes_en_octet(c: Commandes) -> u8 {
    [(c.haut, HAUT), (c.droite, DROITE), (c.bas, BAS), (c.gauche, GAUCHE), (c.reset, RESET)].iter().filter(|(v, _)| *v).fold(0, |o, (_, b)| o | b)
}

/// L'octet de commandes en commandes (les bits hors des cinq premiers sont ignorés).
pub fn octet_en_commandes(o: u8) -> Commandes {
    Commandes { haut: o & HAUT != 0, droite: o & DROITE != 0, bas: o & BAS != 0, gauche: o & GAUCHE != 0, reset: o & RESET != 0 }
}

/// FNV-1a 64 bits des octets d'un fichier `.piste`.
pub fn empreinte(octets: &[u8]) -> u64 {
    octets.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &o| (h ^ u64::from(o)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Une course enregistrée.
#[derive(Clone, Debug, PartialEq)]
pub struct Replay {
    pub cle_piste: String,
    pub empreinte_piste: u64,
    /// Les commandes de chaque pas joué, dans l'ordre.
    pub commandes: Vec<Commandes>,
    pub pas_arrivee: Option<u32>,
    /// Pour chaque point de passage franchi, le compteur de pas à son franchissement.
    pub passages: Vec<u32>,
}

impl Replay {
    pub fn en_octets(&self) -> Vec<u8> {
        let mut o = Vec::new();
        o.extend_from_slice(b"GTRP");
        o.extend_from_slice(&VERSION.to_le_bytes());
        // la clé est tronquée sur une frontière de caractère si elle dépasse 65 535 octets
        let mut n = self.cle_piste.len().min(usize::from(u16::MAX));
        while !self.cle_piste.is_char_boundary(n) {
            n -= 1;
        }
        o.extend_from_slice(&(n as u16).to_le_bytes());
        o.extend_from_slice(&self.cle_piste.as_bytes()[..n]);
        o.extend_from_slice(&self.empreinte_piste.to_le_bytes());
        match self.pas_arrivee {
            Some(p) => {
                o.push(1);
                o.extend_from_slice(&p.to_le_bytes());
            }
            None => o.push(0),
        }
        o.extend_from_slice(&(self.passages.len() as u32).to_le_bytes());
        for p in &self.passages {
            o.extend_from_slice(&p.to_le_bytes());
        }
        let mut plages: Vec<(u32, u8)> = Vec::new();
        for &c in &self.commandes {
            let b = commandes_en_octet(c);
            match plages.last_mut() {
                Some((n, dernier)) if *dernier == b && *n < u32::MAX => *n += 1,
                _ => plages.push((1, b)),
            }
        }
        o.extend_from_slice(&(plages.len() as u32).to_le_bytes());
        for (n, b) in plages {
            o.extend_from_slice(&n.to_le_bytes());
            o.push(b);
        }
        o
    }

    /// Lit un replay ; refuse un fichier tronqué, d'une autre version, avec des octets en trop ou incohérent.
    pub fn depuis_octets(o: &[u8]) -> Result<Replay, String> {
        let mut l = Lecteur { o, i: 0 };
        if l.prendre(4)? != b"GTRP" {
            return Err("ce n'est pas un replay (en-tête « GTRP » absent)".into());
        }
        let version = l.u16()?;
        if version != VERSION {
            return Err(format!("version de replay {version} non prise en charge (attendue : {VERSION})"));
        }
        let n = usize::from(l.u16()?);
        let cle_piste = String::from_utf8(l.prendre(n)?.to_vec()).map_err(|_| "clé de piste invalide (UTF-8)".to_string())?;
        let empreinte_piste = l.u64()?;
        let pas_arrivee = match l.u8()? {
            0 => None,
            1 => Some(l.u32()?),
            v => return Err(format!("indicateur d'arrivée invalide ({v})")),
        };
        let nombre = l.u32()? as usize;
        // chaque passage prend 4 octets : un nombre plus grand que le reste du fichier est une troncature
        if nombre > l.reste() / 4 {
            return Err("replay tronqué (passages)".into());
        }
        let passages = (0..nombre).map(|_| l.u32()).collect::<Result<Vec<_>, _>>()?;
        let plages = l.u32()? as usize;
        if plages > l.reste() / 5 {
            return Err("replay tronqué (commandes)".into());
        }
        let mut commandes = Vec::new();
        for _ in 0..plages {
            let pas = l.u32()? as usize;
            let b = l.u8()?;
            if pas == 0 {
                return Err("plage de commandes vide".into());
            }
            if b & !(HAUT | DROITE | BAS | GAUCHE | RESET) != 0 {
                return Err(format!("octet de commandes invalide ({b})"));
            }
            if commandes.len() + pas > PAS_MAX {
                return Err(format!("replay trop long (plus de {PAS_MAX} pas)"));
            }
            commandes.extend(std::iter::repeat_n(octet_en_commandes(b), pas));
        }
        if l.reste() != 0 {
            return Err("octets en trop à la fin du replay".into());
        }
        Ok(Replay { cle_piste, empreinte_piste, commandes, pas_arrivee, passages })
    }
}

struct Lecteur<'a> {
    o: &'a [u8],
    i: usize,
}

impl<'a> Lecteur<'a> {
    fn reste(&self) -> usize {
        self.o.len() - self.i
    }

    fn prendre(&mut self, n: usize) -> Result<&'a [u8], String> {
        if n > self.reste() {
            return Err("replay tronqué".into());
        }
        let s = &self.o[self.i..self.i + n];
        self.i += n;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.prendre(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.prendre(2)?.try_into().unwrap()))
    }

    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.prendre(4)?.try_into().unwrap()))
    }

    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.prendre(8)?.try_into().unwrap()))
    }
}
