//! Patches of the room, the race mode, the times of the leaderboards and the ghosts (apex-room.js, apex-collide.js, apex-records.js).

use super::consts::*;
use super::{Ctx, Patch};
use crate::js;
use anyhow::Result;

/// Room board, ghost and race mode.
pub fn room_and_race(ctx: &Ctx) -> Result<Vec<Patch>> {
    Ok(vec![
        Patch::insert_before(
            r"room context",
            r"e(k.multiplayerConnection);const t=.15;",
            cat![HOOK, r#"begin({owner:this,connection:k.multiplayerConnection,track:()=>(0,R.gn)(this,ra,"f"),makeCar:()=>new z.A(null,"#, START_TRIMMED, r#",null,null,(0,R.gn)(this,la,"f"),(0,R.gn)(this,ca,"f"),(0,R.gn)(this,aa,"f"),(0,R.gn)(this,ra,"f"),(0,R.gn)(this,Ta,"f"),(0,R.gn)(this,ua,"f"),null),getSelfCar:()=>(0,R.gn)(this,Xa,"f"),remotes:()=>(0,R.gn)(this,as,"f"),interpolate:qr,restart:()=>{(0,R.gn)(this,ta,"m",Ts).call(this),(0,R.gn)(this,ta,"m",Ms).call(this)}});"#],
        ),
        Patch::insert(
            r"player list / records changed",
            r"const n=e.getPlayers();",
            cat![HOOK, r"onPlayers(n);"],
        ).with_context(r"const n=e.getPlayers();for(const e of n){if(e.isSelf)continue;"),
        // a click on a player opens their GoofyTrack card (apex-account.js), to add them as a friend
        Patch::replace(
            r"player list rows open the player card",
            r#"i.isSelf&&r.classList.add("self"),(0,R.gn)(this,fr,"f").appendChild(r);"#,
            cat![r#"i.isSelf&&r.classList.add("self"),"#, HOOK, r#"playerRow(r,i),(0,R.gn)(this,fr,"f").appendChild(r);"#],
        ),
        Patch::insert(
            r"remote car update",
            r"((e,n,i,r)=>{if(e!=k.sessionId)return;",
            cat![HOOK, r"onRemoteState(n,i,r);window.ApexHud&&!(window.ApexRoom&&window.ApexRoom.isSpectator(n))&&window.ApexHud.remote(n,r);window.ApexCollide&&window.ApexCollide.remote(n,i,r);"],
        ).with_context(r#"((e,n,i,r)=>{if(e!=k.sessionId)return;const a=(0,R.gn)(this,as,"f").get(n);"#),
        // in a race with collisions the other cars are drawn where they are now, not 150 ms ago (apex-collide.js)
        Patch::replace(
            r"per-frame update",
            r#".frames/1e3-t}e.car.update(n)}(0,R.gn)(this,ta,"m",Cs).call(this)"#,
            cat![r".frames/1e3-t}window.ApexCollide&&window.ApexCollide.place(e,n),e.car.update(n)}", HOOK, r#"update(n),window.ApexHud&&window.ApexHud.update(),(0,R.gn)(this,ta,"m",Cs).call(this)"#],
        ),
        Patch::insert(
            r"game disposed",
            r#"(0,R.gn)(this,as,"f").clear(),"#,
            cat![HOOK, r"end(this),window.ApexHud&&window.ApexHud.end(this),window.ApexScenery&&window.ApexScenery.trackEnd(this),"],
        ).with_context(r#"(0,R.gn)(this,as,"f").clear(),window.removeEventListener("keydown",(0,R.gn)(this,ds"#),
        Patch::replace(
            r"own car spawns on its grid slot",
            cat![r"const i=", START, r#"if(null==i)throw new Error("Start transform is null");"#],
            cat![r"let i=", START, r#"if(null==i)throw new Error("Start transform is null");window.ApexRoom&&(i=window.ApexRoom.startTransform(i));"#],
        ),
        // the player id (n) is shadowed further down in that block, so keep a copy first
        Patch::replace(
            r"other cars reset to their grid slot",
            cat![r#"const r=(0,R.gn)(this,as,"f").get(n);if(null!=r&&i>r.resetCounter){const e="#, START],
            cat![r#"const apexId=n,r=(0,R.gn)(this,as,"f").get(n);if(null!=r&&i>r.resetCounter){let e="#, START, r"window.ApexRoom&&null!=e&&(e=window.ApexRoom.remoteStart(apexId,e));"],
        ),
        // Escape asks before leaving, solo as well (the game only asked online); the Exit button of the end screen does not.
        // In a race under way, leaving is retiring: the dialog says so, and the race counts as the last place (apex-room.js)
        Patch::replace(
            r"Escape asks before leaving, solo as well",
            r#"ys=function(){if((0,R.gn)(this,ka,"f")?.cancel(),null==(0,R.gn)(this,Za,"f"))(0,R.gn)(this,ba,"f").call(this);else{let e;"#,
            r#"ys=function(apexAsk){if((0,R.gn)(this,ka,"f")?.cancel(),null==(0,R.gn)(this,Za,"f")&&!apexAsk)(0,R.gn)(this,ba,"f").call(this);else{let e;"#,
        ),
        Patch::replace(
            r"the leaving dialog: solo, and a race under way",
            r#"e=(0,R.gn)(this,Za,"f").multiplayerConnection instanceof ri?(0,R.gn)(this,oa,"f").get("Are you sure you want to quit?")+"\n\n"+(0,R.gn)(this,oa,"f").get("All connected players will be disconnected!"):(0,R.gn)(this,oa,"f").get("Are you sure you want to quit?"),(0,R.gn)(this,pa,"f").showConfirm(e,(0,R.gn)(this,oa,"f").get("Cancel"),(0,R.gn)(this,oa,"f").get("Confirm"),null,(()=>{(0,R.gn)(this,ba,"f").call(this)}))"#,
            r#"e=null!=(0,R.gn)(this,Za,"f")&&(0,R.gn)(this,Za,"f").multiplayerConnection instanceof ri?(0,R.gn)(this,oa,"f").get("Are you sure you want to quit?")+"\n\n"+(0,R.gn)(this,oa,"f").get("All connected players will be disconnected!"):(0,R.gn)(this,oa,"f").get("Are you sure you want to quit?");const apexWarn=window.ApexRoom?window.ApexRoom.quitWarning():"";apexWarn&&(e+="\n\n"+apexWarn),(0,R.gn)(this,pa,"f").showConfirm(e,(0,R.gn)(this,oa,"f").get("Cancel"),(0,R.gn)(this,oa,"f").get("Confirm"),null,(()=>{window.ApexRoom&&window.ApexRoom.quit(),(0,R.gn)(this,ba,"f").call(this)}))"#,
        ),
        Patch::replace(
            r"Escape is the key that asks",
            r#"(0,R.gn)(this,_a,"f").isVisible=!0):(0,R.gn)(this,ta,"m",ys).call(this),e.preventDefault()"#,
            r#"(0,R.gn)(this,_a,"f").isVisible=!0):(0,R.gn)(this,ta,"m",ys).call(this,!0),e.preventDefault()"#,
        ),
        // A click on a time goes to apex-account.js (boardEntry): on a track's page it focuses the time (race its ghost, see
        // the player's profile, watch it) or picks it for "Watch several times", through the game's own pick (apexToggle);
        // the player's profile is found by the board's token hash (kept in the entry)
        Patch::replace(
            r"leaderboard rows get their entry",
            r#"(0,R.gn)(this,Ro,"m",il).call(this,f,i,a,o,c,h,d,u,t,l,n)"#,
            r#"(0,R.gn)(this,Ro,"m",il).call(this,f,i,a,o,c,h,d,u,t,l,n,s[e])"#,
        ),
        Patch::replace(
            r"a leaderboard row: the pick becomes apexToggle",
            r#"il=function(e,t,n,i,r,a,s,o,l,c,h){const d=document.createElement("button");d.className="button main",o&&((0,R.GG)(this,$o,d,"f"),d.classList.add("self")),d.addEventListener("click",(()=>{(0,R.gn)(this,zo,"f").playUIClick(),(0,R.gn)(this,el,"f").some((e=>e.recordingId==l))?"#,
            r#"il=function(e,t,n,i,r,a,s,o,l,c,h,apexEntry){const d=document.createElement("button");d.className="button main",o&&((0,R.GG)(this,$o,d,"f"),d.classList.add("self"));const apexToggle=()=>{(0,R.gn)(this,el,"f").some((e=>e.recordingId==l))?"#,
        ),
        Patch::replace(
            r"a leaderboard row asks before picking",
            r#"(0,R.gn)(this,Do,"f").call(this,(0,R.gn)(this,el,"f")))})),(0,R.gn)(this,Oo,"f").appendChild(d)"#,
            r#"(0,R.gn)(this,Do,"f").call(this,(0,R.gn)(this,el,"f")))};d.addEventListener("click",(()=>{(0,R.gn)(this,zo,"f").playUIClick(),window.ApexAccount&&window.ApexAccount.boardEntry?window.ApexAccount.boardEntry({nickname:t,userId:apexEntry&&"string"==typeof apexEntry.apexUserId?apexEntry.apexUserId:null,isSelf:o,recordingId:l,selected:(0,R.gn)(this,el,"f").some((e=>e.recordingId==l)),full:(0,R.gn)(this,el,"f").length>=10},apexToggle):apexToggle()})),(0,R.gn)(this,Oo,"f").appendChild(d)"#,
        ),
        Patch::replace(
            r"a leaderboard row: the controller mark",
            r##"S.className="name",S.textContent=t,w.appendChild(S),o){"##,
            r##"S.className="name",S.textContent=t,w.appendChild(S),apexEntry&&"pad"===apexEntry.apexInput&&window.ApexGamepad&&w.appendChild(window.ApexGamepad.icon()),o){"##,
        ),
        Patch::replace(
            r"a leaderboard row: the date of the record",
            r##"T.prepend(document.createTextNode((0,sl.u)((0,R.gn)(this,Io,"f"),r,c)))"##,
            r##"T.prepend(document.createTextNode(window.ApexRecords&&window.ApexRecords.date?window.ApexRecords.date(r):(0,sl.u)((0,R.gn)(this,Io,"f"),r,c)))"##,
        ),
        Patch::replace(
            r"leaderboards: recordings know a controller's run",
            r##"const t=ie.A.deserialize(e.recording);if(null==t)return void n(new Error("Failed to deserialize recording"));"##,
            r##"const t=ie.A.deserialize(e.recording);if(null==t)return void n(new Error("Failed to deserialize recording"));"pad"===e.input&&(t.apexPad=!0,window.ApexGamepad&&window.ApexGamepad.markPad(e.recording,!0));"##,
        ),
        Patch::replace(
            r"replay: the keys pressed of a controller's run (playing)",
            r##"(0,R.gn)(this,pg,"f").update(i.car.getControls())"##,
            r##"(0,R.gn)(this,pg,"f").update(i.car.getControls()),window.ApexGamepad&&window.ApexGamepad.replayInput(i,i.car.getControls())"##,
        ),
        Patch::replace(
            r"replay: the keys pressed of a controller's run (stepping)",
            r##"(0,R.gn)(this,pg,"f").update(s.car.getControls())"##,
            r##"(0,R.gn)(this,pg,"f").update(s.car.getControls()),window.ApexGamepad&&window.ApexGamepad.replayInput(s,s.car.getControls())"##,
        ),
        // A track's page (2.27, apex-account.js): "Watch" replays your own record, the time focused on the board (its panel's
        // "Watch the time") or the times picked in "Watch several times" (boardWatch picks among the game's opponents)
        // a replay's "Graphs" button and window: "Statistiques" in French (2.27)
        Patch::replace(
            r"Graphs is Statistiques",
            r#""es-ES":"Gráficos","fr-FR":"Graphiques""#,
            r#""es-ES":"Gráficos","fr-FR":"Statistiques""#,
        ),
        Patch::replace(
            r"a track page's Watch asks which times",
            r#"(0,R.gn)(this,yl,"f").addEventListener("click",(()=>{a.playUIClick();const e=(0,R.gn)(this,kl,"f");"#,
            r#"(0,R.gn)(this,yl,"f").addEventListener("click",(()=>{a.playUIClick();const e=window.ApexAccount&&window.ApexAccount.boardWatch?window.ApexAccount.boardWatch((0,R.gn)(this,kl,"f")):(0,R.gn)(this,kl,"f");"#,
        ),
        // the panel needs to know whether there is a record of your own to watch
        Patch::replace(
            r"a track page knows your own record",
            r#"(0,R.gn)(this,yl,"f").disabled=0==(0,R.gn)(this,kl,"f").length&&null==(0,R.gn)(this,dl,"f").getRecord((0,R.gn)(this,ul,"f").profileSlot,(0,R.gn)(this,fl,"f"))"#,
            r#"(0,R.gn)(this,yl,"f").dataset.apexOwn=null!=(0,R.gn)(this,dl,"f").getRecord((0,R.gn)(this,ul,"f").profileSlot,(0,R.gn)(this,fl,"f"))?"1":"",(0,R.gn)(this,yl,"f").disabled=0==(0,R.gn)(this,kl,"f").length&&null==(0,R.gn)(this,dl,"f").getRecord((0,R.gn)(this,ul,"f").profileSlot,(0,R.gn)(this,fl,"f"))"#,
        ),
        // a player's car changed during the session (F3, apex-livery.js; apex-room.js tells the room): the player list keeps it
        Patch::replace(
            r"other cars keep the livery picked during the session",
            r"n.car.setNameTag(e.countryCode,e.nickname),n.car.setCarStyle(e.carStyle)}",
            r"n.car.setNameTag(e.countryCode,e.nickname),n.car.setCarStyle(window.ApexRoom?window.ApexRoom.styleOf(e.id,e.carStyle):e.carStyle)}",
        ),
        // A ghost that does not reach the finish in its time (the track or the physics changed since it was set): the game
        // says which one, and a record of the mod's tracks is reported to our server, which takes it off its board once two
        // players on another build than the record's have seen it fail
        Patch::replace(
            r"a ghost that does not replay is reported",
            r#"t.finishFrames==e.settings.time.numberOfFrames||(0,R.GG)(this,ls,!0,"f")"#,
            cat![r#"t.finishFrames==e.settings.time.numberOfFrames||((0,R.GG)(this,ls,!0,"f"),window.ApexRecords&&window.ApexRecords.invalidGhost((0,R.gn)(this,ra,"f"),e.settings,"#, js::json_str(&cat![ctx.build_id]), r"))"],
        ),
        Patch::replace(
            r"the invalid replay message names the ghost",
            r#"(0,R.gn)(this,pa,"f").show((0,R.gn)(this,oa,"f").get("Invalid replay detected!")"#,
            r#"(0,R.gn)(this,pa,"f").show(window.ApexRecords&&window.ApexRecords.invalidText()||(0,R.gn)(this,oa,"f").get("Invalid replay detected!")"#,
        ),
        Patch::replace(
            r"checkpoint counter counts the lap under way",
            r#"update(e){const t=e.getNextCheckpointIndex().toString()+"/""#,
            r#"update(e){const t=(window.ApexRoom?window.ApexRoom.shownCheckpoint(e.getNextCheckpointIndex()):e.getNextCheckpointIndex()).toString()+"/""#,
        ),
        Patch::replace(
            r"next checkpoint marker follows the lap under way",
            r"n.mesh.visible=t.getNextCheckpointIndex()==n.checkpointIndex&&",
            r"n.mesh.visible=(window.ApexRoom?window.ApexRoom.shownCheckpoint(t.getNextCheckpointIndex()):t.getNextCheckpointIndex())==n.checkpointIndex&&",
        ),
        Patch::replace(
            r"controls locked until the lights go out",
            cat![r".isControlsDisabled=", MENU_OPEN, r"||", DIALOG_OPEN, r",!", MENU_OPEN, r"&&!", DIALOG_OPEN, r"){"],
            cat![r".isControlsDisabled=", MENU_OPEN, r"||", DIALOG_OPEN, r"||!!", LOCKED, r",!", MENU_OPEN, r"&&!", DIALOG_OPEN, r"&&!", LOCKED, r"){"],
        ),
        // only the car being driven: replays (they come with a recording) must finish where they did
        Patch::replace(
            r"multi-lap races give the physics a track that never finishes",
            r"trackData:i.toSaveString(),carId:g",
            r"trackData:window.ApexRoom&&null==s?window.ApexRoom.simTrack(i):i.toSaveString(),carId:g",
        ),
        // the physics always starts a car on the track's start line: tell it about the grid slot too
        Patch::replace(
            r"own car is simulated from its grid slot",
            r"carId:g,carRecording:s?.serialize()??null}",
            r"carId:g,carRecording:s?.serialize()??null,apexStart:window.ApexRoom&&null==s?window.ApexRoom.simStart():null}",
        ),
        Patch::replace(
            r"the page can talk to the physics worker of the car being driven",
            r#"carCollisionShapeVertices:a.A.models.collisionShapeVertices,carMassOffset:a.A.massOffset};(0,r.gn)(this,h,"f").postMessage(i)"#,
            r#"carCollisionShapeVertices:a.A.models.collisionShapeVertices,carMassOffset:a.A.massOffset};(0,r.gn)(this,h,"f").postMessage(i),e&&(window.ApexSimWorker=(0,r.gn)(this,h,"f"))"#,
        ),
        // the game fades the other cars out when they are close, and hides all but one of those waiting
        // at the start: a car that can be hit is always there, in full
        // (apex-spectate.js) the cars of those who watch are not drawn; the one watching sees every car in full: its own,
        // parked at the start, is not where the camera is
        Patch::replace(
            r"solid cars are drawn solid",
            r#"for(const n of(0,R.gn)(this,as,"f").values()){const i=n.car.getPosition().distanceTo(e),r=Math.max(0,Math.min(1,i/5));n.car.hasStarted()?("#,
            r#"for(const n of(0,R.gn)(this,as,"f").values()){if(window.ApexRoom&&window.ApexRoom.hiddenCar(n)){n.car.setVisible(!1);continue}const i=n.car.getPosition().distanceTo(e),apexSolid=!!(window.ApexCollide&&window.ApexCollide.isSolid(n)||window.ApexRoom&&window.ApexRoom.watching()),r=apexSolid?1:Math.max(0,Math.min(1,i/5));n.car.hasStarted()||apexSolid?("#,
        ),
    ])
}
