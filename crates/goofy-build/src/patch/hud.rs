//! Patches of the driving HUD (apex-hud.js) and its key bindings.

use super::{Ctx, Patch};
use anyhow::Result;

/// Driving HUD (apex-hud.js), every game mode.
pub fn driving_hud(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // The mini-map gets a key binding of its own, set in the game's controls settings (M by default).
        // Saved bindings of a game without the mod skip the unknown "ApexToggleMinimap" name, and the other way round.
        Patch::replace(
            r"mini-map key: a new key binding",
            r#"e[e.PreviewStepBack=34]="PreviewStepBack"}"#,
            r#"e[e.PreviewStepBack=34]="PreviewStepBack",e[e.ApexToggleMinimap=35]="ApexToggleMinimap",e[e.ApexToggleInputs=36]="ApexToggleInputs"}"#,
        ),
        // M was the second key of the cockpit camera: it goes to the mini-map
        // the key showing M on the player's keyboard (";" on QWERTY for an AZERTY keyboard)
        Patch::replace(
            r"mini-map key: M by default",
            r#"[ge.A.VehicleCockpitCamera,["KeyC","KeyM"]]"#,
            r#"[ge.A.VehicleCockpitCamera,["KeyC",null]],[ge.A.ApexToggleMinimap,[window.ApexHud?window.ApexHud.mapKey():"KeyM",null]],[ge.A.ApexToggleInputs,["KeyI",null]]"#,
        ),
        Patch::replace(
            r"keys are named as on the player's keyboard (AZERTY: Z Q S D...)",
            r"function ve(e){const t=me.get(e);return null!=t?t:e}",
            r"function ve(e){const t=window.ApexHud&&window.ApexHud.keyLabel(e)||me.get(e);return null!=t?t:e}",
        ),
        Patch::replace(
            r"mini-map key: bindings saved before it existed hand M over",
            r"n.push([i,[r[0],r[1]]])))}return n}",
            r"n.push([i,[r[0],r[1]]])))}return window.ApexHud?window.ApexHud.migrateKeys(n,ge.A):n}",
        ),
        // then GoofyTrack's own shortcuts (F2, F3, F4, Escape: apex-account.js), a part of the controls like Vehicle (2.26)
        Patch::replace(
            r"mini-map key: listed in the controls settings, under the cockpit camera",
            r#""Cockpit camera"),ge.A.VehicleCockpitCamera),"#,
            r#""Cockpit camera"),ge.A.VehicleCockpitCamera),(0,R.gn)(this,qs,"m",yo).call(this,window.ApexHud?window.ApexHud.mapLabel():"Mini-map",ge.A.ApexToggleMinimap),window.ApexAccount&&window.ApexAccount.shortcuts&&((0,R.gn)(this,qs,"m",mo).call(this,window.ApexAccount.shortcuts.title()),window.ApexAccount.shortcuts.rows((0,R.gn)(this,to,"f"))),"#,
        ),
        Patch::replace(
            r"input keys: listed in the controls settings, under Spectator",
            r##"Ks.getFromLanguage((0,R.gn)(this,so,"f"),"Speed modifier"),ge.A.SpectatorSpeedModifier),"##,
            r##"Ks.getFromLanguage((0,R.gn)(this,so,"f"),"Speed modifier"),ge.A.SpectatorSpeedModifier),(0,R.gn)(this,qs,"m",yo).call(this,window.ApexHud?window.ApexHud.inputsLabel():"Show the keys pressed",ge.A.ApexToggleInputs),"##,
        ),
        Patch::replace(
            r"mini-map key: shows / hides the mini-map while driving",
            r"else if(f.checkKeyBinding(e,ge.A.ToggleUI))",
            r"else if(f.checkKeyBinding(e,ge.A.ApexToggleMinimap))e.repeat||window.ApexHud&&window.ApexHud.toggleMap(),e.preventDefault();else if(f.checkKeyBinding(e,ge.A.ToggleUI))",
        ),
        // ghosts: the time trial ghosts, each with its replay (every state of its run) once simulated
        Patch::insert_before(
            r"HUD context (track, own car)",
            r#"(0,R.gn)(this,ta,"m",Ms).call(this),window.addEventListener("keydown",(0,R.GG)(this,ds"#,
            r#"window.ApexHud&&window.ApexHud.begin({owner:this,track:(0,R.gn)(this,ra,"f"),getSelfCar:()=>(0,R.gn)(this,Xa,"f"),ghosts:()=>(0,R.gn)(this,Ya,"f")}),window.ApexScenery&&window.ApexScenery.track(this,(0,R.gn)(this,ra,"f")),"#,
        ),
        // The replay viewer builds its own scene: circuits with their own town (Monaco GP) show it there too. It also has
        // the free camera of apex-spectate.js
        Patch::replace(
            r"replay viewer shows the circuit's town",
            r"t.loadTrackData(i),t.refreshMeshes(),a.generateMountains(t.getBounds());const f=t.getStartTransform();",
            r#"t.loadTrackData(i),t.refreshMeshes(),a.generateMountains(t.getBounds()),window.ApexScenery&&window.ApexScenery.track(this,{getTrackData:()=>i}),window.ApexSpectate&&window.ApexSpectate.replay(this,(()=>(0,R.gn)(this,sg,"f")||[]));const f=t.getStartTransform();"#,
        ),
        Patch::replace(
            r"replay viewer closed",
            r#"dispose(){(0,R.gn)(this,Qp,"f").clear(),(0,R.gn)(this,Zp,"f").clearMountains();"#,
            r#"dispose(){window.ApexScenery&&window.ApexScenery.trackEnd(this),window.ApexSpectate&&window.ApexSpectate.replayEnd(this),(0,R.gn)(this,Qp,"f").clear(),(0,R.gn)(this,Zp,"f").clearMountains();"#,
        ),
        Patch::replace(
            r"replay viewer: the time bar runs to the slowest run",
            r##"const g=(0,R.gn)(this,sg,"f")[(0,R.gn)(this,ag,"f")],m=g.settings.time;"##,
            r##"const g=(0,R.gn)(this,sg,"f")[(0,R.gn)(this,ag,"f")],m=d.reduce(((e,t)=>t.time.numberOfFrames>e.numberOfFrames?t.time:e),g.settings.time);"##,
        ),
        Patch::replace(
            r"replay viewer: switching car keeps the time bar",
            r##"(0,R.gn)(this,ug,"f").totalTime=(0,R.gn)(this,sg,"f")[(0,R.gn)(this,ag,"f")].settings.time,"##,
            r##""##,
        ),
        Patch::replace(
            r"replay graphs: click to go to that moment",
            r##"(0,R.gn)(this,zp,"f").height=500,l.appendChild((0,R.gn)(this,zp,"f"));"##,
            r##"(0,R.gn)(this,zp,"f").height=500,l.appendChild((0,R.gn)(this,zp,"f"));{const apexAt=e=>{const t=(0,R.gn)(this,zp,"f").getBoundingClientRect(),n=(e.clientX-t.left)/t.width,i=(0,R.gn)(this,Bp,"f")/(0,R.gn)(this,zp,"f").width;return n<i?null:Math.max(0,Math.min(1,(n-i)/(1-i)))*(0,R.gn)(this,Lp,"f")};(0,R.gn)(this,zp,"f").addEventListener("click",(e=>{const t=apexAt(e);null!=t&&window.ApexSpectate&&window.ApexSpectate.seek(t)})),(0,R.gn)(this,zp,"f").addEventListener("pointermove",(e=>{window.ApexSpectate&&window.ApexSpectate.graphHover&&window.ApexSpectate.graphHover(e,apexAt(e))})),(0,R.gn)(this,zp,"f").addEventListener("pointerleave",(()=>{window.ApexSpectate&&window.ApexSpectate.graphHover&&window.ApexSpectate.graphHover(null,null)}))}"##,
        ),
    ])
}
