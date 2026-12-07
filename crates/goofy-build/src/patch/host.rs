//! Patches of the host screen (the "Race" game mode) and of the mod messages between the players.

use super::consts::*;
use super::{Ctx, Patch};
use anyhow::Result;

/// Game language and the "Race" mode of the host screen.
pub fn host_screen(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::replace(
            r"mod texts follow the game language",
            r#"class js{constructor(e){Hs.set(this,void 0),(0,R.GG)(this,Hs,e,"f")}set language(e){(0,R.GG)(this,Hs,e,"f")}"#,
            r#"class js{constructor(e){Hs.set(this,void 0),(0,R.GG)(this,Hs,e,"f"),window.apexLanguage=e}set language(e){(0,R.GG)(this,Hs,e,"f"),window.apexLanguage=e}"#,
        ),
        // The server only knows Casual and Competitive: a race room is hosted as Competitive and the mod
        // tells the players running it that the room is a race room.
        Patch::replace(
            r"host screen offers a third game mode",
            r#"for(const e of[an.Casual,an.Competitive]){const t=document.createElement("button");switch(t.className="button",e){case an.Casual:t.textContent=(0,R.gn)(this,bc,"f").get("Casual");break;case an.Competitive:t.textContent=(0,R.gn)(this,bc,"f").get("Competitive")}"#,
            r#"for(const e of window.ApexRoom?[an.Casual,an.Competitive,"race"]:[an.Casual,an.Competitive]){const t=document.createElement("button");switch(t.className="button",e){case an.Casual:t.textContent=window.ApexRoom?window.ApexRoom.casualLabel():(0,R.gn)(this,bc,"f").get("Casual");break;case an.Competitive:t.textContent=window.ApexRoom?window.ApexRoom.competitiveLabel():(0,R.gn)(this,bc,"f").get("Competitive");break;case"race":t.textContent=window.ApexRoom.modeLabel()}"#,
        ),
        // "Change track" in a room opens the host screen again (apex-room.js): the mode and the track, then Confirm.
        // Its track button opens the game's track selection, whose pick goes back to it (or starts at once without it)
        Patch::replace(
            r"change track opens the host screen",
            r#"(0,R.gn)(this,pi,"f").addEventListener("click",(()=>{t.playUIClick(),u()}))"#,
            r#"(0,R.gn)(this,pi,"f").addEventListener("click",(()=>{t.playUIClick(),window.ApexRoom?window.ApexRoom.changeTrack(u):u()}))"#,
        ),
        Patch::replace(
            r"change track: the track picked goes back to the host screen",
            r#"((n,i,r)=>{(0,R.gn)(this,Fa,"f")?.hide()"#,
            r#"((n,i,r,apexA,apexB,apexThumbnail)=>{(0,R.gn)(this,Fa,"f")?.hide()"#,
        ),
        Patch::replace(
            r"change track: the session starts from the host screen",
            r"t.startNewSession(e.gameMode,n,i)",
            r"(window.ApexRoom&&window.ApexRoom.trackPicked(n,i,apexThumbnail)||t.startNewSession(e.gameMode,n,i))",
        ),
        // the results, as a session ends: "Next session: track - mode" (apex-room.js) when the host picked it with the mod
        Patch::replace(
            r"session results name the next session",
            r#"e.className="session-ended-text",e.textContent=(0,R.gn)(this,lr,"f").get("A new session will start shortly")"#,
            r#"e.className="session-ended-text",e.textContent=window.ApexRoom&&window.ApexRoom.nextSessionText()||(0,R.gn)(this,lr,"f").get("A new session will start shortly")"#,
        ),
        Patch::replace(
            r"change track: back to the host screen when the track selection is cancelled",
            r#""cancel",!0,(()=>{(0,R.gn)(this,Fa,"f")?.dispose(),(0,R.GG)(this,Fa,null,"f"),(0,R.gn)(this,_a,"f").isVisible=!0})"#,
            r#""cancel",!0,(()=>{(0,R.gn)(this,Fa,"f")?.dispose(),(0,R.GG)(this,Fa,null,"f"),(0,R.gn)(this,_a,"f").isVisible=!0,window.ApexRoom&&window.ApexRoom.trackCancelled()})"#,
        ),
        Patch::replace(
            r"host screen describes the race mode and shows its options",
            r#"case an.Competitive:c.textContent=(0,R.gn)(this,bc,"f").get("Players compete to set the best time in the session.")}},c=document.createElement("div")"#,
            r#"case an.Competitive:c.textContent=window.ApexRoom?window.ApexRoom.competitiveInfo():(0,R.gn)(this,bc,"f").get("Players compete to set the best time in the session.");break;case"race":c.textContent=window.ApexRoom.modeInfo()}window.ApexRoom&&window.ApexRoom.hostModeChanged(a,r)},c=document.createElement("div")"#,
        ),
        // the two modes of the game say what sets them apart (apex-room.js)
        Patch::replace(
            r"host screen describes the casual mode",
            r#"case an.Casual:c.textContent=(0,R.gn)(this,bc,"f").get("Players play to improve their personal best times.");"#,
            r#"case an.Casual:c.textContent=window.ApexRoom?window.ApexRoom.casualInfo():(0,R.gn)(this,bc,"f").get("Players play to improve their personal best times.");"#,
        ),
        // the button that opens the host screen, and the one that hosts from it: « Héberger », not « Hôte » (a noun)
        Patch::replace(
            r"host buttons are a verb in French",
            r#"Host:{ar:"مضيف","de-DE":"Host","es-ES":"Anfitrión","fr-FR":"Hôte","#,
            r#"Host:{ar:"مضيف","de-DE":"Host","es-ES":"Anfitrión","fr-FR":"Héberger","#,
        ),
        Patch::replace(
            r"race rooms are hosted as competitive sessions",
            r#"a=i.startNewSessionImmediate(r,e,t);this.dispose(),(0,R.gn)(this,_c,"f").call(this,e,t,"custom",[],{multiplayerConnection:i,sessionId:a,gameMode:r},!1)"#,
            r#"apexMode=(window.ApexRoom&&window.ApexRoom.hosting(r),"race"===r?an.Competitive:r),a=i.startNewSessionImmediate(apexMode,e,t);this.dispose(),(0,R.gn)(this,_c,"f").call(this,e,t,"custom",[],{multiplayerConnection:i,sessionId:a,gameMode:apexMode},!1)"#,
        ),
    ])
}

/// Mod messages (type 255, reserved by the game).
pub fn mod_messages(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::replace(
            r"host receives mod messages",
            r"case en.ModCustomMessage:break;",
            cat![
                r"case en.ModCustomMessage:",
                HOOK,
                r"fromPeer(this,t,r.subarray(a)),a=r.length;break;"
            ],
        ),
        Patch::replace(
            r"player receives mod messages",
            r"case nn.ModCustomMessage:break;",
            cat![
                r"case nn.ModCustomMessage:",
                HOOK,
                r"fromHost(this,i.subarray(r)),r=i.length;break;"
            ],
        ),
        // and what the room list shows of the room: mode (0 casual, 1 competitive), track name, size; and its track ({ trackMetadata, trackData }), which Change track keeps (apex-room.js)
        Patch::insert_before(
            r"host exposes its connected players",
            r#"getPlayers(){return(0,R.gn)(this,_n,"f").map("#,
            r#"apexPeers(){return(0,R.gn)(this,_n,"f")}apexInfo(){return{mode:(0,R.gn)(this,wn,"f"),track:(0,R.gn)(this,bn,"f")?.trackMetadata?.name??null,maxPlayers:(0,R.gn)(this,Sn,"f")}}apexSession(){return(0,R.gn)(this,bn,"f")}"#,
        ),
        Patch::insert_before(
            r"player can send mod messages to the host",
            r#"getPlayers(){const e=(0,R.gn)(this,Wl,"f").getCurrentUserProfile()"#,
            r#"apexSend(e){const t=(0,R.gn)(this,Hl,"f");if(null!=t)try{t.send(e)}catch(e){console.error("Failed to send mod message:",e)}}"#,
        ),
    ])
}
