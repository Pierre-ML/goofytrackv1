//! Famille à remplir (voir familles/mod.rs et docs/GODOT-PISTES.md).

use super::Famille;
use crate::{Materiau, Triangle};

pub const FAMILLE: Famille = Famille { ids: &[], nom, solide, decor, detecteur, depart };

fn nom(_id: u32) -> Option<&'static str> {
    None
}

fn solide(_id: u32) -> Option<Vec<(Materiau, Triangle)>> {
    None
}

fn decor(_id: u32) -> Vec<(Materiau, Triangle)> {
    Vec::new()
}

fn detecteur(_id: u32) -> Option<(i32, [f32; 3], [f32; 3])> {
    None
}

fn depart(_id: u32) -> Option<[f32; 3]> {
    None
}
