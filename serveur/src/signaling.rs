// The rooms: stands in for the PolyTrack servers the game uses to set up a room.
//
// The game itself is peer to peer (WebRTC between the host and each player). A server is only needed to hand out
// invite codes and to pass the WebRTC offer / answer / ICE candidates between the host and a player joining it, in
// the same JSON protocol as the official server. The game adds ?mod=<build> to both WebSocket URLs: a player is only
// let into a room hosted with the same build of the mod.
//
//   WS   /multiplayer/host     host: createInvite -> code; then receives joinInvite / iceCandidate / joinDisconnect
//                              (&account=<session> when the host is logged in: its friends see the room)
//                              roomInfo { info }: what the room list shows, every few seconds
//   WS   /multiplayer/join     player: sends the code and its offer, receives acceptJoin / declineJoin / iceCandidate
//   GET  /rooms?mod=<build>    the public rooms of that build:
//                              [{ code, host, countryCode, track, mode, players, maxPlayers, phase, laps, special, since }]
use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use indexmap::IndexMap;
use rand::RngCore;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

use crate::Shared;
use crate::js;

pub const GAME_VERSION: &str = "0.6.3";
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; // no 0/O or 1/I
const CODE_LENGTH: usize = 6;
const MAX_HOSTS: usize = 200;
pub const MAX_PAYLOAD: usize = 256 * 1024;
const KEEPALIVE: Duration = Duration::from_secs(20);
const MODES: [&str; 5] = ["casual", "competitive", "race", "tournament", "endurance"];

pub enum WsOut {
    Text(String),
    Ping,
    Close,
}
pub type Tx = mpsc::UnboundedSender<WsOut>;

struct Host {
    serial: u64, // which connection holds the code (a code comes back to a host that reconnects)
    tx: Tx,
    key: String,
    build: String,
    joins: HashMap<String, Tx>, // session -> join socket
    info: Option<Value>,
    since: f64,
}

#[derive(Default)]
pub struct Signaling {
    hosts: IndexMap<String, Host>,       // invite code -> host
    code_by_key: HashMap<String, String>, // key -> invite code, lets a host get its code back after a reconnect
    serial: u64,
}

// { version, ...message }: a field set to None is undefined (left out, the version too)
fn send(tx: &Tx, fields: Vec<(&str, Option<Value>)>) {
    let mut out = Map::new();
    out.insert("version".into(), json!(GAME_VERSION));
    for (k, v) in fields {
        match v {
            Some(v) => {
                out.insert(k.to_string(), v);
            }
            None => {
                out.shift_remove(k);
            }
        }
    }
    let _ = tx.send(WsOut::Text(js::stringify(&Value::Object(out))));
}
fn parse(text: &str) -> Option<Value> {
    js::parse(text).filter(|m| m.is_object() || m.is_array())
}
// players type codes by hand: ignore case, spaces and dashes
fn normalize_code(code: Option<&Value>) -> String {
    match code {
        Some(Value::String(s)) => s.to_uppercase().chars().filter(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).collect(),
        _ => String::new(),
    }
}

// What a host says about its room, kept to plain short values: the list shows it to anybody
pub fn room_info(i: Option<&Value>) -> Option<Map<String, Value>> {
    let i = i.filter(|i| i.is_object() || i.is_array())?;
    let f = |k: &str| js::get(i, k);
    let text = |v: Option<&Value>, n: usize| match v {
        Some(Value::String(s)) => {
            let clean: String = s.chars().filter(|c| (*c as u32) > 0x1f).collect();
            js::slice(js::trim(&clean), n)
        }
        _ => String::new(),
    };
    let count = |v: Option<&Value>, max: f64| js::int_value(v).filter(|x| *x >= 0.0 && *x <= max).map(js::num);
    let cc = f("countryCode").and_then(Value::as_str).filter(|c| crate::records::country(c)).map_or(Value::Null, |c| json!(c.to_lowercase()));
    let host = text(f("host"), 32);
    let phase = text(f("phase"), 12);
    let mode = f("mode").and_then(Value::as_str).filter(|m| MODES.contains(m)).unwrap_or("casual");
    let out = json!({
        "host": if host.is_empty() { "?".to_string() } else { host }, "countryCode": cc,
        "track": text(f("track"), 64), "mode": mode,
        "players": count(f("players"), 64.0).unwrap_or(json!(1)), "maxPlayers": count(f("maxPlayers"), 64.0), "phase": if phase.is_empty() { Value::Null } else { json!(phase) },
        "laps": count(f("laps"), 99.0),
        "listed": f("listed") != Some(&Value::Bool(false)), "special": f("special") == Some(&Value::Bool(true)),
    });
    match out {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

impl Signaling {
    pub fn has(&self, code: &str) -> bool {
        self.hosts.contains_key(code)
    }
    pub fn len(&self) -> usize {
        self.hosts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.hosts.is_empty()
    }
    fn new_code(&self) -> String {
        loop {
            let mut bytes = [0u8; CODE_LENGTH];
            rand::thread_rng().fill_bytes(&mut bytes);
            let code: String = bytes.iter().map(|b| CODE_ALPHABET[*b as usize % CODE_ALPHABET.len()] as char).collect();
            if !self.hosts.contains_key(&code) {
                return code;
            }
        }
    }
    // the public rooms of a build, the fullest first
    pub fn rooms_of(&self, build: &str) -> Value {
        let mut rooms: Vec<(f64, f64, Value)> = self
            .hosts
            .iter()
            .filter(|(_, h)| h.build == build && h.info.as_ref().is_some_and(|i| js::get(i, "listed") == Some(&Value::Bool(true))))
            .map(|(code, h)| {
                let mut o = Map::new();
                o.insert("code".into(), json!(code));
                if let Some(Value::Object(info)) = &h.info {
                    for (k, v) in info {
                        if k != "listed" {
                            o.insert(k.clone(), v.clone());
                        }
                    }
                }
                o.insert("since".into(), js::num(h.since));
                (js::f64_of(o.get("players")), h.since, Value::Object(o))
            })
            .collect();
        rooms.sort_by(|a, b| {
            let d = b.0 - a.0;
            let d = if d == 0.0 || d.is_nan() { a.1 - b.1 } else { d };
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        Value::Array(rooms.into_iter().map(|r| r.2).collect())
    }
}

// ------------------------------------------------------------------ the socket
// Runs a socket: what is sent goes through `tx`; each message read goes to on_message; a socket that did not answer
// the last ping (every 20 s: free hosts drop idle connections) is dropped.
async fn run(socket: WebSocket, tx: Tx, mut rx: mpsc::UnboundedReceiver<WsOut>, mut on_message: impl FnMut(String)) {
    let (mut sink, mut stream) = socket.split();
    let writer = tokio::spawn(async move {
        let mut closing = false;
        while let Some(out) = rx.recv().await {
            if closing {
                continue; // a socket closing sends nothing more (ws: readyState !== OPEN)
            }
            let msg = match out {
                WsOut::Text(t) => Message::Text(t.into()),
                WsOut::Ping => Message::Ping(Default::default()),
                WsOut::Close => {
                    closing = true;
                    Message::Close(None)
                }
            };
            if sink.send(msg).await.is_err() {
                break;
            }
        }
    });
    let mut alive = true;
    let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + KEEPALIVE, KEEPALIVE);
    loop {
        tokio::select! {
            msg = stream.next() => match msg {
                Some(Ok(Message::Text(t))) => on_message(t.to_string()),
                Some(Ok(Message::Binary(b))) => on_message(String::from_utf8_lossy(&b).into_owned()),
                Some(Ok(Message::Pong(_))) => alive = true,
                Some(Ok(Message::Ping(_))) => {}
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
            },
            _ = tick.tick() => {
                if !alive {
                    break; // terminate
                }
                alive = false;
                let _ = tx.send(WsOut::Ping);
            }
        }
    }
    drop(tx);
    writer.abort();
}

// ------------------------------------------------------------------ host
// account: the session of the GoofyTrack account hosting, if any: its friends see the room and can join it
pub async fn host(sh: Arc<Shared>, socket: WebSocket, build: String, account: Option<String>) {
    let (tx, rx) = mpsc::unbounded_channel();
    let mut code: Option<String> = None;
    let mut serial = 0;
    let mut listed_by: Option<String> = None; // the account the room is shown for
    let me = tx.clone();
    let sh2 = sh.clone();
    run(socket, tx.clone(), rx, |data| {
        let Some(m) = parse(&data) else {
            let _ = me.send(WsOut::Close);
            return;
        };
        let mut app = sh2.lock();
        let app = &mut *app;
        let sig = &mut app.signaling;
        match js::get(&m, "type").and_then(Value::as_str) {
            Some("ping") => send(&me, vec![("type", Some(json!("pong")))]),
            Some("createInvite") => {
                if code.is_none() {
                    let previous = js::get(&m, "key").and_then(Value::as_str).and_then(|k| sig.code_by_key.get(k)).cloned();
                    let c = match previous {
                        Some(p) if !sig.hosts.contains_key(&p) => p,
                        _ if sig.hosts.len() >= MAX_HOSTS => {
                            return send(&me, vec![("type", Some(json!("error"))), ("error", Some(json!("TotalHostLimit")))]);
                        }
                        _ => sig.new_code(),
                    };
                    let mut k = [0u8; 16];
                    rand::thread_rng().fill_bytes(&mut k);
                    let key = hex::encode(k);
                    sig.code_by_key.retain(|_, v| *v != c);
                    sig.code_by_key.insert(key.clone(), c.clone());
                    sig.serial += 1;
                    serial = sig.serial;
                    sig.hosts.insert(c.clone(), Host { serial, tx: me.clone(), key, build: build.clone(), joins: HashMap::new(), info: None, since: js::now() });
                    listed_by = app.accounts.host_room(account.as_deref(), &c);
                    code = Some(c);
                }
                let c = code.as_ref().unwrap();
                let key = app.signaling.hosts[c].key.clone();
                let nickname = js::get(&m, "nickname").and_then(Value::as_str).map_or(Value::Null, |n| json!(js::slice(n, 32)));
                // timeoutMilliseconds null: the code stays valid as long as the host is connected
                send(&me, vec![
                    ("type", Some(json!("createInvite"))), ("inviteCode", Some(json!(c))), ("key", Some(json!(key))),
                    ("timeoutMilliseconds", Some(Value::Null)), ("censoredNickname", Some(nickname)),
                ]);
            }
            Some("roomInfo") => {
                if let Some(c) = &code {
                    let mut info = room_info(js::get(&m, "info"));
                    // a special tournament (the official ones): only a creator's room can say so
                    if let Some(i) = info.as_mut() {
                        let special = i.get("special") == Some(&Value::Bool(true)) && app.accounts.creator_of(account.as_deref()).is_some();
                        i.insert("special".into(), json!(special));
                    }
                    if let Some(h) = app.signaling.hosts.get_mut(c) {
                        h.info = info.map(Value::Object);
                    }
                }
            }
            Some(t @ ("acceptJoin" | "declineJoin" | "iceCandidate")) => {
                let join = code.as_ref().and_then(|c| sig.hosts.get(c)).and_then(|h| js::str_of(js::get(&m, "session")).and_then(|s| h.joins.get(s)));
                let Some(join) = join else { return };
                let fields: Vec<(&str, Option<Value>)> = match &m {
                    Value::Object(o) => o.iter().filter(|(k, _)| *k != "session").map(|(k, v)| (k.as_str(), Some(v.clone()))).collect(),
                    _ => vec![],
                };
                send(join, fields);
                if t == "declineJoin" {
                    let _ = join.send(WsOut::Close);
                }
            }
            _ => {}
        }
    })
    .await;
    let Some(c) = code else { return };
    let mut app = sh.lock();
    if let Some(key) = &listed_by {
        app.accounts.unlist_room(key, &c);
    }
    if app.signaling.hosts.get(&c).is_some_and(|h| h.serial == serial) {
        let host = app.signaling.hosts.shift_remove(&c).unwrap();
        for join in host.joins.values() {
            send(join, vec![("type", Some(json!("error"))), ("error", Some(json!("ExpiredInvite")))]);
            let _ = join.send(WsOut::Close);
        }
    }
    println!("room {c} closed ({} open)", app.signaling.hosts.len());
}

// ------------------------------------------------------------------ player joining a host
pub async fn join(sh: Arc<Shared>, socket: WebSocket, build: String) {
    let (tx, rx) = mpsc::unbounded_channel();
    let mut host: Option<(String, u64)> = None;
    let session = uuid();
    let me = tx.clone();
    let sh2 = sh.clone();
    run(socket, tx.clone(), rx, |data| {
        let Some(m) = parse(&data) else {
            let _ = me.send(WsOut::Close);
            return;
        };
        let mut app = sh2.lock();
        let ice = sh2.ice.clone();
        let sig = &mut app.signaling;
        let Some((code, serial)) = &host else {
            // first message: the invite code and the WebRTC offer
            let code = normalize_code(js::get(&m, "inviteCode"));
            let Some(h) = sig.hosts.get_mut(&code) else {
                send(&me, vec![("type", Some(json!("error"))), ("error", Some(json!("ExpiredInvite")))]);
                let _ = me.send(WsOut::Close);
                return;
            };
            if h.build != build {
                println!("room {code}: refused build {build} (host runs {})", h.build);
                send(&me, vec![("type", Some(json!("declineJoin"))), ("reason", Some(json!("IncompatibleMods")))]);
                let _ = me.send(WsOut::Close);
                return;
            }
            h.joins.insert(session.clone(), me.clone());
            let f = |k: &str| js::get(&m, k).cloned();
            send(&h.tx, vec![
                ("type", Some(json!("joinInvite"))), ("session", Some(json!(session))), ("offer", f("offer")), ("version", f("version")),
                ("mods", f("mods")), ("isModsVanillaCompatible", f("isModsVanillaCompatible")), ("nickname", f("nickname")),
                ("countryCode", f("countryCode")), ("carStyle", f("carStyle")), ("iceServers", Some(ice)),
            ]);
            host = Some((code, h.serial));
            return;
        };
        let has_candidate = matches!(&m, Value::Object(o) if o.contains_key("candidate"));
        if has_candidate
            && let Some(h) = sig.hosts.get(code).filter(|h| h.serial == *serial) {
                send(&h.tx, vec![("type", Some(json!("iceCandidate"))), ("session", Some(json!(session))), ("candidate", js::get(&m, "candidate").cloned())]);
            }
    })
    .await;
    let Some((code, serial)) = host else { return };
    let mut app = sh.lock();
    if let Some(h) = app.signaling.hosts.get_mut(&code).filter(|h| h.serial == serial) {
        h.joins.remove(&session);
        send(&h.tx, vec![("type", Some(json!("joinDisconnect"))), ("session", Some(json!(session)))]);
    }
}

// crypto.randomUUID()
fn uuid() -> String {
    let mut b = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut b);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h = hex::encode(b);
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_info_kept_short_and_plain() {
        let i = json!({ "host": " Bob\u{1}by ", "countryCode": "FR", "track": "x", "mode": "drift", "players": 3.0, "maxPlayers": 99, "laps": 5, "listed": 0, "special": "yes" });
        let out = Value::Object(room_info(Some(&i)).unwrap());
        assert_eq!(
            js::stringify(&out),
            r#"{"host":"Bobby","countryCode":"fr","track":"x","mode":"casual","players":3,"maxPlayers":null,"phase":null,"laps":5,"listed":true,"special":false}"#
        );
        assert!(room_info(Some(&json!("text"))).is_none());
    }

    #[test]
    fn codes_typed_by_hand() {
        assert_eq!(normalize_code(Some(&json!("ab-c d2"))), "ABCD2");
        assert_eq!(normalize_code(Some(&json!(12))), "");
    }

    #[test]
    fn version_first_and_undefined_left_out() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        send(&tx, vec![("type", Some(json!("joinInvite"))), ("version", None), ("offer", Some(json!(1)))]);
        send(&tx, vec![("type", Some(json!("x"))), ("version", Some(json!("0.5")))]);
        let text = |o: Option<WsOut>| match o {
            Some(WsOut::Text(t)) => t,
            _ => String::new(),
        };
        assert_eq!(text(rx.try_recv().ok()), r#"{"type":"joinInvite","offer":1}"#);
        assert_eq!(text(rx.try_recv().ok()), r#"{"version":"0.5","type":"x"}"#);
    }
}
