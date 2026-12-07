//! Patches of the track selection: the mods tracks in the official list, the tournaments tab, the Track of the Week.

use super::{Ctx, Patch};
use crate::js;
use crate::tracks::{ModTrack, MOD_TRACKS};
use anyhow::Result;
use serde_json::Value;

/// The mod's tracks in the official list, tournaments tab.
pub fn mod_tracks(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // A string group gets its own heading, above Summer / Winter / Desert. These tracks do not exist on
        // the game's leaderboard server: their leaderboards are kept by the GoofyTrack server (see below).
        Patch::replace(
            "mod tracks are listed with the official tracks",
            r#"thumbnail:"tracks/official/thumbnails/desert5.png"}].map((e=>({id:e.id,group:e.environment,"#,
            cat![
                r#"thumbnail:"tracks/official/thumbnails/desert5.png"},"#,
                MOD_TRACKS.iter().map(listed).collect::<Vec<_>>().join(","),
                r"].map((e=>({id:e.id,group:e.group??e.environment,",
            ],
        ),
        // the mod groups come first: their heading is put at the top instead of after the others
        // the mod groups come first: their heading is put at the top instead of after the others
        Patch::replace(
            "mod track groups are listed first",
            r#""string"==typeof t){n.appendChild(e);const i=document.createElement("div");i.className="group-title""#,
            cat![
                r#""string"==typeof t){"#,
                mod_groups_json(),
                r#".includes(t)?n.prepend(e):n.appendChild(e);const i=document.createElement("div");i.className="group-title""#
            ],
        ),
        // The community tracks join them too, grouped by environment (Summer, Winter, Desert, Riviera) after the game's
        // own: one list under the game's headings, which "next track" goes through in the order shown (the mod tracks
        // stay last). Records and boards work the same for both. The list is left at hand for the Track of the Week (below).
        Patch::replace(
            r"community tracks are listed with the official tracks",
            r#"saveTime:null}))),"f");const i=(0,R.gn)(this,au,"f").getAllCustomTrackNames();"#,
            r#"saveTime:null}))),"f");{const apexRank=e=>e==Cl.A.Summer?0:e==Cl.A.Winter?1:e==Cl.A.Desert?2:3,apexOfficial=(0,R.gn)(this,eu,"f");(0,R.GG)(this,eu,[...apexOfficial.filter((e=>"string"!=typeof e.group)),...(0,R.gn)(this,tu,"f").map((e=>({...e,group:e.environment})))].sort(((e,t)=>apexRank(e.environment)-apexRank(t.environment))).concat(apexOfficial.filter((e=>"string"==typeof e.group))),"f"),(0,R.GG)(this,tu,[],"f"),window.ApexOfficialTracks=(0,R.gn)(this,eu,"f")}const i=(0,R.gn)(this,au,"f").getAllCustomTrackNames();"#,
        ),
        // The community tab is gone: the official tab is the first one again, swiping goes from it straight to the custom
        // tracks, and a tab remembered as "community" opens the official one. Its button opens the tournaments instead
        // (apex-tournament.js), which are handed the track selection's own way of starting a track: "Drive" on a time trial
        // tournament starts its track as a click on it in the list would.
        Patch::replace(
            r"tournaments tab in place of the community tab",
            r#"(0,i.gn)(this,A,"m",ae).call(this,"community")})),v.appendChild((0,i.gn)(this,P,"f"));"#,
            r#"window.ApexTournament?window.ApexTournament.open():(0,i.gn)(this,A,"m",ae).call(this,"community")})),window.ApexTournament&&(v.appendChild((0,i.gn)(this,P,"f")),window.ApexTournament.selection((apexT=>(0,i.gn)(this,_,"f").call(this,apexT.trackMetadata,apexT.environment,(async()=>(await apexT.loadCallback()).trackData),"official",apexT.id,apexT.thumbnail))));"#,
        ),
        // the time trial's track is picked in the list itself: while the tournaments ask for one, the next track clicked
        // goes to them instead of opening it
        Patch::replace(
            r"tournaments tab: a track clicked can be the tournament one",
            r#"(0,i.GG)(this,_,f,"f"),(0,i.GG)(this,C,document.createElement("div"),"f")"#,
            r#"(0,i.GG)(this,_,window.ApexTournament?window.ApexTournament.wrapPick(f):f,"f"),(0,i.GG)(this,C,document.createElement("div"),"f")"#,
        ),
        Patch::replace(
            r"tournaments tab: its name",
            r#"(0,i.gn)(this,P,"f").append(document.createTextNode((0,i.gn)(this,b,"f").get("Community tracks")))"#,
            r#"(0,i.gn)(this,P,"f").append(document.createTextNode(window.ApexTournament?window.ApexTournament.label():(0,i.gn)(this,b,"f").get("Community tracks")))"#,
        ),
        Patch::replace(
            r"no community tab: swipe",
            r#"t>0?"community"==pe?(0,i.gn)(this,A,"m",ae).call(this,"official"):"custom"==pe&&(0,i.gn)(this,A,"m",ae).call(this,"community"):"official"==pe?(0,i.gn)(this,A,"m",ae).call(this,"community"):"community"==pe&&(0,i.gn)(this,A,"m",ae).call(this,"custom")"#,
            r#"t>0?"custom"==pe&&(0,i.gn)(this,A,"m",ae).call(this,"official"):"official"==pe&&(0,i.gn)(this,A,"m",ae).call(this,"custom")"#,
        ),
        // the tabs: Official, Custom, then the tournaments
        Patch::replace(
            r"tournaments tab last",
            r#"v.appendChild((0,i.gn)(this,I,"f"));const ne="#,
            r#"v.appendChild((0,i.gn)(this,I,"f")),window.ApexTournament&&v.appendChild((0,i.gn)(this,P,"f"));const ne="#,
        ),
        Patch::replace(
            r"no community tab: remembered tab",
            r#"if("official"==e||"community"==e||"custom"==e)return e"#,
            r#"if("official"==e||"custom"==e)return e"#,
        ),
        // no track codes pasted in (2.29): the custom tab only holds the tracks made in the editor. Exporting a track
        // (its code, from the editor) stays, and so do the tracks a room's host sends.
        Patch::replace(r"no track import", r"m.appendChild(fe),", r""),
    ])
}

/// Track of the Week (server/weekly.js).
pub fn track_of_the_week(ctx: &Ctx) -> Result<Vec<Patch>> {
    Ok(vec![
        // One of the official tracks above, drawn each week by the GoofyTrack server instead of PolyTrack's. The server
        // only gives its id and end time: the game takes the rest from its own list, and loads it from the game files
        // like the other official tracks (it is then played as one: records, "next track"). Shown at the top of the
        // official tab, sized like its rows of tracks.
        Patch::replace(
            r"Track of the Week from the GoofyTrack server",
            cat![ctx.original_method(r"async getTrackOfTheWeek(){", r"async loadTrackCodeFromUrl(")?],
            cat![
                r#"async getTrackOfTheWeek(){return new Promise(((t,n)=>{const i=new XMLHttpRequest;i.timeout=(0,R.gn)(this,gf,"f"),i.overrideMimeType("text/plain"),i.onreadystatechange=()=>{if(i.readyState==XMLHttpRequest.DONE)if(200==i.status)try{const e=JSON.parse(i.responseText),r=new Date(e.serverTime),a=null==e.current?null:(window.ApexOfficialTracks??[]).find((t=>t.id==e.current.trackId));if(null==a)return void t({current:null});const s=new Date(e.current.endTime);if(isNaN(r.getTime())||isNaN(s.getTime()))return void n(new Error("Invalid dates"));t({current:{trackId:a.id,trackMetadata:a.trackMetadata,environment:a.environment,thumbnailUrl:a.thumbnail,coverUrl:null,trackUrl:null,endTime:s,clientEndTime:new Date(s.getTime()+(Date.now()-r.getTime())),apexLoad:a.loadCallback}})}catch(e){n(new Error("Unknown error: "+String(e)))}else n(new Error("Failed to connect to server"))},i.open("GET","#,
                js::json_str(&cat![ctx.server_url, r"trackOfTheWeek"]),
                r",!0),i.send()}))}"
            ],
        ),
        Patch::replace(
            r"Track of the Week is loaded from the game files",
            r#"(async()=>{let e;try{e=await(0,i.gn)(this,x,"f").loadTrackCodeFromUrl(r.trackUrl)}catch(e){throw console.error(e),new ue.A}const t=ce.A.fromExportString(e);if(null==t)throw new ue.A;return t.trackData}),"community",r.trackId,r.thumbnailUrl)"#,
            r#"(async()=>{if(null!=r.apexLoad)return(await r.apexLoad()).trackData;let e;try{e=await(0,i.gn)(this,x,"f").loadTrackCodeFromUrl(r.trackUrl)}catch(e){throw console.error(e),new ue.A}const t=ce.A.fromExportString(e);if(null==t)throw new ue.A;return t.trackData}),null!=r.apexLoad?"official":"community",r.trackId,r.thumbnailUrl)"#,
        ),
        // a thumbnail of the game files, not of another site
        Patch::replace(
            r"Track of the Week thumbnail",
            r#"t.crossOrigin="anonymous",t.loading="lazy",t.className="thumbnail loading""#,
            r#"null==r.apexLoad&&(t.crossOrigin="anonymous"),t.loading="lazy",t.className="thumbnail loading""#,
        ),
        Patch::replace(
            r"Track of the Week in the official tab",
            r#"const r=document.createElement("div");t.appendChild(r),(0,i.gn)(this,A,"m",ne).call(this,r);"#,
            r#"const r=document.createElement("div");e.prepend(r),(0,i.gn)(this,A,"m",ne).call(this,r);"#,
        ),
        Patch::replace(
            r"Track of the Week sized when the official tab opens",
            r#"(0,i.gn)(this,L,"f").classList.add("open"),(0,i.gn)(this,z,"f").classList.remove("open"),(0,i.gn)(this,U,"f").classList.remove("open")):"community"==e?"#,
            r#"(0,i.gn)(this,L,"f").classList.add("open"),(0,i.gn)(this,z,"f").classList.remove("open"),(0,i.gn)(this,U,"f").classList.remove("open"),(0,i.gn)(this,A,"m",re).call(this)):"community"==e?"#,
        ),
        // as wide as a whole number of track cards: the theme makes them wider than the game's 236 px
        Patch::replace(
            r"Track of the Week sized on the track cards",
            r#"const e=236,t=Math.floor((0,i.gn)(this,F,"f").parentElement.clientWidth/e);"#,
            r#"const e=document.querySelector(".track-selection-ui .tracks-container.open .track:not(.track-of-the-week)")?.offsetWidth||236,t=Math.max(1,Math.floor((0,i.gn)(this,F,"f").parentElement.clientWidth/e));"#,
        ),
    ])
}

/// A mod track as the game's list of official tracks writes it.
fn listed(track: &ModTrack) -> String {
    cat![
        "{id:",
        js::json_str(track.id),
        ",group:",
        js::json_str(track.group),
        ",trackMetadata:{name:",
        js::json_str(track.name),
        ",author:",
        js::json_str(track.author),
        ",lastModified:new Date(",
        js::json_str(track.last_modified),
        ")},environment:Cl.A.Summer,trackUrl:",
        js::json_str(&format!("tracks/official/{}", track.file)),
        ",thumbnail:",
        js::json_str(&format!("tracks/official/thumbnails/{}", track.thumbnail)),
        "}",
    ]
}

/// The groups of the mod's tracks, each once, in the order of the tracks.
fn mod_groups_json() -> String {
    let mut groups: Vec<&str> = Vec::new();
    for track in &MOD_TRACKS {
        if !groups.contains(&track.group) {
            groups.push(track.group);
        }
    }
    js::stringify(&Value::from(groups))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_track_is_listed_like_the_games_own() {
        let track = &MOD_TRACKS[0];
        assert_eq!(
            listed(track),
            r#"{id:"dd4d3636b347118d57dcb7ea309bb553c4c1e35bf6252d4d77ad705c2cb6fec2",group:"Circuits",trackMetadata:{name:"Killer Loop",author:"Julio",lastModified:new Date("2026-10-08T12:00:00.000Z")},environment:Cl.A.Summer,trackUrl:"tracks/official/killer_loop.track",thumbnail:"tracks/official/thumbnails/killer_loop.png"}"#
        );
    }

    #[test]
    fn the_groups_are_listed_once() {
        assert_eq!(mod_groups_json(), r#"["Circuits"]"#);
    }
}
