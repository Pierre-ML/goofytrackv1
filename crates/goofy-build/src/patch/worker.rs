//! Patches of the physics worker (simulation_worker.bundle.js).

use super::circuits;
use super::{Ctx, Patch};
use anyhow::Result;

/// Clé du stockage local qui choisit le moteur physique : « strox », ou « origine » (absente : origine).
/// La page du jeu (apex-moteur.js) l'écrit puis recharge ; elle est lue à la création du worker.
pub const ENGINE_STORAGE_KEY: &str = "goofytrack.moteurPhysique";

/// main.bundle.js : le worker physique est créé avec « ?moteur=strox » quand le joueur a choisi Strox.
pub fn engine_choice(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![Patch::replace(
        r"Strox : le worker physique est créé avec le moteur choisi",
        r#"new Worker("simulation_worker.bundle.js")"#,
        cat![
            r#"new Worker("simulation_worker.bundle.js"+(()=>{try{return"strox"===localStorage.getItem(""#,
            ENGINE_STORAGE_KEY,
            r#"")?"?moteur=strox":""}catch(e){return""}})())"#
        ],
    )])
}

/// The physics worker.
pub fn worker(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::replace(
            r"Riviera is a valid environment (physics worker)",
            r#"t[t.Summer=0]="Summer",t[t.Winter=1]="Winter",t[t.Desert=2]="Desert""#,
            r#"t[t.Summer=0]="Summer",t[t.Winter=1]="Winter",t[t.Desert=2]="Desert",t[t.Riviera=3]="Riviera""#,
        ),
        // ---- car against car (apex-collide.js)
        Patch::replace(
            r"collision and gravel code are loaded next to the physics (renamed goofytrack_physics by the build)",
            r#"importScripts("lib/polytrack_physics.js");"#,
            r#"importScripts("lib/goofytrack_physics.js","apex-logic.js","apex-collide.js","apex-sand.js","apex-endurance.js");"#,
        ),
        // ---- moteur physique Strox (strox/), au choix du joueur : la page ajoute « ?moteur=strox » à l'adresse du
        // worker (voir `engine_choice`) ; sans ce paramètre, rien ne change
        Patch::insert(
            r"Strox : la colle est chargée seulement si le worker la demande",
            r#"importScripts("lib/goofytrack_physics.js","apex-logic.js","apex-collide.js","apex-sand.js","apex-endurance.js");"#,
            r#"/[?&]moteur=strox(&|$)/.test(self.location.search)&&importScripts("strox.js");"#,
        ),
        Patch::replace(
            r"Strox : le worker crée le module Strox au lieu du module d'origine",
            r"PolyTrackPhysics().then(",
            r"(self.StroxPhysics?self.StroxPhysics():PolyTrackPhysics()).then(",
        ),
        Patch::replace(
            r"the worker receives the other cars from the page",
            r"function r(i){const r=i.data;switch(r.messageType){case Ki.Init:",
            r"function r(i){const r=i.data;if(self.ApexCollide&&self.ApexCollide.message(r)||self.ApexEndurance&&self.ApexEndurance.message(r))return;switch(r.messageType){case Ki.Init:",
        ),
        Patch::replace(
            r"cars are tested against each other after every physics step",
            r"[e.id,r.up,r.right,r.down,r.left,r.reset,i]);return new Uint8Array(t.HEAPU8.buffer,i,227).slice().buffer}",
            r"[e.id,r.up,r.right,r.down,r.left,r.reset,i]);self.ApexCollide&&self.ApexCollide.afterStep(t,e,i);self.ApexSand&&self.ApexSand.afterStep(t,e,i);self.ApexEndurance&&self.ApexEndurance.afterStep(t,e,i);return new Uint8Array(t.HEAPU8.buffer,i,227).slice().buffer}",
        ),
        // ---- gravel traps (apex-sand.js)
        Patch::replace(
            r"a car in the gravel has its controls filtered before each physics step",
            r#"function n(e,r){t.ccall("updateCarModel""#,
            r#"function n(e,r){self.ApexSand&&(r=self.ApexSand.controls(e,r));self.ApexEndurance&&(r=self.ApexEndurance.controls(e,r));t.ccall("updateCarModel""#,
        ),
        Patch::replace(
            r"the gravel code learns where the circuit of each new car is",
            r#"function s(e,i,r,s,n){const a=t.ccall("malloc""#,
            r#"function s(e,i,r,s,n){self.ApexSand&&self.ApexSand.car(e,s);const a=t.ccall("malloc""#,
        ),
        Patch::replace(
            r"a car can start from a grid slot instead of the start line",
            r#"const o=i.getStartTransform();if(null==o)throw new Error("Track has no starting point");const l=t.carId;"#,
            r#"let o=i.getStartTransform();if(null==o)throw new Error("Track has no starting point");t.apexStart&&(o=t.apexStart);const l=t.carId;"#,
        ),
        Patch::replace(
            "circuit part ids are valid in track files (physics worker)",
            r#"t[t.StartWide=91]="StartWide","#,
            cat![r#"t[t.StartWide=91]="StartWide","#, circuits::part_ids(ctx, "t")?],
        ),
        Patch::replace(
            "circuit track parts are registered (physics worker)",
            r#"],co=new Map;for(const t of ho){if(co.has(t.id))throw new Error("Duplicate track part id ""#,
            cat![
                circuits::registered_parts_for_worker(ctx)?,
                r#"],co=new Map;for(const t of ho){if(co.has(t.id))throw new Error("Duplicate track part id ""#
            ],
        ),
    ])
}
