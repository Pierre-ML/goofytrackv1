//! Fonctions exportées par `strox_physics.wasm`, aux noms et aux types de `goofytrack_physics.wasm`
//! (le worker les appelle par `ccall`, voir `game/mod/strox.js`). Compilé seulement pour `wasm32` :
//! en natif, un `malloc` exporté remplacerait celui du système.
//!
//! Le module est mono-tâche (un worker) : l'état global vit dans un `thread_local`.

use std::alloc::{Layout, alloc, dealloc};
use std::cell::RefCell;

use strox::Commandes;

use crate::etat::TAILLE_ETAT;
use crate::{Detecteur, Moteur};

thread_local! {
    static MOTEUR: RefCell<Moteur> = RefCell::new(Moteur::nouveau());
}

/// En-tête de chaque bloc alloué : sa taille (8 octets, pour garder l'alignement sur 8).
const EN_TETE: usize = 8;

/// `malloc` : bloc de `taille` octets aligné sur 8, 0 en cas d'échec.
#[unsafe(no_mangle)]
pub extern "C" fn malloc(taille: usize) -> *mut u8 {
    let Some(total) = taille.checked_add(EN_TETE) else { return core::ptr::null_mut() };
    let Ok(l) = Layout::from_size_align(total, 8) else { return core::ptr::null_mut() };
    // SAFETY : la taille est non nulle (en-tête compris) ; l'en-tête est écrit dans le bloc alloué.
    unsafe {
        let p = alloc(l);
        if p.is_null() {
            return p;
        }
        (p as *mut usize).write(total);
        p.add(EN_TETE)
    }
}

/// `free` : libère un bloc rendu par [`malloc`] (0 est ignoré).
#[unsafe(no_mangle)]
pub extern "C" fn free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    // SAFETY : `ptr` vient de `malloc`, l'en-tête qui le précède contient la taille du bloc.
    unsafe {
        let p = ptr.sub(EN_TETE);
        let total = (p as *const usize).read();
        dealloc(p, Layout::from_size_align_unchecked(total, 8));
    }
}

/// Tranche de `n` flottants à `ptr` (vide si `n` ≤ 0 ou `ptr` nul).
fn flottants<'a>(ptr: *const f32, n: i32) -> &'a [f32] {
    if ptr.is_null() || n <= 0 {
        return &[];
    }
    // SAFETY : le worker a écrit `n` flottants à cette adresse (HEAPF32.set) juste avant l'appel.
    unsafe { core::slice::from_raw_parts(ptr, n as usize) }
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn initializeCarCollisionShape(decalage_masse: f32, sommets: *const f32, n: i32) {
    MOTEUR.with_borrow_mut(|m| m.initialiser_coque(decalage_masse, flottants(sommets, n)));
}

#[unsafe(no_mangle)]
#[allow(non_snake_case, clippy::too_many_arguments)]
pub extern "C" fn addTrackPartConfiguration(
    id: i32,
    sommets: *const f32,
    n: i32,
    genre: i32,
    cx: f32,
    cy: f32,
    cz: f32,
    tx: f32,
    ty: f32,
    tz: f32,
    a_depart: i32,
    dx: f32,
    dy: f32,
    dz: f32,
) {
    let detecteur = (genre >= 0).then_some(Detecteur { genre, centre: [cx, cy, cz], taille: [tx, ty, tz] });
    let depart = (a_depart != 0).then_some([dx, dy, dz]);
    MOTEUR.with_borrow_mut(|m| m.ajouter_configuration(id as u32, flottants(sommets, n), detecteur, depart));
}

#[unsafe(no_mangle)]
#[allow(non_snake_case, clippy::too_many_arguments)]
pub extern "C" fn createCarModel(
    id: i32,
    montagne: *const f32,
    n_montagne: i32,
    mx: f32,
    my: f32,
    mz: f32,
    pieces: *const u8,
    n_pieces: i32,
    px: f32,
    py: f32,
    pz: f32,
    qx: f32,
    qy: f32,
    qz: f32,
    qw: f32,
) {
    let octets: &[u8] = if pieces.is_null() || n_pieces <= 0 {
        &[]
    } else {
        // SAFETY : le worker a écrit 19 octets par pièce à cette adresse juste avant l'appel.
        unsafe { core::slice::from_raw_parts(pieces, n_pieces as usize * crate::OCTETS_PAR_PIECE) }
    };
    MOTEUR.with_borrow_mut(|m| m.creer_voiture(id as u32, flottants(montagne, n_montagne), [mx, my, mz], octets, [px, py, pz], [qx, qy, qz, qw]));
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn updateCarModel(id: i32, haut: i32, droite: i32, bas: i32, gauche: i32, reset: i32, sortie: *mut u8) {
    if sortie.is_null() {
        return;
    }
    let c = Commandes { haut: haut != 0, droite: droite != 0, bas: bas != 0, gauche: gauche != 0, reset: reset != 0 };
    // SAFETY : le worker a alloué 227 octets à cette adresse (`malloc(227)`).
    let tampon = unsafe { core::slice::from_raw_parts_mut(sortie, TAILLE_ETAT) };
    MOTEUR.with_borrow_mut(|m| m.mettre_a_jour(id as u32, c, tampon));
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn deleteCarModel(id: i32) {
    MOTEUR.with_borrow_mut(|m| m.supprimer_voiture(id as u32));
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn testDeterminism() -> i32 {
    MOTEUR.with_borrow(|m| m.tester_determinisme()) as i32
}

/// Pour le mod (`apex-collide.js`) : adresse du miroir du châssis de la voiture `id` (8 flottants :
/// vitesse linéaire, vitesse angulaire, masse inverse, inertie inverse locale en y ; voir
/// [`crate::Voiture::miroir`]), 0 si la voiture n'existe pas. L'adresse reste valable tant que la
/// voiture existe.
#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn stroxCorps(id: i32) -> *mut f32 {
    MOTEUR.with_borrow_mut(|m| m.voiture_mut(id as u32).map_or(core::ptr::null_mut(), |v| v.miroir_mut().as_mut_ptr()))
}
