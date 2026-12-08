//! Patches that send the game to the GoofyTrack server instead of the PolyTrack one: leaderboards, rooms, ICE servers.

use super::{Ctx, Patch};
use crate::js;
use anyhow::Result;

/// Leaderboards (apex-records.js, server/records.js).
pub fn leaderboards(ctx: &Ctx) -> Result<Vec<Patch>> {
    Ok(vec![
        // Every board is on the GoofyTrack server since 2.29: the mod's circuits and the official tracks alike (no request
        // goes to PolyTrack's server any more). Same requests, same answers, other server. Each record keeps the car it was
        // set with.
        Patch::replace(
            r"leaderboards: board",
            r#"let a="https://vps.kodub.com/"+(0,R.gn)(this,Af,"f")+"leaderboard?version=0.6.3&trackId="+t+"#,
            cat![
                r"let a=",
                js::json_str(&cat![ctx.server_url, r"leaderboard?version=0.6.3&trackId="]),
                r"+t+"
            ],
        ),
        Patch::replace(
            r"leaderboards: own entry",
            r#"const i="https://vps.kodub.com/"+(0,R.gn)(this,Af,"f")+"leaderboardUserEntry?version=0.6.3&trackId="+t+"#,
            cat![
                r"const i=",
                js::json_str(&cat![ctx.server_url, r"leaderboardUserEntry?version=0.6.3&trackId="]),
                r"+t+"
            ],
        ),
        Patch::replace(
            r"leaderboards: recordings",
            r#"const t="https://vps.kodub.com/"+(0,R.gn)(this,Af,"f")+"recordings?version=0.6.3&ids="+e.join(",")"#,
            cat![
                r"const t=",
                js::json_str(&cat![ctx.server_url, r"recordings?version=0.6.3&ids="]),
                r#"+e.join(",")"#
            ],
        ),
        // signed with a secret derived from the token, never with the PolyTrack token itself
        Patch::replace(
            r"leaderboards: upload",
            r#"const o="https://vps.kodub.com/"+(0,R.gn)(this,Af,"f")+"leaderboard";let d="version=0.6.3&userToken="+encodeURIComponent(e)+"#,
            cat![
                r"const o=",
                js::json_str(&cat![ctx.server_url, r"leaderboard"]),
                r#";let d="version=0.6.3&userToken="+encodeURIComponent(window.ApexRecords.secret(e))+"&userTokenHash="+window.ApexRecords.hash(e)+"&build="#,
                js::encode_uri_component(&ctx.build_id),
                r#""+(window.ApexGamepad&&window.ApexGamepad.padRun()?(window.ApexGamepad.markPad(h),"&input=pad"):"")+"#
            ],
        ),
        // the player behind each entry: their GoofyTrack profile card (apex-account.js, boardEntry)
        Patch::replace(
            r"leaderboards: the player of each entry",
            r"isSelf:t.userId==e}",
            r"isSelf:t.userId==e,apexUserId:t.userId,apexInput:t.input}",
        ),
    ])
}

/// The rest of PolyTrack's server, answered in the game.
pub fn polytrack_server(ctx: &Ctx) -> Result<Vec<Patch>> {
    Ok(vec![
        // The profile kept online, the verifiers' tools and the admin's Track of the Week list only exist on PolyTrack's
        // server, and need the player's own token: GoofyTrack never sends it anywhere. The game keeps its profile itself
        // (and a GoofyTrack account its own copy: apex-account.js); the rest is not available.
        Patch::replace(
            r"no online PolyTrack profile: nothing to send",
            cat![ctx.original_method(r"submitUserProfile(e,t,n,i){", r"verifyRecordings(e,t,n,i,r){")?],
            r"submitUserProfile(e,t,n,i){return Promise.resolve()}",
        ),
        Patch::replace(
            r"no verifier tools: nothing to verify",
            cat![ctx.original_method(r"verifyRecordings(e,t,n,i,r){", r"getUser(e){")?],
            r"verifyRecordings(e,t,n,i,r){return Promise.resolve({unverifiedRecordings:[],exhaustive:!0,estimatedRemaining:0})}",
        ),
        // null: no profile online, the game keeps its own
        Patch::replace(
            r"no online PolyTrack profile: nothing to load",
            cat![ctx.original_method(r"getUser(e){", r"createMultiplayerHostWebSocket(){")?],
            r"getUser(e){return Promise.resolve(null)}",
        ),
        Patch::replace(
            r"no admin tools: Track of the Week list",
            cat![ctx.original_method(r"async getAdminTrackOfTheWeekList(e){", r"async setAdminTrackOfTheWeek(")?],
            r#"async getAdminTrackOfTheWeekList(e){throw new Error("Not available in GoofyTrack")}"#,
        ),
        Patch::replace(
            r"no admin tools: setting the Track of the Week",
            cat![ctx.original_method(r"async setAdminTrackOfTheWeek(", r"};var xf,kf")?],
            r#"async setAdminTrackOfTheWeek(e,t,n,i,r,a,s,o,l,c){throw new Error("Not available in GoofyTrack")}"#,
        ),
    ])
}

/// Our own matchmaking server.
pub fn matchmaking(ctx: &Ctx) -> Result<Vec<Patch>> {
    Ok(vec![
        // Rooms are set up through server/ instead of PolyTrack's server.
        // The game refuses multiplayer when it finds modified physics or assets; with our server that is allowed,
        // so the game can be changed freely as long as every player runs the same build.
        // + the account hosting, if logged in: its friends see the room and can join it (apex-account.js);
        // the room list (apex-lobby.js) keeps the socket, to tell the server what the room is about
        Patch::replace(
            r"rooms are hosted through the GoofyTrack server",
            r#"createMultiplayerHostWebSocket(){if(this.determinismState!=Mo.Ok)throw new Error("WebSocket creation not allowed with non-deterministic physics");return new WebSocket("https://vps.kodub.com/"+(0,R.gn)(this,Af,"f")+"multiplayer/host")}"#,
            cat![
                r"createMultiplayerHostWebSocket(){const apexSocket=new WebSocket(",
                js::json_str(&cat![ctx.server_url, r"multiplayer/host", ctx.server_query]),
                r#"+(window.ApexAccount?window.ApexAccount.hostQuery():""));return window.ApexLobby?window.ApexLobby.hostSocket(apexSocket):apexSocket}"#
            ],
        ),
        // apex-lobby.js notes the code joined: friends can follow the player into that room
        Patch::replace(
            r"rooms are joined through the GoofyTrack server",
            r#"createMultiplayerJoinWebSocket(){if(this.determinismState!=Mo.Ok)throw new Error("WebSocket creation not allowed with non-deterministic physics");return new WebSocket("https://vps.kodub.com/"+(0,R.gn)(this,Af,"f")+"multiplayer/join")}"#,
            cat![
                r"createMultiplayerJoinWebSocket(){const apexSocket=new WebSocket(",
                js::json_str(&cat![ctx.server_url, r"multiplayer/join", ctx.server_query]),
                r");return window.ApexLobby?window.ApexLobby.joinSocket(apexSocket):apexSocket}"
            ],
        ),
        // the server turns away a player whose build differs from the host's with the "incompatible mods" reason
        Patch::replace(
            r"a different build is reported as such when joining",
            r#"case"mods-not-vanilla-compatible":n=(0,R.gn)(this,bc,"f").get("Error: Incompatible mods");"#,
            r#"case"mods-not-vanilla-compatible":n=window.ApexRoom?window.ApexRoom.buildMismatch():(0,R.gn)(this,bc,"f").get("Error: Incompatible mods");"#,
        ),
        Patch::replace(
            r"ICE servers come from the GoofyTrack server",
            r#"const n="https://vps.kodub.com/"+(0,R.gn)(this,Af,"f")+"iceServers?version=0.6.3""#,
            cat![r"const n=", js::json_str(&cat![ctx.server_url, r"iceServers?version=0.6.3"])],
        ),
    ])
}

/// Invite codes.
pub fn invite_codes(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![Patch::replace(
        r"invite code renews itself when it expires",
        r"n=setTimeout((()=>{n=null,e.close()}),r)",
        r#"n=setTimeout((()=>{n=null,e.close(),setTimeout((()=>{(0,R.gn)(this,Gn,"f")||this.renewInvite(!0)}),1500)}),r)"#,
    )])
}
