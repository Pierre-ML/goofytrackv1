// GoofyTrack accounts: one save per player, shared by all the PCs they play on (apex-account.js).
//
// The save is encrypted by the game with a key derived from the password, and the password itself never leaves the
// PC: the server only sees the "auth" key derived from it, and keeps a scrypt hash of it. What it stores is an opaque
// blob, with a version number so that two PCs saving at once do not overwrite each other (409 with the newer save).
//
//   POST /account/register  { name, auth }           -> { name, id, verified, session, version: 0 }
//   POST /account/login     { name, auth }           -> { name, keyName, id, verified, session, version, blob, wrap, recovery }
//   GET  /account/save[?have=<version>]              -> { version, blob } (no blob when the PC already has that version)
//   PUT  /account/save      { version, blob }        -> { version }, or 409 { version, blob }
//   POST /account/logout
//   POST /account/password  { auth, newAuth, wrap }  POST /account/recovery { recoveryAuth, wrap }
//   POST /account/recover   { name, recoveryAuth }   POST /account/reset { name, recoveryAuth, auth, wrap }
//   POST /account/keyname   { name }                 -> { keyName }
//   POST /account/presence  { profile, state, room } -> { id, verified, badges, unlocks, eco, news, requests, online, ... }
//   POST /account/unlock    { id, item, give }       POST /account/coins { id, coins }      (creators)
//   GET  /account/friends   POST /account/friends { action: 'add' | 'accept' | 'decline' | 'cancel' | 'remove', id }
//   GET  /account/economy   POST /account/chest | bundle | craft | scrap | race | finish | starter   (economy.rs)
//   GET  /account/market    POST /account/market                                               (market.rs)
//   GET  /account/player?name= | ?id= | ?hash=       a player's public card
//   GET  /account/rankings?stat=                     the players ranked on one stat of their card
// All but register, login, recover, reset, keyname, player and rankings take "Authorization: Bearer <session>".
//
// The accounts are kept as plain JSON values, exactly as the JS server wrote them (accounts.json, or one file per
// account in the gist "GoofyTrack accounts"): every field survives a round trip through either server.
use indexmap::{IndexMap, IndexSet};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock};

use crate::economy::Economy;
use crate::js::{self, Obj};
use crate::records::{Records, hex64, sha256};
use crate::store::{self, Save, Timer};
use crate::weekly::Weekly;
use crate::market;

pub mod config;
pub mod routes;
#[cfg(test)]
mod tests;

use config::{CONFIG, key_of, n};

pub const GIST_DESCRIPTION: &str = "GoofyTrack accounts";
pub static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\p{L}\p{N}_.\-]{3,20}$").unwrap());
static WRAP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9+/=]{40,200}$").unwrap()); // a 32-byte key, encrypted, in base64
static BLOB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9+/=]+$").unwrap());
pub const MAX_BLOB: usize = 8 * 1024 * 1024; // characters of base64
const MAX_SESSIONS: usize = 10; // per account, the oldest go first
const MAX_ACCOUNTS: usize = 500;
const FAILED_LOGINS: u32 = 10; // per name, every 15 minutes
const FAILED_RECOVERIES: u32 = 5; // wrong recovery codes per name, every hour
const REGISTRATIONS: u32 = 5; // per address, every hour
const MAX_FRIENDS: usize = 100;
const MAX_REQUESTS: usize = 50; // waiting for an answer, per account
const MAX_BADGES: usize = 2; // shown next to a name
const MAX_PROFILES: usize = 8; // game profiles of an account counted on the boards (profile.tokenHashes)
// the counted badges: id prefix, the account's count, its unit, the tiers, and the most a game may say
pub const COUNTED_BADGES: [(&str, &str, f64, &[f64], f64); 6] = [
    ("km", "distance", 1000.0, &[500.0, 1000.0, 2500.0, 5000.0, 10000.0, 40075.0], 1e10), // metres
    ("h", "driving", 3600.0, &[5.0, 10.0, 25.0, 50.0, 100.0, 250.0], 1e9),              // seconds
    ("kmh", "vmax", 10.0, &[574.8], 20000.0),                                            // tenths of km/h
    ("win", "raceWins", 1.0, &[1.0, 10.0, 25.0, 50.0, 100.0, 250.0], 1e6),
    ("cup", "tournamentWins", 1.0, &[1.0, 3.0, 5.0, 10.0, 25.0, 50.0], 1e6),
    ("map", "tracksDone", 1.0, &[10.0, 25.0, 50.0, 75.0, 95.0], 1e4),
];
// the stats a game sends with its presence, shown on the player's card, and the most each may say
const STATS: [(&str, f64); 23] = [
    ("tracks", 1e6), ("circuits", 1e6), ("custom", 1e6), ("official", 1e6), ("metres", 1e11), ("timedMetres", 1e11), ("seconds", 1e10),
    ("topKmh", 1e4), ("finishes", 1e8), ("races", 1e7), ("wins", 1e7), ("podiums", 1e7), ("places", 1e9), ("tournaments", 1e6),
    ("entered", 1e6), ("gps", 1e6), ("gpWins", 1e6), ("ends", 1e6), ("endWins", 1e6), ("tGps", 1e6), ("tGpWins", 1e6), ("tEnds", 1e6), ("tEndWins", 1e6),
];
const STATS_SAVE: f64 = 10.0 * 60.0 * 1000.0; // the counts alone: saved at most every 10 minutes
const ONLINE: f64 = 75.0 * 1000.0; // since the last presence: the game sends one every 30 s
const UNLOCKABLES: [&str; 2] = ["mp4_7a", "r26"];
// the circuits of the mod whose podium gives a P1, P2 or P3 badge: all but Montbéliard
const PODIUM_TRACKS: [&str; 7] = [
    "dd4d3636b347118d57dcb7ea309bb553c4c1e35bf6252d4d77ad705c2cb6fec2", // Killer Loop
    "f7c06cd5a3cd6133f682373295f63549f1192bf96431b9b75a8f952501c7ed2b", // Monaco GP
    "c096c62c6e0d265dd1cab23e73d67bfc21b27887429b4240ffccfbb2599aaa44", // Forest Speedway
    "4fde45a313188e998567244241cee164c7bd7b0f2fe130006c8d831eac9e4c18", // Strasbourg
    "88589f0152bf10a5822db52936fcf286c246c08828709a49f0061bf3e2fdb6df", // Goofy Coaster
    "4dc7f1c12726ce23fe8a4d1f6faa61424af357b6c2f06a5e883a3fa37333b892", // Dijon
    "09126ab4ef902c5c8d3d3449f5129129c6b51d8946f630f5f876407781f18a4b", // Spa-Francorchamps
];
// the frames a player can put around their car: the badges one of which it needs, or none for the colours
const FRAMES: [(&str, &[&str]); 12] = [
    ("red", &[]), ("white", &[]), ("orange", &[]), ("blue", &[]), ("green", &[]), ("purple", &[]), ("pink", &[]),
    ("bronze", &["p1", "p2", "p3"]), ("silver", &["p1", "p2"]), ("gold", &["p1"]), ("creator", &["creator"]), ("vip", &["vip"]),
];
// the rankings: the stats players are ranked on (avgSpeed is worked out)
const RANKING_SIZE: usize = 100;
const RANKING_EVERY: f64 = 30.0 * 1000.0;
const RANKING_MIN_SECONDS: f64 = 1800.0;
const RANKINGS: [&str; 18] = [
    "metres", "seconds", "avgSpeed", "topKmh", "finishes", "races", "wins", "podiums", "entered", "tournaments",
    "gps", "gpWins", "ends", "endWins", "tGps", "tGpWins", "tEnds", "tEndWins",
];

pub fn file_of(key: &str) -> String {
    format!("account-{}.json", &sha256(key)[..16])
}
// crypto.scrypt(auth, salt, 32): N = 16384, r = 8, p = 1, both strings taken as UTF-8
pub fn scrypt(auth: &str, salt: &str) -> String {
    let params = scrypt::Params::new(14, 8, 1, 32).unwrap();
    let mut out = [0u8; 32];
    scrypt::scrypt(auth.as_bytes(), salt.as_bytes(), &params, &mut out).unwrap();
    hex::encode(out)
}
pub fn random_hex(bytes: usize) -> String {
    use rand::RngCore;
    let mut b = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut b);
    hex::encode(b)
}
// crypto.timingSafeEqual of two hex strings; None when their lengths differ (the JS threw: 500)
pub fn same_hex(a: &str, b: &str) -> Option<bool> {
    let (a, b) = (hex_bytes(a), hex_bytes(b));
    if a.len() != b.len() {
        return None;
    }
    Some(a.iter().zip(&b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0)
}
// Buffer.from(text, 'hex'): stops at the first pair that is not hex
fn hex_bytes(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = vec![];
    for pair in b.as_chunks::<2>().0 {
        match (char::from(pair[0]).to_digit(16), char::from(pair[1]).to_digit(16)) {
            (Some(h), Some(l)) => out.push((h * 16 + l) as u8),
            _ => break,
        }
    }
    out
}

// counts events per key over a window of time
pub struct Limiter {
    max: u32,
    window: f64,
    hits: HashMap<String, (u32, f64)>,
}
impl Limiter {
    pub fn new(max: u32, window: f64) -> Limiter {
        Limiter { max, window, hits: HashMap::new() }
    }
    pub fn over(&self, key: &str, now: f64) -> bool {
        self.hits.get(key).is_some_and(|(c, start)| *c >= self.max && now - start < self.window)
    }
    pub fn hit(&mut self, key: &str, now: f64) {
        match self.hits.get_mut(key) {
            Some((c, start)) if now - *start < self.window => *c += 1,
            _ => {
                self.hits.insert(key.to_string(), (1, now));
            }
        }
    }
}

pub struct Presence {
    pub time: f64,
    pub state: String,
    pub room: Option<String>,
}

// what the accounts read from the other modules: the boards, and whether a room is still open
pub struct Ctx<'a> {
    pub records: &'a Records,
    pub room_open: &'a dyn Fn(&str) -> bool,
}

pub struct Session {
    pub key: String,
    pub hash: String,
}

pub type Res = (u16, Value);
fn err(status: u16, e: &str) -> Res {
    (status, json!({ "error": e }))
}

struct Ranked {
    key: String,
    value: f64,
    name: String,
    rank: usize,
}

pub struct Accounts {
    pub accounts: IndexMap<String, Value>, // key (lower-case name) -> the account
    by_session: HashMap<String, String>,   // sha256(session) -> key
    by_id: HashMap<i64, String>,           // public number -> key
    presence: HashMap<String, Presence>,   // not saved: who is playing now, in which room
    stats_saved: HashMap<String, f64>,
    rooms: HashMap<String, String>, // key -> invite code of the room the player hosts
    pub dirty: IndexSet<String>,
    pub ready: bool,
    pub timer: Timer,
    pub economy: Economy,
    pub failed_logins: Limiter,
    pub failed_recoveries: Limiter,
    pub registrations: Limiter,
    rankings: HashMap<String, (f64, Vec<Ranked>)>,
    pub file: PathBuf,
    pub gist_id: Option<String>,
    pub gist: bool,
}

fn id_of(a: &Value) -> f64 {
    js::f64_of(js::get(a, "id"))
}
fn id_key(x: f64) -> Option<i64> {
    js::is_safe_integer(x).then_some(x as i64)
}
fn ids(a: &Value, list: &str) -> Vec<Value> {
    js::get(a, list).and_then(Value::as_array).cloned().unwrap_or_default()
}
fn has_id(a: &Value, list: &str, id: f64) -> bool {
    js::includes(js::get(a, list), &js::num(id))
}
fn profile(a: &Value) -> Option<&Value> {
    js::present(js::get(a, "profile"))
}
fn pf<'a>(a: &'a Value, k: &str) -> Option<&'a Value> {
    profile(a).and_then(|p| js::get(p, k))
}
pub fn verified_of(id: f64) -> Value {
    if CONFIG.creator(id) { json!("creator") } else { Value::Null }
}
fn is_vip(a: &Value) -> bool {
    CONFIG.vip_ids.contains(&n(id_of(a))) || CONFIG.vip_names.contains(&key_of(&js::to_string(js::get(a, "name"))))
}
fn account_name(a: &Value) -> String {
    js::to_string(js::get(a, "name"))
}

// ICU's root order, roughly: punctuation, then digits, then letters without their accents or case; then the accents,
// then lower case before upper case (String.prototype.localeCompare)
pub fn locale_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    let primary = |s: &str| -> Vec<(u8, String)> {
        s.nfd()
            .filter(|c| !is_combining_mark(*c))
            .flat_map(char::to_lowercase)
            .map(|c| (if c.is_numeric() { 1 } else if c.is_alphabetic() { 2 } else { 0 }, c.to_string()))
            .collect()
    };
    let accents = |s: &str| s.nfd().flat_map(char::to_lowercase).collect::<String>();
    let case = |s: &str| s.nfd().map(|c| c.is_uppercase()).collect::<Vec<_>>();
    primary(a).cmp(&primary(b)).then_with(|| accents(a).cmp(&accents(b))).then_with(|| case(a).cmp(&case(b))).then_with(|| a.cmp(b))
}

impl Accounts {
    pub fn new(weekly: Arc<Weekly>, gist: bool) -> Accounts {
        Accounts::with_economy(Economy::load(weekly), gist)
    }
    pub fn with_economy(economy: Economy, gist: bool) -> Accounts {
        Accounts {
            accounts: IndexMap::new(),
            by_session: HashMap::new(),
            by_id: HashMap::new(),
            presence: HashMap::new(),
            stats_saved: HashMap::new(),
            rooms: HashMap::new(),
            dirty: IndexSet::new(),
            ready: false,
            timer: Timer::default(),
            economy,
            failed_logins: Limiter::new(FAILED_LOGINS, 15.0 * 60.0 * 1000.0),
            failed_recoveries: Limiter::new(FAILED_RECOVERIES, 60.0 * 60.0 * 1000.0),
            registrations: Limiter::new(REGISTRATIONS, 60.0 * 60.0 * 1000.0),
            rankings: HashMap::new(),
            file: store::state_file("ACCOUNTS_FILE", "accounts.json"),
            gist_id: std::env::var("ACCOUNTS_GIST_ID").ok().filter(|s| !s.is_empty()),
            gist,
        }
    }

    // ---------------------------------------------------------------- storage
    pub fn changed(&mut self, key: &str) {
        self.dirty.insert(key.to_string());
        self.timer.schedule();
    }
    // the save to write now (the JS saveNow), and the accounts it holds
    pub fn take_save(&mut self) -> Option<(Save, Vec<String>)> {
        self.timer.clear();
        let keys: Vec<String> = self.dirty.drain(..).collect();
        if self.gist {
            let id = self.gist_id.clone()?;
            // an account no longer there (REMOVED_ACCOUNTS): its file goes
            let files = keys.iter().map(|k| (file_of(k), self.accounts.get(k).map(js::stringify))).collect();
            Some((Save::Gist { id, files }, keys))
        } else {
            let all = Value::Array(self.accounts.values().cloned().collect());
            Some((Save::File { path: self.file.clone(), content: js::stringify(&all) }, keys))
        }
    }
    pub fn save_failed(&mut self, keys: Vec<String>) {
        self.dirty.extend(keys);
        if !self.dirty.is_empty() {
            self.timer.schedule();
        }
    }

    fn add(&mut self, account: Value) {
        let key = key_of(&account_name(&account));
        for s in ids(&account, "sessions") {
            self.by_session.insert(js::to_string(Some(&s)), key.clone());
        }
        if let Some(id) = js::present(js::get(&account, "id"))
            && let Some(i) = id_key(js::f64_of(Some(id))) {
                self.by_id.insert(i, key.clone());
            }
        self.accounts.insert(key, account);
    }
    // the next free number, skipping those kept for other names
    fn new_id(&self, key: &str) -> f64 {
        if let Some(id) = CONFIG.reserved.get(key)
            && !id_key(*id).is_some_and(|i| self.by_id.contains_key(&i)) {
                return *id;
            }
        let reserved: HashSet<u64> = CONFIG.reserved.values().map(|x| n(*x)).collect();
        let mut id = 1i64;
        while self.by_id.contains_key(&id) || reserved.contains(&n(id as f64)) {
            id += 1;
        }
        id as f64
    }

    // the accounts read (JSON values, in order), then brought up to date as the JS server did as it started
    pub fn loaded(&mut self, list: Vec<Value>) {
        for a in list {
            self.add(a);
        }
        self.upgrade();
        println!("accounts: {}", self.accounts.len());
        self.ready = true;
    }

    fn upgrade(&mut self) {
        // accounts made before the numbers: numbered in the order they were made
        let mut old: Vec<(String, String)> = self
            .accounts
            .iter()
            .filter(|(_, a)| js::present(js::get(a, "id")).is_none())
            .map(|(k, a)| {
                let c = js::get(a, "created");
                (k.clone(), js::to_string(if js::truthy(c) { c } else { js::get(a, "updated") }))
            })
            .collect();
        old.sort_by(|x, y| locale_cmp(&x.1, &y.1));
        for (key, _) in old {
            let id = self.new_id(&key);
            let a = js::obj(self.accounts.get_mut(&key).unwrap());
            a.insert("id".into(), js::num(id));
            let updated = a.get("updated").cloned().unwrap_or(Value::Null);
            js::nullish_assign(a, "created", || updated);
            if let Some(i) = id_key(id) {
                self.by_id.insert(i, key.clone());
            }
            self.changed(&key);
        }
        for a in self.accounts.values_mut() {
            let a = js::obj(a);
            js::nullish_assign(a, "friends", || json!([]));
            js::nullish_assign(a, "requests", || json!([]));
            js::nullish_assign(a, "profile", || Value::Null);
        }
        // accounts removed (REMOVED_ACCOUNTS): first, so that their number is free for a reserved one
        for key in CONFIG.removed.iter() {
            let Some(a) = self.accounts.shift_remove(key) else { continue };
            let id = id_of(&a);
            if let Some(i) = id_key(id)
                && self.by_id.get(&i) == Some(key) {
                    self.by_id.remove(&i);
                }
            for s in ids(&a, "sessions") {
                self.by_session.remove(&js::to_string(Some(&s)));
            }
            self.changed(key); // the save deletes its file
            let others: Vec<String> = self.accounts.keys().cloned().collect();
            for other in others {
                let b = self.accounts.get_mut(&other).unwrap();
                if !has_id(b, "friends", id) && !has_id(b, "requests", id) {
                    continue;
                }
                for list in ["friends", "requests"] {
                    js::arr(js::obj(b), list).retain(|x| !js::strict_eq(x, &js::num(id)));
                }
                self.changed(&other);
            }
            println!("accounts: {} #{} removed", account_name(&a), js::fmt_number(id));
        }
        // accounts renamed (RENAMED_ACCOUNTS): under their new name, keeping the one their keys come from
        for (from, to) in CONFIG.renamed.iter() {
            let key = key_of(to);
            if !self.accounts.contains_key(from) || !NAME.is_match(to) || self.accounts.contains_key(&key) {
                continue;
            }
            let mut a = self.accounts.shift_remove(from).unwrap();
            let old = account_name(&a);
            let m = js::obj(&mut a);
            js::nullish_assign(m, "keyName", || json!(old));
            m.insert("name".into(), json!(to));
            let id = id_of(&a);
            if let Some(i) = id_key(id)
                && self.by_id.get(&i) == Some(from) {
                    self.by_id.insert(i, key.clone());
                }
            for h in ids(&a, "sessions") {
                self.by_session.insert(js::to_string(Some(&h)), key.clone());
            }
            self.accounts.insert(key.clone(), a);
            self.changed(from); // the save deletes its old file
            self.changed(&key);
            println!("accounts: {old} #{} renamed {to}", js::fmt_number(id));
        }
        // reserved numbers changed since the accounts were made: they move, and every list that holds the old one
        for (key, id) in CONFIG.reserved.iter() {
            let Some(a) = self.accounts.get_mut(key) else { continue };
            let old = id_of(a);
            if old == *id || id_key(*id).is_some_and(|i| self.by_id.contains_key(&i)) {
                continue;
            }
            if let Some(i) = id_key(old) {
                self.by_id.remove(&i);
            }
            if let Some(i) = id_key(*id) {
                self.by_id.insert(i, key.clone());
            }
            js::obj(a).insert("id".into(), js::num(*id));
            let name = account_name(a);
            self.changed(key);
            let others: Vec<String> = self.accounts.keys().cloned().collect();
            for other in others {
                let b = self.accounts.get_mut(&other).unwrap();
                if !has_id(b, "friends", old) && !has_id(b, "requests", old) {
                    continue;
                }
                for list in ["friends", "requests"] {
                    for x in js::arr(js::obj(b), list).iter_mut() {
                        if js::strict_eq(x, &js::num(old)) {
                            *x = js::num(*id);
                        }
                    }
                }
                self.changed(&other);
            }
            println!("accounts: {name} renumbered #{} -> #{}", js::fmt_number(old), js::fmt_number(*id));
        }
        // the VIPs named: who they are, or that nobody logs in with that name
        for name in CONFIG.vip_names.iter() {
            match self.accounts.get(name) {
                Some(a) => println!("accounts: VIP {name} is {} #{}", account_name(a), js::to_string(js::get(a, "id"))),
                None => println!("accounts: VIP {name}: no account logs in with that name"),
            }
        }
    }

    // ---------------------------------------------------------------- sessions
    pub fn new_session(&mut self, key: &str) -> String {
        let session = random_hex(32);
        let hash = sha256(&session);
        let a = js::obj(self.accounts.get_mut(key).unwrap());
        let sessions = js::arr(a, "sessions");
        sessions.push(json!(hash));
        while sessions.len() > MAX_SESSIONS {
            let gone = sessions.remove(0);
            self.by_session.remove(&js::to_string(Some(&gone)));
        }
        self.by_session.insert(hash, key.to_string());
        self.changed(key);
        session
    }
    // "Authorization: Bearer <session>"
    pub fn session_of(&self, authorization: Option<&str>) -> Option<Session> {
        let token = authorization?.strip_prefix("Bearer ")?;
        if !hex64(token) {
            return None;
        }
        let hash = sha256(token);
        let key = self.by_session.get(&hash)?;
        Some(Session { key: key.clone(), hash })
    }
    // the account a name logs into: its own, or the one it was renamed (RENAMED_ACCOUNTS)
    pub fn key_for(&self, name: &str) -> String {
        let key = key_of(name);
        if self.accounts.contains_key(&key) {
            return key;
        }
        match CONFIG.renamed.get(&key) {
            Some(to) => key_of(to),
            None => key,
        }
    }
    pub fn removed_or_renamed(key: &str) -> bool {
        CONFIG.removed.contains(key) || CONFIG.renamed.contains_key(key)
    }
    pub fn len(&self) -> usize {
        self.accounts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
    }
    pub fn full(&self) -> bool {
        self.accounts.len() >= MAX_ACCOUNTS
    }
    pub fn has(&self, key: &str) -> bool {
        self.accounts.contains_key(key)
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.accounts.get(key)
    }

    // a new account, its scrypt hash worked out
    pub fn create(&mut self, name: &str, key: &str, salt: String, hash: String, now: f64) -> Res {
        let at = js::iso(now);
        let id = self.new_id(key);
        let account = json!({
            "name": name, "id": js::num(id), "salt": salt, "hash": hash, "sessions": [], "version": 0, "blob": null,
            "created": at, "updated": at, "friends": [], "requests": [], "profile": null,
        });
        self.accounts.insert(key.to_string(), account);
        if let Some(i) = id_key(id) {
            self.by_id.insert(i, key.to_string());
        }
        println!("accounts: new account {name} #{}", js::fmt_number(id));
        let session = self.new_session(key);
        (200, json!({ "name": name, "id": js::num(id), "verified": verified_of(id), "session": session, "version": 0 }))
    }

    pub fn logged_in(&mut self, key: &str) -> Res {
        let session = self.new_session(key);
        let a = &self.accounts[key];
        let name = js::get(a, "name").cloned();
        let key_name = js::present(js::get(a, "keyName")).cloned().or_else(|| name.clone());
        let out = Obj::new()
            .opt("name", name)
            .opt("keyName", key_name)
            .opt("id", js::get(a, "id").cloned())
            .set("verified", verified_of(id_of(a)))
            .set("session", session)
            .opt("version", js::get(a, "version").cloned())
            .opt("blob", js::get(a, "blob").cloned())
            .set("wrap", js::present(js::get(a, "wrap")).cloned().unwrap_or(Value::Null))
            .set("recovery", js::present(js::get(a, "recovery")).is_some())
            .done();
        (200, out)
    }

    // the name an account's keys are derived from (unknown names: themselves)
    pub fn key_name(&self, body: &Value) -> Res {
        let name = js::trim(&js::string_or_empty(js::get(body, "name"))).to_string();
        if !NAME.is_match(&name) {
            return err(400, "bad request");
        }
        let kn = self.accounts.get(&self.key_for(&name)).and_then(|a| js::present(js::get(a, "keyName")).cloned());
        (200, json!({ "keyName": kn.unwrap_or(json!(name)) }))
    }

    // a new password (or one reset): its hash, and the key of the save wrapped with it
    pub fn set_password(&mut self, key: &str, salt: String, hash: String, wrap: &str) {
        let a = js::obj(self.accounts.get_mut(key).unwrap());
        a.insert("salt".into(), json!(salt));
        a.insert("hash".into(), json!(hash));
        a.insert("wrap".into(), json!(wrap));
    }
    pub fn set_recovery(&mut self, key: &str, salt: String, hash: String, wrap: &str, now: f64) -> Res {
        let a = js::obj(self.accounts.get_mut(key).unwrap());
        a.insert("recovery".into(), json!({ "salt": salt, "hash": hash, "wrap": wrap, "made": js::iso(now) }));
        self.changed(key);
        (200, json!({}))
    }
    // after a reset: whoever had the old password is logged out
    pub fn log_everyone_out(&mut self, key: &str) {
        let a = js::obj(self.accounts.get_mut(key).unwrap());
        for h in a.insert("sessions".into(), json!([])).and_then(|s| s.as_array().cloned()).unwrap_or_default() {
            self.by_session.remove(&js::to_string(Some(&h)));
        }
        self.presence.remove(key);
        self.changed(key);
    }

    pub fn get_save(&self, s: &Session, have: Option<&str>) -> Res {
        let a = &self.accounts[&s.key];
        let version = js::get(a, "version").cloned();
        let same = have.is_some_and(|h| js::to_string(version.as_ref()) == h);
        let out = Obj::new().opt("version", version);
        (200, if same { out.done() } else { out.opt("blob", js::get(a, "blob").cloned()).done() })
    }

    pub fn put_save(&mut self, s: &Session, body: &Value, now: f64) -> Res {
        let blob = js::get(body, "blob").and_then(Value::as_str);
        if !blob.is_some_and(|b| !b.is_empty() && b.len() <= MAX_BLOB && BLOB.is_match(b)) {
            return err(400, "bad save");
        }
        let a = self.accounts.get_mut(&s.key).unwrap();
        let version = js::get(a, "version").cloned().unwrap_or(Value::Null);
        if !js::get(body, "version").is_some_and(|v| v.is_number() && js::strict_eq(v, &version)) {
            let out = Obj::new().opt("version", js::get(a, "version").cloned()).opt("blob", js::get(a, "blob").cloned()).done();
            return (409, out);
        }
        let next = js::num(js::to_number(Some(&version)) + 1.0);
        let m = js::obj(a);
        m.insert("version".into(), next.clone());
        m.insert("blob".into(), json!(blob.unwrap()));
        m.insert("updated".into(), json!(js::iso(now)));
        self.changed(&s.key);
        (200, json!({ "version": next }))
    }

    pub fn logout(&mut self, s: &Session) -> Res {
        let a = js::obj(self.accounts.get_mut(&s.key).unwrap());
        js::arr(a, "sessions").retain(|h| h.as_str() != Some(s.hash.as_str()));
        self.by_session.remove(&s.hash);
        self.presence.remove(&s.key);
        self.changed(&s.key);
        (200, json!({}))
    }

    // ---------------------------------------------------------------- what others see
    // the account's game profiles on the boards: the one played and the others of its save
    fn hashes_of(a: &Value) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        let first = pf(a, "tokenHash").cloned();
        let rest = pf(a, "tokenHashes").and_then(Value::as_array).cloned().unwrap_or_default();
        for h in first.into_iter().chain(rest) {
            if js::truthy(Some(&h)) {
                let h = js::to_string(Some(&h));
                if !out.contains(&h) {
                    out.push(h);
                }
            }
        }
        out
    }
    // their podiums together: the best place on each circuit
    fn podium_of_account(a: &Value, ctx: &Ctx) -> Vec<(String, usize)> {
        let mut best: IndexMap<String, usize> = IndexMap::new();
        for h in Self::hashes_of(a) {
            for (t, p) in ctx.records.podium_of(&h) {
                if !best.get(&t).is_some_and(|b| *b <= p) {
                    best.insert(t, p);
                }
            }
        }
        let mut out: Vec<(String, usize)> = best.into_iter().collect();
        out.sort_by_key(|(_, p)| *p);
        out
    }
    fn best_place_of_account(a: &Value, ctx: &Ctx) -> Value {
        let preferred = pf(a, "bestTrack").and_then(Value::as_str);
        let mut best: Option<(usize, String)> = None;
        for h in Self::hashes_of(a) {
            if let Some((p, t)) = ctx.records.best_of(&h, preferred)
                && best.as_ref().is_none_or(|(bp, _)| p < *bp || (p == *bp && Some(t.as_str()) == preferred)) {
                    best = Some((p, t));
                }
        }
        best.map_or(Value::Null, |(p, t)| json!({ "position": p, "trackId": t }))
    }
    // the badges a player owns now: the statuses, the counted badges, and the podiums of PODIUM_TRACKS
    fn badges_of(a: &Value, ctx: &Ctx) -> Vec<String> {
        let mut out = vec![];
        if CONFIG.creator(id_of(a)) {
            out.push("creator".to_string());
        }
        if is_vip(a) {
            out.push("vip".to_string());
        }
        for (kind, count, unit, tiers, _) in COUNTED_BADGES {
            let have = js::num_or_zero(js::get(a, count));
            out.extend(tiers.iter().filter(|t| have >= *t * unit).map(|t| format!("{kind}:{}", js::fmt_number(*t))));
        }
        for (t, p) in Self::podium_of_account(a, ctx) {
            if PODIUM_TRACKS.contains(&t.as_str()) {
                out.push(format!("p{p}:{t}"));
            }
        }
        out
    }
    // the frame picked, if the badges or places it needs are still owned
    fn frame_of(a: &Value, ctx: &Ctx) -> Value {
        let frame = pf(a, "frame");
        let Some((_, needs)) = frame.and_then(|f| FRAMES.iter().find(|(k, _)| js::to_string(Some(f)) == *k && !f.is_null())) else {
            return Value::Null;
        };
        if needs.is_empty() {
            return frame.cloned().unwrap();
        }
        let mut owned = Self::badges_of(a, ctx);
        owned.extend(Self::podium_of_account(a, ctx).into_iter().map(|(_, p)| format!("p{p}")));
        if owned.iter().any(|b| needs.contains(&b.split(':').next().unwrap_or(""))) { frame.cloned().unwrap() } else { Value::Null }
    }
    // the unlockable items a player owns
    fn unlocks_of(a: &Value) -> Vec<String> {
        UNLOCKABLES
            .iter()
            .filter(|item| CONFIG.unlocks.get(**item).is_some_and(|s| s.contains(&n(id_of(a)))) || js::includes(js::get(a, "unlocks"), &json!(item)))
            .map(|s| s.to_string())
            .collect()
    }
    // the tiers of the counted badges owned: each pays once (economy.rs)
    fn counted_tiers(a: &Value) -> Vec<(String, usize)> {
        let mut out = vec![];
        for (kind, count, unit, tiers, _) in COUNTED_BADGES {
            let have = js::num_or_zero(js::get(a, count));
            for (i, t) in tiers.iter().enumerate() {
                if have >= t * unit {
                    out.push((format!("{kind}:{}", js::fmt_number(*t)), i));
                }
            }
        }
        out
    }
    fn is_online(&self, key: &str, now: f64) -> bool {
        now - self.presence.get(key).map_or(0.0, |p| p.time) < ONLINE
    }
    // the room a player is in: the one they host, or the one they said they joined if it is still open
    fn room_of(&self, key: &str, ctx: &Ctx) -> Option<String> {
        if let Some(code) = self.rooms.get(key) {
            return Some(code.clone());
        }
        let room = self.presence.get(key).and_then(|p| p.room.clone())?;
        (ctx.room_open)(&room).then_some(room)
    }
    // what a player shows to others; the room's code only to friends
    fn view(&self, key: &str, friend: bool, ctx: &Ctx, now: f64) -> Value {
        let a = &self.accounts[key];
        let online = self.is_online(key, now);
        let room = if online { self.room_of(key, ctx) } else { None };
        let owned = Self::badges_of(a, ctx);
        let badges: Vec<Value> = pf(a, "badges").and_then(Value::as_array).into_iter().flatten().filter(|b| b.as_str().is_some_and(|b| owned.iter().any(|o| o == b))).cloned().collect();
        let nick = pf(a, "nickname");
        let nickname = match CONFIG.nickname(id_of(a)) {
            Some(n) => json!(n),
            None if js::truthy(nick) => nick.cloned().unwrap(),
            None => js::get(a, "name").cloned().unwrap_or(Value::Null),
        };
        let or_null = |k: &str| pf(a, k).filter(|v| js::truthy(Some(v))).cloned().unwrap_or(Value::Null);
        let state = if !online {
            json!("offline")
        } else if self.rooms.contains_key(key) {
            json!("hosting")
        } else if room.is_some() {
            json!("room")
        } else {
            json!(self.presence[key].state)
        };
        Obj::new()
            .opt("id", js::get(a, "id").cloned())
            .opt("name", js::get(a, "name").cloned())
            .set("verified", verified_of(id_of(a)))
            .set("vip", is_vip(a))
            .set("badges", badges)
            .set("frame", Self::frame_of(a, ctx))
            .set("nickname", nickname)
            .set("countryCode", or_null("countryCode"))
            .set("carStyle", or_null("carStyle"))
            .set("online", online)
            .set("state", state)
            .set("lastSeen", self.presence.get(key).map_or(Value::Null, |p| js::num(p.time)))
            .opt("room", room.filter(|_| friend).map(Value::String))
            .done()
    }
    fn keys_of(&self, list: &[Value]) -> Vec<String> {
        list.iter().filter_map(|id| id.as_f64().and_then(id_key).and_then(|i| self.by_id.get(&i)).cloned()).collect()
    }
    fn key_of_hash(&self, hash: &str) -> Option<String> {
        if !hex64(hash) {
            return None;
        }
        self.accounts.iter().find(|(_, a)| Self::hashes_of(a).iter().any(|h| h == hash)).map(|(k, _)| k.clone())
    }

    // ---------------------------------------------------------------- creators
    // a creator gives an item to a player, or takes it back (those of UNLOCKS stay)
    pub fn give_unlock(&mut self, s: &Session, body: &Value, now: f64) -> Res {
        let me = id_of(&self.accounts[&s.key]);
        if !CONFIG.creator(me) {
            return err(403, "creators only");
        }
        let key = id_key(js::to_number(js::get(body, "id"))).and_then(|i| self.by_id.get(&i)).cloned();
        let item = js::string_or_empty(js::get(body, "item"));
        let Some(key) = key else { return err(404, "no such player") };
        let give = js::get(body, "give") != Some(&Value::Bool(false));
        let (verb, to) = if give { ("gave", "to") } else { ("took", "from") };
        if self.economy.is_item(&item) {
            // an item of the garage that is not an icon (2.27, 'pattern:34'): kept with the coins
            let a = self.accounts.get_mut(&key).unwrap();
            self.economy.give(a, &item, give, now);
            let id = js::get(a, "id").cloned();
            println!("accounts: #{} {verb} {item} {to} #{}", js::fmt_number(me), js::to_string(id.as_ref()));
            let inv = js::get(&self.economy.state(a, now), "inv").cloned();
            let out = Obj::new().opt("id", id).set("unlocks", Self::unlocks_of(a)).opt("inv", inv).done();
            self.changed(&key);
            return (200, out);
        }
        if !UNLOCKABLES.contains(&item.as_str()) {
            return err(400, "no such item");
        }
        let a = js::obj(self.accounts.get_mut(&key).unwrap());
        let mut had: Vec<Value> = a.get("unlocks").and_then(Value::as_array).cloned().unwrap_or_default();
        if give {
            had.push(json!(item));
            let mut seen = HashSet::new();
            had.retain(|x| seen.insert(js::stringify(x)));
        } else {
            had.retain(|x| x.as_str() != Some(item.as_str()));
        }
        if had.is_empty() {
            a.shift_remove("unlocks");
        } else {
            a.insert("unlocks".into(), Value::Array(had));
        }
        let a = &self.accounts[&key];
        println!("accounts: #{} {verb} {item} {to} #{}", js::fmt_number(me), js::to_string(js::get(a, "id")));
        let out = Obj::new().opt("id", js::get(a, "id").cloned()).set("unlocks", Self::unlocks_of(a)).done();
        self.changed(&key);
        (200, out)
    }
    // a creator gives coins to a player (or takes some back: coins < 0), for an event's prizes
    pub fn give_coins(&mut self, s: &Session, body: &Value, now: f64) -> Res {
        let me = id_of(&self.accounts[&s.key]);
        if !CONFIG.creator(me) {
            return err(403, "creators only");
        }
        let key = id_key(js::to_number(js::get(body, "id"))).and_then(|i| self.by_id.get(&i)).cloned();
        let coins = js::to_number(js::get(body, "coins")).trunc();
        let Some(key) = key else { return err(404, "no such player") };
        if !js::is_safe_integer(coins) || coins == 0.0 || coins.abs() > 1e6 {
            return err(400, "bad amount");
        }
        let a = self.accounts.get_mut(&key).unwrap();
        self.economy.gift(a, coins, now);
        let id = js::get(a, "id").cloned();
        let (verb, to) = if coins > 0.0 { ("gave", "to") } else { ("took", "from") };
        println!("accounts: #{} {verb} {} GC {to} #{}", js::fmt_number(me), js::fmt_number(coins.abs()), js::to_string(id.as_ref()));
        let balance = js::get(&self.economy.state(a, now), "coins").cloned();
        self.changed(&key);
        (200, Obj::new().opt("id", id).opt("coins", balance).done())
    }

    // ---------------------------------------------------------------- the other modules
    // a new personal best on a circuit of the mod (records), by the token hash of a game profile (the JS server
    // never handed the track on: the news of it has no trackId)
    pub fn record_set(&mut self, user: &str, now: f64) {
        if !self.ready {
            return;
        }
        if let Some(key) = self.key_of_hash(user)
            && self.economy.record(self.accounts.get_mut(&key).unwrap(), None, now) {
                self.changed(&key);
            }
    }
    // a special tournament ended: its players paid, best first; false while the accounts are not loaded
    pub fn tournament_ended(&mut self, x: &Value, now: f64) -> bool {
        if !self.ready {
            return false;
        }
        let mut seen: Vec<String> = vec![];
        let entries = js::get(x, "entries").and_then(Value::as_array).cloned().unwrap_or_default();
        let track = js::get(x, "trackName").cloned().unwrap_or(Value::Null);
        for (i, e) in entries.iter().enumerate() {
            let Some(key) = self.key_of_hash(&js::to_string(js::get(e, "userId"))).filter(|k| !seen.contains(k)) else { continue };
            seen.push(key.clone());
            self.economy.tournament(self.accounts.get_mut(&key).unwrap(), i, &track, now);
        }
        for k in &seen {
            self.changed(k);
        }
        println!("economy: tournament #{} ({}) paid to {} account(s)", js::to_string(js::get(x, "id")), js::to_string(js::get(x, "trackName")), seen.len());
        true
    }
    // the account number of a session when it is a creator's, else None
    pub fn creator_of(&self, session: Option<&str>) -> Option<f64> {
        let key = session.filter(|s| hex64(s)).and_then(|s| self.by_session.get(&sha256(s)))?;
        let id = id_of(self.accounts.get(key)?);
        CONFIG.creator(id).then_some(id)
    }
    // the multiplayer server tells whose room a code is: the session handed by the game hosting it
    pub fn host_room(&mut self, session: Option<&str>, code: &str) -> Option<String> {
        let key = session.filter(|s| hex64(s)).and_then(|s| self.by_session.get(&sha256(s))).cloned()?;
        self.rooms.insert(key.clone(), code.to_string());
        Some(key)
    }
    // the room closed
    pub fn unlist_room(&mut self, key: &str, code: &str) {
        if self.rooms.get(key).is_some_and(|c| c == code) {
            self.rooms.remove(key);
        }
    }

    // ---------------------------------------------------------------- presence
    pub fn update_presence(&mut self, s: &Session, body: &Value, ctx: &Ctx, now: f64) -> Res {
        let key = s.key.clone();
        let state = if js::get(body, "state").and_then(Value::as_str) == Some("playing") { "playing" } else { "menu" };
        let room = js::get(body, "room").and_then(Value::as_str).and_then(|r| {
            let code: String = r.to_uppercase().chars().filter(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).collect();
            let code = js::slice(&code, 12);
            (!code.is_empty()).then_some(code)
        });
        self.presence.insert(key.clone(), Presence { time: now, state: state.into(), room });
        let p = js::get(body, "profile").filter(|p| p.is_object() || p.is_array()).cloned();
        if let Some(p) = p {
            let id = id_of(&self.accounts[&key]);
            let pg = |k: &str| js::get(&p, k);
            let stats = pg("stats").filter(|x| x.is_object() || x.is_array());
            let count = |v: Option<&Value>, max: f64| js::safe_int_value(v).filter(|x| *x >= 0.0 && *x < max).map_or(Value::Null, js::num);
            let test = |v: Option<&Value>, f: fn(&str) -> bool| f(&js::string_or_empty(v));
            let nick = js::slice(js::trim(&js::string_or_empty(pg("nickname"))), 32);
            let mut hashes: Vec<Value> = vec![];
            for h in pg("tokenHashes").and_then(Value::as_array).into_iter().flatten() {
                if test(Some(h), hex64) && !hashes.iter().any(|x| js::stringify(x) == js::stringify(h)) {
                    hashes.push(h.clone());
                }
            }
            hashes.truncate(MAX_PROFILES);
            let mut badges: Vec<Value> = vec![];
            for b in pg("badges").and_then(Value::as_array).into_iter().flatten() {
                if b.as_str().is_some_and(|s| js::len(s) <= 80) && !badges.contains(b) {
                    badges.push(b.clone());
                }
            }
            badges.truncate(MAX_BADGES);
            let frame_ok = pg("frame").is_some_and(|f| {
                let k = js::to_string(Some(f));
                FRAMES.iter().any(|(name, _)| *name == k)
            });
            let stats_out: Map<String, Value> = STATS.iter().map(|(k, max)| (k.to_string(), count(stats.and_then(|s| js::get(s, k)), *max))).collect();
            let profile = json!({
                "nickname": match CONFIG.nickname(id) { Some(n) => json!(n), None if !nick.is_empty() => json!(nick), None => Value::Null },
                "countryCode": if test(pg("countryCode"), crate::records::country) { pg("countryCode").cloned().unwrap() } else { Value::Null },
                "carStyle": pg("carStyle").and_then(Value::as_str).filter(|c| js::len(c) <= 200).map_or(Value::Null, |c| json!(c)),
                "tokenHash": if test(pg("tokenHash"), hex64) { pg("tokenHash").cloned().unwrap() } else { Value::Null },
                "tokenHashes": hashes,
                "badges": badges,
                "bestTrack": if test(pg("bestTrack"), hex64) { pg("bestTrack").cloned().unwrap() } else { Value::Null },
                "frame": if frame_ok { pg("frame").cloned().unwrap() } else { Value::Null },
                "stats": stats_out,
            });
            let before = js::get(&self.accounts[&key], "profile").cloned().unwrap_or(Value::Null);
            if js::stringify(&profile) != js::stringify(&before) {
                let rest = |p: &Value| {
                    let mut p = p.clone();
                    if let Value::Object(m) = &mut p {
                        m.insert("stats".into(), Value::Null);
                    }
                    js::stringify(&p)
                };
                let more = before.is_null() || rest(&profile) != rest(&before);
                js::obj(self.accounts.get_mut(&key).unwrap()).insert("profile".into(), profile);
                if more || now - self.stats_saved.get(&key).copied().unwrap_or(0.0) > STATS_SAVE {
                    self.stats_saved.insert(key.clone(), now);
                    self.changed(&key);
                }
            }
            // the counted badges: the most the game gave, kept
            for (_, count, _, _, max) in COUNTED_BADGES {
                let v = js::to_number(pg(count));
                let a = js::obj(self.accounts.get_mut(&key).unwrap());
                if v.is_finite() && v > js::num_or_zero(a.get(count)) && v < max {
                    a.insert(count.into(), js::num(v.floor()));
                    self.changed(&key);
                }
            }
        }
        // the coins (2.27): the day's first visit, the badges' tiers; then the balance and the gains to announce
        let tiers = Self::counted_tiers(&self.accounts[&key]);
        let a = self.accounts.get_mut(&key).unwrap();
        let login = self.economy.login(a, now);
        let paid = self.economy.badges(a, &tiers, now);
        let news = self.economy.news(a, now);
        if login | paid || !news.is_empty() {
            self.changed(&key);
        }
        let a = self.accounts.get_mut(&key).unwrap();
        let eco = self.economy.state(a, now);
        let a = &self.accounts[&key];
        let id = id_of(a);
        let mut places: Vec<String> = vec![];
        for (_, p) in Self::podium_of_account(a, ctx) {
            let x = format!("p{p}");
            if !places.contains(&x) {
                places.push(x);
            }
        }
        let online = self.keys_of(&ids(a, "friends")).iter().filter(|k| self.is_online(k, now)).count();
        let out = Obj::new()
            .opt("id", js::get(a, "id").cloned())
            .opt("name", js::get(a, "name").cloned())
            .opt("keyName", js::present(js::get(a, "keyName")).or(js::get(a, "name")).cloned())
            .set("verified", verified_of(id))
            .set("badges", Self::badges_of(a, ctx))
            .set("unlocks", Self::unlocks_of(a))
            .set("eco", eco)
            .set("news", news)
            .set("requests", ids(a, "requests").len())
            .set("online", online)
            .set("recovery", js::present(js::get(a, "recovery")).is_some())
            .set("places", places)
            .opt("nickname", CONFIG.nickname(id).map(|n| json!(n)))
            .done();
        (200, out)
    }

    // ---------------------------------------------------------------- friends
    pub fn get_friends(&self, s: &Session, ctx: &Ctx, now: f64) -> Res {
        let a = &self.accounts[&s.key];
        let id = id_of(a);
        let sent: Vec<Value> = self.accounts.iter().filter(|(_, b)| has_id(b, "requests", id)).map(|(k, _)| self.view(k, false, ctx, now)).collect();
        let friends: Vec<Value> = self.keys_of(&ids(a, "friends")).iter().map(|k| self.view(k, true, ctx, now)).collect();
        let requests: Vec<Value> = self.keys_of(&ids(a, "requests")).iter().map(|k| self.view(k, false, ctx, now)).collect();
        (200, json!({ "me": self.view(&s.key, true, ctx, now), "friends": friends, "requests": requests, "sent": sent }))
    }

    pub fn friend_action(&mut self, s: &Session, body: &Value) -> Res {
        let raw = match js::get(body, "id") {
            None | Some(Value::Null) => String::new(),
            v => js::to_string(v),
        };
        let id = js::str_to_number(raw.strip_prefix('#').unwrap_or(&raw));
        let other_key = id_key(id).and_then(|i| self.by_id.get(&i)).cloned();
        let Some(other_key) = other_key.filter(|_| js::is_safe_integer(id)) else { return err(404, "no such player") };
        let me_key = s.key.clone();
        let me_id = id_of(&self.accounts[&me_key]);
        let unlink = |acc: &mut IndexMap<String, Value>, key: &str, list: &str, x: f64| {
            js::arr(js::obj(acc.get_mut(key).unwrap()), list).retain(|y| !js::strict_eq(y, &js::num(x)));
        };
        let action = js::get(body, "action").and_then(Value::as_str).unwrap_or("");
        match action {
            "add" | "accept" => {
                if id == me_id {
                    return err(400, "that is you");
                }
                let me = &self.accounts[&me_key];
                if has_id(me, "friends", id) {
                    return (200, json!({}));
                }
                if has_id(me, "requests", id) {
                    // they asked first: friends
                    let other = &self.accounts[&other_key];
                    if ids(me, "friends").len() >= MAX_FRIENDS || ids(other, "friends").len() >= MAX_FRIENDS {
                        return err(507, "too many friends");
                    }
                    unlink(&mut self.accounts, &me_key, "requests", id);
                    unlink(&mut self.accounts, &other_key, "requests", me_id);
                    js::arr(js::obj(self.accounts.get_mut(&me_key).unwrap()), "friends").push(js::num(id));
                    js::arr(js::obj(self.accounts.get_mut(&other_key).unwrap()), "friends").push(js::num(me_id));
                    self.changed(&me_key);
                    self.changed(&other_key);
                    return (200, json!({ "friends": true }));
                }
                if action == "accept" {
                    return err(404, "no such request");
                }
                let other = &self.accounts[&other_key];
                if !has_id(other, "requests", me_id) {
                    if ids(other, "requests").len() >= MAX_REQUESTS {
                        return err(507, "too many requests");
                    }
                    js::arr(js::obj(self.accounts.get_mut(&other_key).unwrap()), "requests").push(js::num(me_id));
                    self.changed(&other_key);
                }
                return (200, json!({ "sent": true }));
            }
            "decline" => unlink(&mut self.accounts, &me_key, "requests", id),
            "cancel" => {
                unlink(&mut self.accounts, &other_key, "requests", me_id);
                self.changed(&other_key);
            }
            "remove" => {
                unlink(&mut self.accounts, &me_key, "friends", id);
                unlink(&mut self.accounts, &other_key, "friends", me_id);
                self.changed(&other_key);
            }
            _ => return err(400, "bad action"),
        }
        self.changed(&me_key);
        (200, json!({}))
    }

    // a player's public card: by number, by name, or by the token hash of one of its game profiles
    pub fn get_player(&self, q: &crate::http::Form, session: Option<&Session>, ctx: &Ctx, now: f64) -> Res {
        let key = if q.has("id") {
            let raw = q.get("id").unwrap_or("");
            id_key(js::str_to_number(raw.strip_prefix('#').unwrap_or(raw))).and_then(|i| self.by_id.get(&i)).cloned()
        } else if q.has("hash") {
            self.key_of_hash(q.get("hash").unwrap_or(""))
        } else {
            Some(key_of(js::trim(q.get("name").unwrap_or(""))))
        };
        let Some(key) = key.filter(|k| self.accounts.contains_key(k)) else { return err(404, "no such player") };
        let a = &self.accounts[&key];
        let id = id_of(a);
        let friend = session.is_some_and(|s| has_id(&self.accounts[&s.key], "friends", id));
        let mut out = Obj(match self.view(&key, friend, ctx, now) {
            Value::Object(m) => m,
            _ => Map::new(),
        });
        let stats = pf(a, "stats").filter(|v| js::truthy(Some(v))).cloned().unwrap_or(Value::Null);
        out = out.set("stats", stats).set("best", Self::best_place_of_account(a, ctx));
        if let Some(s) = session {
            let me = &self.accounts[&s.key];
            out = out
                .set("self", s.key == key)
                .set("friend", friend)
                .set("requested", has_id(a, "requests", id_of(me)))
                .set("asked", has_id(me, "requests", id)); // they asked first: adding them makes you friends
        }
        (200, out.done())
    }

    // ---------------------------------------------------------------- rankings (2.26)
    fn rank_value(stat: &str, s: &Value) -> Option<f64> {
        let f = |k: &str| js::get(s, k);
        if stat == "avgSpeed" {
            let (seconds, metres) = (js::to_number(f("seconds")), js::to_number(f("timedMetres")));
            return (seconds >= RANKING_MIN_SECONDS && metres > 0.0).then(|| js::round(metres / seconds * 36.0) / 10.0);
        }
        f(stat).and_then(Value::as_f64)
    }
    fn ranked(&mut self, stat: &str, now: f64) {
        if self.rankings.get(stat).is_some_and(|(t, _)| now - t < RANKING_EVERY) {
            return;
        }
        let mut list = vec![];
        for (key, a) in &self.accounts {
            let Some(s) = pf(a, "stats").filter(|s| js::truthy(Some(s))) else { continue };
            let Some(value) = Self::rank_value(stat, s).filter(|v| v.is_finite() && *v > 0.0) else { continue };
            let nick = pf(a, "nickname");
            let name = match CONFIG.nickname(id_of(a)) {
                Some(n) => n.to_string(),
                None if js::truthy(nick) => js::to_string(nick),
                None => account_name(a),
            };
            list.push(Ranked { key: key.clone(), value, name, rank: 0 });
        }
        list.sort_by(|x, y| (y.value - x.value).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal).then_with(|| locale_cmp(&x.name, &y.name)));
        // the same value, the same rank
        for i in 0..list.len() {
            list[i].rank = if i > 0 && list[i].value == list[i - 1].value { list[i - 1].rank } else { i + 1 };
        }
        self.rankings.insert(stat.to_string(), (now, list));
    }
    pub fn get_rankings(&mut self, q: &crate::http::Form, session: Option<&Session>, now: f64) -> Res {
        let stat = q.get("stat").unwrap_or("").to_string();
        if !RANKINGS.contains(&stat.as_str()) {
            return (400, json!({ "error": "no such stat", "stats": RANKINGS }));
        }
        self.ranked(&stat, now);
        let list = &self.rankings[&stat].1;
        let entry = |e: &Ranked| {
            let a = &self.accounts[&e.key];
            let cc = pf(a, "countryCode").filter(|v| js::truthy(Some(v))).cloned().unwrap_or(Value::Null);
            json!({ "rank": e.rank, "id": js::get(a, "id"), "name": e.name, "countryCode": cc, "verified": verified_of(id_of(a)), "vip": is_vip(a), "value": js::num(e.value) })
        };
        let mine = session.and_then(|s| list.iter().find(|e| e.key == s.key));
        let out = Obj::new()
            .set("stat", stat.clone())
            .set("players", list.len())
            .opt("minSeconds", (stat == "avgSpeed").then(|| js::num(RANKING_MIN_SECONDS)))
            .set("top", list.iter().take(RANKING_SIZE).map(entry).collect::<Vec<_>>())
            .set("me", mine.map_or(Value::Null, entry))
            .done();
        (200, out)
    }

    // ---------------------------------------------------------------- the coins
    pub fn economy_state(&mut self, s: &Session, now: f64) -> Res {
        (200, self.economy.state(self.accounts.get_mut(&s.key).unwrap(), now))
    }
    // POST /account/chest, bundle, craft, scrap, finish, starter: the account is saved when they succeed
    pub fn coins(&mut self, route: &str, s: &Session, body: &Value, now: f64) -> Option<Res> {
        let a = self.accounts.get_mut(&s.key).unwrap();
        let out = match route {
            "/account/chest" => self.economy.chest(a, body, now),
            "/account/bundle" => self.economy.bundle(a, body, now),
            "/account/craft" => self.economy.craft(a, body, now),
            "/account/scrap" => self.economy.scrap(a, body, now),
            "/account/finish" => self.economy.finish(a, body, now),
            "/account/starter" => self.economy.starter(a, body, now),
            _ => return None,
        };
        if out.0 == 200 {
            self.changed(&s.key);
        }
        Some(out)
    }
    pub fn race(&mut self, s: &Session, body: &Value, now: f64) -> Res {
        let (status, out, paid) = self.economy.race(&s.key, body, &mut self.accounts, &self.by_id, now);
        for k in paid {
            self.changed(&k);
        }
        (status, out)
    }
    pub fn market_view(&mut self, s: &Session, now: f64) -> Res {
        let mut changed = vec![];
        let out = market::view(&self.economy, &mut self.accounts, &s.key, now, &mut changed);
        for k in changed {
            self.changed(&k);
        }
        out
    }
    pub fn market_post(&mut self, s: &Session, body: &Value, now: f64) -> Res {
        let mut changed = vec![];
        let out = market::post(&self.economy, &mut self.accounts, &s.key, body, now, &mut changed);
        for k in changed {
            self.changed(&k);
        }
        out
    }
}
