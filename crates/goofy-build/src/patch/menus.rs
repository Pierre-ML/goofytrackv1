//! Patches of the menus: settings, garage over a game, music, account, footer, credits.

use super::consts::*;
use super::{Ctx, Patch};
use crate::js;
use anyhow::Result;
use serde_json::{json, Value};

/// Settings while driving.
pub fn settings_while_driving(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // The home screen's settings menu can be opened over a game too, from the game's toolbar: same
        // menu, same objects. While it is open the game takes it as a dialog: the car and its keys ignore input.
        Patch::insert_before(
            r"settings menu can be opened from anywhere",
            r#"const x=document.createElement("button");x.className="button button-image",x.innerHTML='<img src="images/settings.svg">'"#,
            r#"window.apexOpenSettings=()=>{if(window.apexSettingsOpen)return;const apexMenu=new bo(document.getElementById("ui"),t,n,i,r,a,d,(()=>{apexMenu.dispose(),window.apexSettingsOpen=!1}));window.apexSettingsOpen=!0};"#,
        ),
        // the garage (2.26, apex-livery.js): greyed out where it cannot open (a race, a tournament)
        Patch::replace(
            r"settings button in the game toolbar",
            r#"v.addEventListener("click",(()=>{t.playUIClick(),o()})),m.appendChild(v),(0,R.gn)(this,gi,"f").push(v),null==s)"#,
            r#"v.addEventListener("click",(()=>{t.playUIClick(),o()})),m.appendChild(v),(0,R.gn)(this,gi,"f").push(v),window.apexOpenSettings&&(()=>{const e=document.createElement("button");e.className="button",e.innerHTML='<img class="button-icon" src="images/settings.svg"> ',e.append(document.createTextNode(n.get("Settings"))),e.addEventListener("click",(()=>{t.playUIClick(),window.apexOpenSettings()})),m.appendChild(e),(0,R.gn)(this,gi,"f").push(e)})(),window.ApexGarage&&(()=>{const e=document.createElement("button");e.className="button apex-garage-button",e.innerHTML='<img class="button-icon" src="images/customize.svg"> ',e.append(document.createTextNode(n.get("Garage"))),e.addEventListener("click",(()=>{t.playUIClick(),window.ApexGarage.open()})),m.appendChild(e),(0,R.gn)(this,gi,"f").push(e)})(),null==s)"#,
        ),
        Patch::replace(
            r"the game treats the settings menu as an open dialog",
            r#"bs=function(){return null!=(0,R.gn)(this,Ba,"f")"#,
            r#"bs=function(){return!!window.apexSettingsOpen||!!window.apexGarageOpen||null!=(0,R.gn)(this,Ba,"f")"#,
        ),
        // Escape closes the settings menu only, not the game behind it; pause and the other keys wait too
        Patch::replace(
            r"game keys are ignored while the settings menu is open",
            r#"window.addEventListener("keydown",(0,R.GG)(this,ds,(e=>{if(!I.ip()){"#,
            r#"window.addEventListener("keydown",(0,R.GG)(this,ds,(e=>{if(!I.ip()&&!window.apexSettingsOpen&&!window.apexGarageOpen){"#,
        ),
    ])
}

/// The garage while driving (2.26, apex-livery.js).
pub fn garage_over_game(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // The garage opens over a game: the game is kept as it is (not updated, so paused; its interface hidden by
        // apex-livery.js) while the garage is the state on screen, and comes back when the garage is left.
        Patch::replace(
            r"the garage can be opened over a game",
            r#"},Q=()=>{o.trigger((async()=>{try{await I.RN("start-editor")}"#,
            r#"},apexGarageOver=window.apexOpenGarage=(apexOpened,apexClosed)=>{o.trigger((async()=>{try{const{default:t}=await i.e(604).then(i.bind(i,7604));await t.initResources();const apexGame=$,apexCamera=apexGame.apexCamera&&apexGame.apexCamera();$=new t(k,w,b,y,d,l,S,r,T,R,e,(()=>{o.trigger((()=>{$.dispose(),$=apexGame,apexGame.apexRebuild&&apexGame.apexRebuild(apexCamera),apexClosed&&apexClosed()}))})),apexOpened&&apexOpened()}catch(e){console.error("GoofyTrack: garage over the game",e),apexClosed&&apexClosed()}}))},Q=()=>{o.trigger((async()=>{try{await I.RN("start-editor")}"#,
        ),
        // the garage loads its own track and mountains into the objects the game shares with it, and empties them when it
        // closes: the game puts its own back (as it built them), and its camera
        Patch::insert_before(
            r"the game can rebuild its world after the garage",
            r#"update(e){const t=(0,R.gn)(this,ta,"m",Ps).call(this);let n;"#,
            r#"apexCamera(){return(0,R.gn)(this,la,"f").camera}apexRebuild(e){const t=(0,R.gn)(this,ra,"f");t.loadTrackData((0,R.gn)(this,Ta,"f")),t.refreshMeshes(),(0,R.gn)(this,aa,"f").generateMountains(t.getBounds()),null!=e&&(0,R.gn)(this,la,"f").setCamera(e)}"#,
        ),
    ])
}

/// Music.
pub fn music(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // "Vroum Vroum" by Teknah, copied next to the game's own music by the build
        Patch::replace(
            r"the mod's music",
            r#"l.load("music",["audio/music.ogg","audio/music.mp3"])"#,
            r#"l.load("music",["audio/goofytrack_music.mp3","audio/music.ogg","audio/music.mp3"]),l.load("galactiv",["audio/goofytrack_galactiv.mp3"]),l.load("shop",["audio/goofytrack_shop.mp3"]),l.load("waiting",["audio/goofytrack_waiting.mp3"]),l.load("garage",["audio/goofytrack_garage.mp3"]),l.load("results",["audio/goofytrack_results.mp3"])"#,
        ),
        // Teknah's tracks, by screen: apex-music.js picks (ApexMusic.pick, the first that matches and has loaded):
        //   "EMPTY"        the Boutique
        //   "SPACING OUT"  the garage and the car customization screen
        //   "RÉSULTATS"    a race's results, the podium
        //   "WAITING"      the track selection menu (after Play) and the page of the track picked
        //   "Vroum Vroum" / "GALACTIV"  everywhere else, one after the other (a random one first)
        // when the wanted track changes, the playing one fades out and the other starts (and fades in) from the top; the
        // menu's two tracks play once each (not looped), and the other one follows when one ends
        Patch::replace(
            r"track selection menu music",
            r#"if(null==(0,R.gn)(this,y,"f")){const e=this.getBuffer("music");if(null!=e&&null!=this.context&&null!=this.destinationMaster){const t=this.context.createBufferSource();t.buffer=e,t.loop=!0;const n=this.context.createGain();n.gain.value=0,t.connect(n),n.connect(this.destinationMaster),t.start(0),(0,R.GG)(this,y,{source:t,gain:n},"f")}}"#,
            r#"const apexMusic=window.ApexMusic?window.ApexMusic.pick(e=>null!=this.getBuffer(e)):"music";if(null!=(0,R.gn)(this,y,"f")&&((0,R.gn)(this,y,"f").key!=apexMusic||(0,R.gn)(this,y,"f").done)){const e=(0,R.gn)(this,y,"f");e.gain.gain.cancelScheduledValues(0),e.gain.gain.setTargetAtTime(0,0,.2),e.done||e.source.stop(this.context.currentTime+1.5),(0,R.GG)(this,y,null,"f")}if(null==(0,R.gn)(this,y,"f")){const e=this.getBuffer(apexMusic);if(null!=e&&null!=this.context&&null!=this.destinationMaster){const t=this.context.createBufferSource();t.buffer=e,t.loop=!(window.ApexMusic&&window.ApexMusic.once(apexMusic));const n=this.context.createGain();n.gain.value=0,t.connect(n),n.connect(this.destinationMaster),t.start(0);const apexPlaying={source:t,gain:n,key:apexMusic},apexAt=this.context.currentTime;t.onended=()=>{null!=this.context&&this.context.currentTime-apexAt>=e.duration-.5&&(apexPlaying.done=!0,window.ApexMusic?.ended(apexMusic))},(0,R.GG)(this,y,apexPlaying,"f"),window.ApexMusic?.started(apexMusic,{context:this.context,at:apexAt,duration:e.duration})}}"#,
        ),
        // the race lets the music play over its results (and the podium): the game kept it off for the whole race
        Patch::replace(
            r"music over a race's results",
            r#"(0,R.gn)(this,tg,"f").update(e,!1,(0,R.gn)(this,eg,"f"))"#,
            r#"(0,R.gn)(this,tg,"f").update(e,!!window.ApexMusic?.allowed("race"),(0,R.gn)(this,eg,"f"))"#,
        ),
        // the music's on/off is the player's (apex-music.js, the home screen's "Now playing")
        Patch::replace(
            r"music on/off from the player",
            r#"get isMusicEnabled(){return(0,R.gn)(this,Vh,"f")&&"#,
            r#"get isMusicEnabled(){return(window.ApexMusic?window.ApexMusic.enabled():(0,R.gn)(this,Vh,"f"))&&"#,
        ),
        // ... so the bottom bar's "Music: On/Off" button goes (made, never shown)
        Patch::replace(
            r"no Music button in the bottom bar",
            r#"(0,R.gn)(this,Fh,"f").appendChild(C),(0,R.gn)(this,Wh,"f").push(C),_();"#,
            r"_();",
        ),
    ])
}

/// Account (apex-account.js).
pub fn account(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // the save of the account logged in comes down before the game reads its own (a few seconds at most):
        // after the storage is open and migrated to the current format, before the profiles and settings are read
        Patch::replace(
            r"account save synced as the game starts",
            r"const e=new nf;await e.initialize(),e.migrate();",
            r"const e=new nf;await e.initialize(),e.migrate(),await(window.ApexAccount&&window.ApexAccount.ready());",
        ),
    ])
}

/// Main menu footer.
pub fn footer(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // the mod's credits, the game's copyright and the music (the mod's own, see the build); no outside links
        Patch::replace(
            "main menu footer: mod credits instead of the social links",
            r#"const t=document.createElement("a");t.href="https://www.kodub.com",t.target="_blank",t.textContent="© 2026 kodub.com - "+e.get("Version")+" 0.6.3",(0,R.gn)(this,_h,"f").appendChild(t);const n=document.createElement("a");n.href="https://opengameart.org/content/sci-fi-theme-1",n.target="_blank",n.textContent='OpenGameArt.org "Sci-fi Theme" by Maou (CC-BY 4.0)',(0,R.gn)(this,_h,"f").appendChild(n);{const e=document.createElement("div");e.className="social-links",(0,R.gn)(this,_h,"f").appendChild(e);{const t=document.createElement("a");t.href="https://www.kodub.com/googleplay/polytrack",t.target="_blank",e.appendChild(t);const n=document.createElement("img");(0,R.gn)(this,ph,"f").hasLoaded()||(n.classList.add("loading"),n.addEventListener("load",(()=>{n.classList.remove("loading")}))),n.src="images/google_play.svg",t.appendChild(n)}const t=document.createElement("a");t.href="https://www.kodub.com/discord/polytrack",t.target="_blank",e.appendChild(t);const n=document.createElement("img");(0,R.gn)(this,ph,"f").hasLoaded()||(n.classList.add("loading"),n.addEventListener("load",(()=>{n.classList.remove("loading")}))),n.src="images/discord.svg",t.appendChild(n);const i=document.createElement("a");i.href="https://www.kodub.com/reddit/polytrack",i.target="_blank",e.appendChild(i);const r=document.createElement("img");(0,R.gn)(this,ph,"f").hasLoaded()||(r.classList.add("loading"),r.addEventListener("load",(()=>{r.classList.remove("loading")}))),r.src="images/reddit.svg",i.appendChild(r)}}"#,
            cat![
                r"for(const[t,n]of",
                footer_json(ctx),
                r#"){const e=document.createElement("a");e.textContent=t,e.title=n,(0,R.gn)(this,_h,"f").appendChild(e)}}"#
            ],
        ),
    ])
}

/// Profile editor (apex-account.js).
pub fn profile_editor(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // the profiles (name, flag, car) and the PolyTrack server they are sent to: the profile card edits the
        // name and flag through them, from the home screen, as the game's own window would
        Patch::replace(
            r"the profile card reaches the game's profiles",
            r"S.syncUserProfile(T);",
            r"S.syncUserProfile(T),window.GoofyGame={profiles:S,api:T};",
        ),
    ])
}

/// Credits in place of "Terms & Privacy".
pub fn credits(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::replace(
            r"menu: the Credits button replaces Terms & Privacy",
            r#"I.innerHTML='<img src="images/gavel.svg">',I.appendChild(document.createTextNode(" "+t.get("Terms & Privacy")))"#,
            cat![
                r#"I.innerHTML='<img src="images/helmet.svg">',I.appendChild(document.createTextNode(" "+("#,
                FRENCH,
                r#"?"Remerciements":"Credits")))"#
            ],
        ),
        Patch::replace(
            r"credits screen: title and people",
            r#"a.textContent=t.get("Terms & Privacy"),(0,R.gn)(this,sh,"f").appendChild(a);const s=document.createElement("div");s.className="container",(0,R.gn)(this,sh,"f").appendChild(s);"#,
            cat![
                r"a.textContent=",
                FRENCH,
                r#"?"Remerciements":"Credits",(0,R.gn)(this,sh,"f").appendChild(a);const s=document.createElement("div");s.className="container",(0,R.gn)(this,sh,"f").appendChild(s);"#,
                CREDITS_JSON,
                r#".forEach((([apexName,apexFr,apexEn,apexIcon])=>{const e=document.createElement("div");e.className="box apex-credit",s.appendChild(e);const t=document.createElement("img");t.className="icon",t.src="images/"+apexIcon+".svg",e.appendChild(t);const n=document.createElement("h3");n.textContent=apexName,e.appendChild(n);const i=document.createElement("p");i.textContent="#,
                FRENCH,
                r"?apexFr:apexEn,e.appendChild(i)}));if(0){"
            ],
        ),
        Patch::replace(
            r"credits screen: the game's terms boxes are left out",
            r#"i.appendChild(o)}const g=document.createElement("div");g.className="button-bar""#,
            r#"i.appendChild(o)}}const g=document.createElement("div");g.className="button-bar""#,
        ),
    ])
}

/// The lines of the main menu footer, one each (the first one shows the build in its tooltip).
fn footer_json(ctx: &Ctx) -> String {
    const FOOTER: [&str; 3] = [
        "2026 - GoofyGames®",
        "\"PolyTrack\" copy by Julio & Shyn -  All Credits to Kodub.com",
        "Game Music by Teknah",
    ];
    let lines: Vec<Value> = FOOTER
        .iter()
        .enumerate()
        .map(|(i, line)| {
            json!([
                line,
                if i == 0 {
                    format!("GoofyTrack {} - build {}", ctx.mod_version, ctx.build_id)
                } else {
                    String::new()
                }
            ])
        })
        .collect();
    js::stringify(&Value::Array(lines))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_footer_shows_the_build_in_its_first_line() {
        let ctx = Ctx::for_tests();
        assert_eq!(
            footer_json(&ctx),
            r#"[["2026 - GoofyGames®","GoofyTrack 2.30 - build 2.30-12345678"],["\"PolyTrack\" copy by Julio & Shyn -  All Credits to Kodub.com",""],["Game Music by Teknah",""]]"#
        );
    }
}
