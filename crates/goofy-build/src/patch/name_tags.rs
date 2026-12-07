//! Patches of the name tags above the cars (settings > Players, apex-hud.js).

use super::{Ctx, Patch};
use anyhow::Result;

/// Name tags above the cars (settings > Players).
pub fn name_tags(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::insert_before(
            r"the name tag of a car can be faded (room ghost)",
            r#"setVisible(e){(0,l.gn)(this,me,"f").visible=e}"#,
            r#"apexTagOpacity(e){this.apexTagBase=e;const t=(0,l.gn)(this,Ae,"f");null!=t&&(t.material.opacity=e)}apexTag(){return(0,l.gn)(this,Ae,"f")}"#,
        ),
        // The tags above the other cars (ghosts, opponents, room ghost): flag and name, time of the run.
        // All of them can be hidden, or made fainter, or show the name or the time only. Settings of their own:
        // settings saved by a game without the mod skip the unknown names.
        Patch::replace(
            r"name tags: new settings",
            r#"e[e.TouchSteeringSide=23]="TouchSteeringSide"}"#,
            r#"e[e.TouchSteeringSide=23]="TouchSteeringSide",e[e.ApexNameTags=24]="ApexNameTags",e[e.ApexNameTagOpacity=25]="ApexNameTagOpacity",e[e.ApexNameTagName=26]="ApexNameTagName",e[e.ApexNameTagTime=27]="ApexNameTagTime",e[e.ApexShowFps=28]="ApexShowFps",e[e.ApexFpsLimit=29]="ApexFpsLimit"}"#,
        ),
        Patch::replace(
            r"name tags: shown in full (name and time), fully opaque by default",
            r#"[P.A.TouchSteeringSide,"true"]])}defaultKeyBindings"#,
            r#"[P.A.TouchSteeringSide,"true"],[P.A.ApexNameTags,"true"],[P.A.ApexNameTagOpacity,"1"],[P.A.ApexNameTagName,"true"],[P.A.ApexNameTagTime,"true"],[P.A.ApexShowFps,"false"],[P.A.ApexFpsLimit,"144"]])}defaultKeyBindings"#,
        ),
        Patch::insert(
            r"name tags: the settings can be read by apex-hud.js",
            r"const Mf=class{constructor(e){",
            r"window.ApexSettings={manager:this,ids:P.A};",
        ),
        // the player UI switch greys out the other settings of the section while it is off
        Patch::replace(
            r#"name tags: "Players" section of the settings menu, after the audio"#,
            r#"P.A.GhostCarSoundsEnabled),(0,R.gn)(this,qs,"m",go)"#,
            r#"P.A.GhostCarSoundsEnabled),window.ApexHud&&(()=>{const apexBox=(0,R.gn)(this,to,"f"),apexRows=[],apexOnOff=[{title:Ks.getFromLanguage((0,R.gn)(this,so,"f"),"Off"),value:"false"},{title:Ks.getFromLanguage((0,R.gn)(this,so,"f"),"On"),value:"true"}];(0,R.gn)(this,qs,"m",go).call(this,window.ApexHud.tagLabel("section")),(0,R.gn)(this,qs,"m",vo).call(this,window.ApexHud.tagLabel("tags"),apexOnOff,P.A.ApexNameTags,(()=>window.ApexHud.syncTagRows(apexRows))),(0,R.gn)(this,qs,"m",vo).call(this,window.ApexHud.tagLabel("name"),apexOnOff,P.A.ApexNameTagName),apexRows.push(apexBox.lastElementChild),(0,R.gn)(this,qs,"m",vo).call(this,window.ApexHud.tagLabel("time"),apexOnOff,P.A.ApexNameTagTime),apexRows.push(apexBox.lastElementChild),(0,R.gn)(this,qs,"m",Ao).call(this,window.ApexHud.tagLabel("opacity"),P.A.ApexNameTagOpacity,.1,1),apexRows.push(apexBox.lastElementChild),window.ApexHud.syncTagRows(apexRows)})(),(0,R.gn)(this,qs,"m",go)"#,
        ),
        // "Show FPS" (apex-hud.js draws the counter): a row of the Graphics section, after the anti-aliasing
        Patch::replace(
            r#"fps counter: "Show FPS" row of the Graphics section"#,
            r#"P.A.Antialiasing),(0,R.gn)(this,qs,"m",go).call(this,Ks.getFromLanguage((0,R.gn)(this,so,"f"),"Audio"))"#,
            r#"P.A.Antialiasing),window.ApexHud&&(0,R.gn)(this,qs,"m",vo).call(this,window.ApexHud.tagLabel("fps"),[{title:Ks.getFromLanguage((0,R.gn)(this,so,"f"),"Off"),value:"false"},{title:Ks.getFromLanguage((0,R.gn)(this,so,"f"),"On"),value:"true"}],P.A.ApexShowFps),window.ApexFrame&&(0,R.gn)(this,qs,"m",vo).call(this,window.ApexFrame.label("limit"),[{title:"30",value:"30"},{title:"60",value:"60"},{title:"120",value:"120"},{title:"144",value:"144"},{title:"240",value:"240"},{title:window.ApexFrame.label("unlimited"),value:"0"}],P.A.ApexFpsLimit),(0,R.gn)(this,qs,"m",go).call(this,Ks.getFromLanguage((0,R.gn)(this,so,"f"),"Audio"))"#,
        ),
        // every slider of the settings menu shows its value, 0 to 100, on its right
        Patch::replace(
            r"settings sliders show their value",
            r#"o.addEventListener("input",(()=>{const e=parseFloat(o.value)/20;(0,R.gn)(this,lo,"f").set(t,e.toString()),(0,R.gn)(this,Ys,"f").updateSettings(Array.from((0,R.gn)(this,lo,"f")))})),a.appendChild(o),(0,R.gn)(this,to,"f").appendChild(a)}"#,
            r#"o.addEventListener("input",(()=>{const e=parseFloat(o.value)/20;apexValue.textContent=Math.round(100*e).toString(),(0,R.gn)(this,lo,"f").set(t,e.toString()),(0,R.gn)(this,Ys,"f").updateSettings(Array.from((0,R.gn)(this,lo,"f")))})),a.appendChild(o);const apexValue=document.createElement("span");apexValue.className="apex-range-value",apexValue.textContent=Math.round(5*parseFloat(o.value)).toString(),a.appendChild(apexValue),(0,R.gn)(this,to,"f").appendChild(a)}"#,
        ),
        // the car keeps what its tag could show; the tag shows what the settings ask for (null: no tag).
        // The third argument, the time of the run in ms, is the mod's: the game never passes it
        Patch::replace(
            r"name tags: flag, name and time as set",
            r#"setNameTag(e,t){null!=(0,l.gn)(this,ve,"f")&&(0,l.gn)(this,ve,"f").countryCode==e&&(0,l.gn)(this,ve,"f").name==t||"#,
            r#"setNameTag(e,t,apexTime){this.apexTagRaw={countryCode:e,name:t,time:void 0!==apexTime?apexTime:this.apexTagRaw?.time??null};const apexShown=window.ApexHud?window.ApexHud.tagContent(this.apexTagRaw):{countryCode:e,name:t};if(null==apexShown)return void(null!=(0,l.gn)(this,ve,"f")&&((0,l.GG)(this,ve,null,"f"),(0,l.gn)(this,D,"m",Fe).call(this)));e=apexShown.countryCode,t=apexShown.name;null!=(0,l.gn)(this,ve,"f")&&(0,l.gn)(this,ve,"f").countryCode==e&&(0,l.gn)(this,ve,"f").name==t||"#,
        ),
        // a VIP's tag (apex-room.js tells which cars: apexSetVip) has a violet frame (2.26)
        Patch::replace(
            r"name tags: a VIP's framed in violet",
            r#"t.fillStyle="rgba(0,0,0,0.4)",t.fillRect(0,0,e.width,e.height),"#,
            r##"t.fillStyle=this.apexVip?"rgba(46,12,82,0.55)":"rgba(0,0,0,0.4)",t.fillRect(0,0,e.width,e.height),this.apexVip&&(t.strokeStyle="#a24dff",t.lineWidth=8,t.strokeRect(4,4,e.width-8,e.height-8)),"##,
        ),
        Patch::replace(
            r"name tags: a car told it is a VIP's redraws its tag",
            r#"getCarStyle(){return(0,l.gn)(this,Me,"f")}"#,
            r#"apexSetVip(e){!!e!=!!this.apexVip&&(this.apexVip=!!e,null!=(0,l.gn)(this,ve,"f")&&(0,l.gn)(this,D,"m",Fe).call(this))}getCarStyle(){return(0,l.gn)(this,Me,"f")}"#,
        ),
        // so a change in the settings shows at once, even over a running game
        Patch::replace(
            r"name tags: redrawn when their settings change",
            r#"update(e){if((0,l.gn)(this,D,"m",Qe).call(this),"#,
            r#"update(e){if(null!=this.apexTagRaw&&window.ApexHud&&this.apexTagStamp!==window.ApexHud.tagStamp()&&(this.apexTagStamp=window.ApexHud.tagStamp(),this.setNameTag(this.apexTagRaw.countryCode,this.apexTagRaw.name)),(0,l.gn)(this,D,"m",Qe).call(this),"#,
        ),
        // every frame, so a change in the settings shows at once, even over a running game
        Patch::replace(
            r"name tags: hidden or faded as set",
            r#"(0,l.gn)(this,Ae,"f").visible=(0,l.gn)(this,te,"f").hasStarted&&i>=r*r&&i<=a*a,"#,
            r#"const apexTag=window.ApexHud?window.ApexHud.tagOpacity():1;(0,l.gn)(this,Ae,"f").material.opacity=(this.apexTagBase??1)*apexTag,(0,l.gn)(this,Ae,"f").visible=apexTag>0&&(0,l.gn)(this,te,"f").hasStarted&&i>=r*r&&i<=a*a,"#,
        ),
        // the game names only the cars of a multiplayer game: the time trial ghosts get their player's flag,
        // name and time too (your own ghost: your flag)
        Patch::replace(
            r"name tags: on the time trial ghosts",
            r#"n.setCarStyle(e.settings.carStyle),n.audioVolume=(0,R.gn)(this,vs,"f"),(0,R.gn)(this,ta,"m",Cs).call(this),e.car=n"#,
            r#"n.setCarStyle(e.settings.carStyle),null!=e.settings.nickname&&n.setNameTag(e.settings.countryCode??(e.settings.isSelf?(0,R.gn)(this,ha,"f").getCurrentUserProfile().countryCode:null),e.settings.nickname,e.settings.time.numberOfFrames),n.audioVolume=(0,R.gn)(this,vs,"f"),(0,R.gn)(this,ta,"m",Cs).call(this),e.car=n"#,
        ),
        // the opponents picked in the leaderboard keep their country, for the flag of their ghost
        Patch::replace(
            r"name tags: the opponents picked keep their country",
            r"concat([{nickname:t,recordingId:l,isSelf:o}])",
            r"concat([{nickname:t,countryCode:n,recordingId:l,isSelf:o}])",
        ),
        Patch::replace(
            r"name tags: ... up to their ghost",
            r"nickname:e[n].nickname,time:t.time,isSelf:e[n].isSelf})))})));else{const e=r.getRecord(i.profileSlot,u);if(null!=e){const t=i.getCurrentUserProfile();v(",
            r"nickname:e[n].nickname,countryCode:e[n].countryCode,time:t.time,isSelf:e[n].isSelf})))})));else{const e=r.getRecord(i.profileSlot,u);if(null!=e){const t=i.getCurrentUserProfile();v(",
        ),
        // and their name fades with them when they overlap your car
        Patch::replace(
            r"name tags: time trial ghost names fade with their car",
            r"if(null!=t.car){const n=t.car.getPosition().distanceTo(e),i=Math.max(0,Math.min(1,n/5));t.car.setOpacity(i)}",
            r"if(null!=t.car){const n=t.car.getPosition().distanceTo(e),i=Math.max(0,Math.min(1,n/5));t.car.setOpacity(i),t.car.apexTagOpacity(i)}",
        ),
        // formation and race laps: no personal best, no room record, no ghost (qualifying laps count: ApexRoom.countsAsRecord)
        Patch::replace(
            r"formation and race laps are never saved or uploaded as records",
            r"s.addFinishCallback((e=>{const t=e.getTime(),i=e.getRecording(),r=e.getCarStyle();",
            r"s.addFinishCallback((e=>{if(window.ApexRoom&&!window.ApexRoom.countsAsRecord())return;const t=e.getTime(),i=e.getRecording(),r=e.getCarStyle();",
        ),
    ])
}
