// The Goofy Coins (GC, 2.27): the money of the game, earned by playing, spent on crates that give garage items.
// Kept with each account (account.eco), worked out here only: the game never says "give me so many coins", it says
// what happened (a race finished, a track finished) and the server decides what that is worth, with caps on
// whatever it cannot check.
//
// Earned:
//   - each day the game is opened (presence), a streak of days: 20, 30, 40... up to 70;
//   - a race between players, by place (race(): every player of the race reports the standings the host gave, and
//     they count once two accounts of the race agree): 20 for finishing, 15 per driver beaten, 30 more for the win;
//     x1.5 from 3 minutes, x2 from 8 minutes or in endurance; x1.5 in a tournament; the first RACES_FULL races of
//     the day in full, then half, then a quarter from RACES_HALF on;
//   - a track finished alone (finish()): 5 (CLIENT_CAP a day), 25 more the first time on each official track, 150 and
//     a free crate the first time on the Track of the Week, each week;
//   - a new personal best on a track of the mod (records): 30, RECORDS_CAP a day;
//   - a special tournament (a creator's) once it ends (tournaments): 600 for the winner, 300 on the podium, 100 to
//     every other player, and a Secret crate to each;
//   - each tier of a counted badge (distance, time, wins, tournaments, tracks), once: 100 to 1000;
//   - a creator gives some (POST /account/coins).
// Spent: crates (chest()). Every card is drawn among all the items of its rarity, owned or not. The fragments are off
// (FRAGMENTS_ON); the copies of an item drawn again are kept (dups): SCRAP of them are mixed into one card (scrap()).
//
// The items are those of the garage, listed by the build in catalogue.json: { id: 'pattern:12', rarity, unlock, reward }.
// The draws follow the same laws as the JS server's (not the same generator).
use indexmap::IndexMap;
use rand::Rng;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::js::{self, Obj};
use crate::store;
use crate::weekly::Weekly;

#[cfg(test)]
mod tests;

const LOGIN: [f64; 6] = [20.0, 30.0, 40.0, 50.0, 60.0, 70.0]; // by day of the streak, the last one from then on
const RACE_FINISH: f64 = 20.0;
const RACE_PER_BEATEN: f64 = 15.0;
const RACE_WIN: f64 = 30.0;
const RACE_MIN_SECONDS: f64 = 60.0; // shorter races count for nothing (an endurance race always counts)
const RACES_FULL: f64 = 10.0;
const RACES_HALF: f64 = 25.0; // races a day paid in full, then half, then a quarter
const RACE_WAIT: f64 = 15.0 * 60.0 * 1000.0; // a race's reports wait this long for a second account to agree
const FINISH: f64 = 5.0;
const CLIENT_CAP: f64 = 100.0; // a track finished alone, and the most it gives a day
const FIRST_FINISH: f64 = 25.0;
const WEEKLY: f64 = 150.0;
const FINISH_EVERY: f64 = 8000.0; // ms between two finishes counted (a run takes longer)
const RECORD: f64 = 30.0;
const RECORDS_CAP: f64 = 5.0;
const TOURNAMENT: [f64; 3] = [600.0, 300.0, 300.0];
const TOURNAMENT_ENTRY: f64 = 100.0;
const BADGE_TIERS: [f64; 6] = [100.0, 200.0, 300.0, 500.0, 750.0, 1000.0]; // by tier of a counted badge
const NEWS: usize = 20; // gains kept for the game to announce

// the odds of each rarity, in % (the commons are everybody's: never in a crate)
pub type Odds = [(&'static str, f64); 5];
pub const ODDS: Odds = [("rare", 50.0), ("veryRare", 28.0), ("epic", 14.0), ("legendary", 6.5), ("mythic", 1.5)];
pub struct Chest {
    pub name: &'static str,
    pub price: f64,
    pub items: usize,
    pub floor: Option<&'static str>,
    pub odds: Odds,
}
// the crates: price, items, the least rarity of one of them, and the odds of each card
pub const CHESTS: [Chest; 5] = [
    Chest { name: "daily", price: 0.0, items: 3, floor: None, odds: ODDS }, // the regular crate: free, one an hour
    Chest { name: "epic", price: 1000.0, items: 3, floor: Some("epic"), odds: [("rare", 44.0), ("veryRare", 27.0), ("epic", 20.0), ("legendary", 7.0), ("mythic", 2.0)] },
    Chest { name: "legendary", price: 2000.0, items: 3, floor: Some("epic"), odds: [("rare", 38.0), ("veryRare", 25.0), ("epic", 18.0), ("legendary", 14.0), ("mythic", 5.0)] },
    Chest { name: "weekly", price: 0.0, items: 3, floor: Some("rare"), odds: ODDS }, // free, one per Track of the Week finished
    Chest { name: "secret", price: 0.0, items: 3, floor: Some("legendary"), odds: [("rare", 30.0), ("veryRare", 24.0), ("epic", 20.0), ("legendary", 17.0), ("mythic", 9.0)] },
];
// the packs of the shop's "À la une" (2.28): only the items not owned yet are added
const BUNDLES: [(&str, f64, [&str; 3]); 1] = [("calibra", 5000.0, ["body:4", "rims:21", "pattern:44"])];
const RANK: [&str; 7] = ["common", "rare", "veryRare", "epic", "legendary", "mythic", "icon"];
const PITY_EPIC: f64 = 10.0;
const PITY_LEGENDARY: f64 = 40.0; // an epic or better at the 10th item at the latest, a legendary at the 40th
const FRAGMENTS_ON: bool = false; // the fragments and the making: maybe later
const FRAGMENTS: [(&str, f64); 6] = [("common", 5.0), ("rare", 10.0), ("veryRare", 20.0), ("epic", 40.0), ("legendary", 100.0), ("mythic", 300.0)];
const RESET: &str = "2.27"; // everyone's items taken back once, from this version
const WELCOME_COINS: f64 = 5000.0;
const WELCOME_SINCE: &str = "2.28"; // everyone's balance set to this once
const SCRAP: f64 = 3.0; // copies of an item mixed into one card
const SCRAP_ODDS: Odds = [("rare", 20.0), ("veryRare", 26.0), ("epic", 27.0), ("legendary", 18.0), ("mythic", 9.0)];
const DAILY_EVERY: f64 = 3600.0 * 1000.0; // the regular crate (still 'daily' inside): again after this long
const DAY: f64 = 24.0 * 3600.0 * 1000.0;
const KINDS: [&str; 3] = ["race", "tournament", "endurance"];

// ...but these keep their items: Dash (#0003) keeps their Laguna GT
fn keep(id: f64) -> &'static [&'static str] {
    if id == 3.0 { &["body:3"] } else { &[] }
}
fn rank(r: &str) -> isize {
    RANK.iter().position(|x| *x == r).map_or(-1, |i| i as isize)
}
fn day(t: f64) -> String {
    js::iso(t)[..10].to_string()
}
fn odds_json(o: &Odds) -> Value {
    Value::Object(o.iter().map(|(k, v)| (k.to_string(), js::num(*v))).collect())
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub rarity: String,
    pub unlock: bool,
    pub reward: bool,
}

struct Pending {
    time: f64,
    reports: IndexMap<i64, String>,
}

pub struct Economy {
    items: HashMap<String, Item>,
    pool: IndexMap<String, Vec<String>>, // what a crate can give, by rarity
    official: HashSet<String>,
    weekly: Arc<Weekly>,
    pending: HashMap<String, Pending>,
    settled: HashMap<String, f64>,
}

impl Economy {
    pub fn load(weekly: Arc<Weekly>) -> Economy {
        let catalogue: Vec<Value> = store::static_json("catalogue.json").and_then(|v| v.as_array().cloned()).unwrap_or_default();
        let official = store::string_list(store::static_json("official_tracks.json")).unwrap_or_default();
        Economy::new(&catalogue, official.into_iter().collect(), weekly)
    }

    pub fn new(catalogue: &[Value], official: HashSet<String>, weekly: Arc<Weekly>) -> Economy {
        let mut items = HashMap::new();
        let mut pool: IndexMap<String, Vec<String>> = IndexMap::new();
        for i in catalogue {
            let item = Item {
                id: js::to_string(js::get(i, "id")),
                rarity: js::to_string(js::get(i, "rarity")),
                unlock: js::truthy(js::get(i, "unlock")),
                reward: js::truthy(js::get(i, "reward")),
            };
            if !item.unlock && !item.reward && ODDS.iter().any(|(r, _)| *r == item.rarity) {
                pool.entry(item.rarity.clone()).or_default().push(item.id.clone());
            }
            items.insert(item.id.clone(), item);
        }
        if catalogue.is_empty() {
            println!("economy: no catalogue.json, the crates are empty (run the build)");
        }
        Economy { items, pool, official, weekly, pending: HashMap::new(), settled: HashMap::new() }
    }

    // the account's coins, items and counters, made and brought up to date (once: RESET, WELCOME)
    pub fn eco<'a>(&self, a: &'a mut Value, now: f64) -> &'a mut Map<String, Value> {
        let id = js::f64_of(js::get(a, "id"));
        let id_text = js::to_string(js::get(a, "id"));
        let account = js::obj(a);
        js::nullish_assign(account, "eco", || json!({}));
        let e = js::obj(account.get_mut("eco").unwrap());
        js::nullish_assign(e, "coins", || json!(0));
        js::nullish_assign(e, "frags", || json!(0));
        js::nullish_assign(e, "inv", || json!([]));
        js::nullish_assign(e, "free", || json!(0));
        js::nullish_assign(e, "secret", || json!(0));
        js::nullish_assign(e, "daily", || Value::Null); // when its regular crate was last opened (ms; a day before 2.29)
        js::nullish_assign(e, "pity", || json!({ "e": 0, "l": 0 }));
        js::nullish_assign(e, "login", || json!({ "day": null, "streak": 0 }));
        let today = day(now);
        if e.get("today").and_then(|t| js::get(t, "day")).and_then(Value::as_str) != Some(today.as_str()) {
            e.insert("today".into(), json!({ "day": today, "races": 0, "client": 0, "records": 0 }));
        }
        for k in ["maps", "paid", "races", "news"] {
            js::nullish_assign(e, k, || json!([]));
        }
        js::nullish_assign(e, "dups", || json!({})); // the copies drawn again, by item: { 'pattern:12': 2 }
        if e.get("reset").and_then(Value::as_str) != Some(RESET) {
            let before = e.get("inv").and_then(Value::as_array).map_or(0, Vec::len);
            let kept: Vec<Value> = keep(id).iter().filter(|i| self.items.contains_key(**i)).map(|i| json!(i)).collect();
            let after = kept.len();
            e.insert("inv".into(), Value::Array(kept));
            e.insert("dups".into(), json!({}));
            e.insert("reset".into(), json!(RESET));
            e.insert("starter".into(), json!(true));
            if before > after {
                println!("economy: #{id_text} starts again from the commons ({} item(s) taken back)", before - after);
            }
        }
        if e.get("welcome").and_then(Value::as_str) != Some(WELCOME_SINCE) {
            let gain = WELCOME_COINS - js::f64_of(e.get("coins"));
            e.insert("welcome".into(), json!(WELCOME_SINCE));
            e.insert("coins".into(), js::num(WELCOME_COINS));
            if gain > 0.0 {
                js::arr(e, "news").push(json!({ "coins": js::num(gain), "reason": "gift", "time": js::num(now) }));
            }
            println!("economy: #{id_text} set to {WELCOME_COINS} GC ({}{})", if gain >= 0.0 { "+" } else { "" }, js::fmt_number(gain));
        }
        e
    }

    fn daily_next(e: &Map<String, Value>) -> f64 {
        let at = match e.get("daily") {
            Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
            Some(Value::String(s)) => {
                let t = js::parse_date(s);
                if t.is_nan() || t == 0.0 { 0.0 } else { t }
            }
            _ => 0.0,
        };
        at + DAILY_EVERY
    }
    // this week's Track of the Week already finished (its GC and crate paid)
    fn week_done(&self, e: &Map<String, Value>, now: f64) -> bool {
        self.weekly.current(now).is_some_and(|w| e.get("week").and_then(Value::as_str) == Some(w.end_time.as_str()))
    }
    pub fn owns(&self, a: &mut Value, id: &str, now: f64) -> bool {
        self.items.get(id).is_some_and(|i| i.rarity == "common") || js::includes(self.eco(a, now).get("inv"), &json!(id))
    }
    // coins to an account, announced by the game (news) unless quiet
    pub fn credit(&self, a: &mut Value, coins: f64, reason: &str, more: &[(&str, Value)], quiet: bool, now: f64) -> f64 {
        let coins = js::round(coins);
        if coins.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return 0.0;
        }
        let e = self.eco(a, now);
        let total = js::f64_of(e.get("coins")) + coins;
        e.insert("coins".into(), js::num(total));
        let news = js::arr(e, "news");
        if !quiet {
            let mut n = Obj::new().set("coins", js::num(coins)).set("reason", reason);
            for (k, v) in more {
                n = n.set(k, v.clone());
            }
            news.push(n.set("time", js::num(now)).done());
        }
        if news.len() > NEWS {
            news.drain(..news.len() - NEWS);
        }
        coins
    }

    pub fn rules() -> Value {
        let chests: Map<String, Value> = CHESTS
            .iter()
            .map(|c| {
                let v = json!({ "price": js::num(c.price), "items": c.items, "floor": c.floor, "odds": odds_json(&c.odds) });
                (c.name.to_string(), v)
            })
            .collect();
        let bundles: Map<String, Value> = BUNDLES.iter().map(|(k, p, i)| (k.to_string(), json!({ "price": js::num(*p), "items": i }))).collect();
        let fragments: Map<String, Value> = FRAGMENTS.iter().map(|(k, v)| (k.to_string(), js::num(*v))).collect();
        let craft: Map<String, Value> = FRAGMENTS.iter().map(|(k, v)| (k.to_string(), js::num(v * 4.0))).collect();
        json!({
            "chests": chests, "bundles": bundles, "odds": odds_json(&ODDS), "scrap": js::num(SCRAP), "scrapOdds": odds_json(&SCRAP_ODDS),
            "making": FRAGMENTS_ON, "fragments": fragments, "craft": craft, "clientCap": js::num(CLIENT_CAP),
            "racesFull": js::num(RACES_FULL), "racesHalf": js::num(RACES_HALF), "recordsCap": js::num(RECORDS_CAP),
        })
    }

    // what the game shows: the balance, the items, the prices
    pub fn state(&self, a: &mut Value, now: f64) -> Value {
        let e = self.eco(a, now);
        let get = |k: &str| e.get(k).cloned().unwrap_or(Value::Null);
        let sub = |o: &str, k: &str| e.get(o).and_then(|x| js::get(x, k)).cloned();
        let pity = |k: &str, of: f64| js::num(of - js::f64_of(e.get("pity").and_then(|p| js::get(p, k))));
        let next = Self::daily_next(e);
        Obj::new()
            .set("coins", get("coins"))
            .set("frags", if FRAGMENTS_ON { get("frags") } else { json!(0) })
            .set("free", get("free"))
            .set("secret", get("secret"))
            .set("dups", get("dups"))
            .set("daily", now >= next)
            .set("dailyNext", js::num(next))
            .set("weekDone", self.week_done(e, now))
            .set("inv", get("inv"))
            .opt("streak", sub("login", "streak"))
            .set("starter", js::truthy(e.get("starter")))
            .set("today", Obj::new().opt("races", sub("today", "races")).opt("client", sub("today", "client")).opt("records", sub("today", "records")).done())
            .set("pity", json!({ "epic": pity("e", PITY_EPIC), "legendary": pity("l", PITY_LEGENDARY) }))
            .set("rules", Self::rules())
            .done()
    }
    // { ...rest, ...state(a) }
    fn with_state(&self, a: &mut Value, rest: Value, now: f64) -> Value {
        let state = self.state(a, now);
        Obj::new().spread(&rest).spread(&state).done()
    }
    // the gains since the game last asked, to announce (and forgotten)
    pub fn news(&self, a: &mut Value, now: f64) -> Vec<Value> {
        let e = self.eco(a, now);
        match e.insert("news".into(), json!([])) {
            Some(Value::Array(l)) => l,
            _ => vec![],
        }
    }

    // ---------------------------------------------------------------- earning
    // the first presence of the day (true: something changed)
    pub fn login(&self, a: &mut Value, now: f64) -> bool {
        let today = day(now);
        let e = self.eco(a, now);
        let login = js::obj(e.get_mut("login").unwrap());
        if login.get("day").and_then(Value::as_str) == Some(today.as_str()) {
            return false;
        }
        let streak = if login.get("day").and_then(Value::as_str) == Some(day(now - DAY).as_str()) { js::f64_of(login.get("streak")) + 1.0 } else { 1.0 };
        login.insert("streak".into(), js::num(streak));
        login.insert("day".into(), json!(today));
        let i = (streak.min(LOGIN.len() as f64) - 1.0) as isize;
        let coins = if i >= 0 { LOGIN[i as usize] } else { f64::NAN };
        self.credit(a, coins, "login", &[("streak", js::num(streak))], false, now);
        true
    }
    // the counted badges owned (id, tier): each tier pays once
    pub fn badges(&self, a: &mut Value, owned: &[(String, usize)], now: f64) -> bool {
        let mut any = false;
        for (id, tier) in owned {
            let e = self.eco(a, now);
            if js::includes(e.get("paid"), &json!(id)) {
                continue;
            }
            js::arr(e, "paid").push(json!(id));
            self.credit(a, BADGE_TIERS[(*tier).min(BADGE_TIERS.len() - 1)], "badge", &[("badge", json!(id))], false, now);
            any = true;
        }
        any
    }
    // a track finished alone
    pub fn finish(&self, a: &mut Value, body: &Value, now: f64) -> (u16, Value) {
        let track = js::string_or_empty(js::get(body, "trackId"));
        if !crate::records::hex64(&track) {
            return (400, json!({ "error": "bad track" }));
        }
        let e = self.eco(a, now);
        if now - js::num_or_zero(e.get("lastFinish")) < FINISH_EVERY {
            return (200, self.with_state(a, json!({ "gained": 0, "gains": [] }), now));
        }
        e.insert("lastFinish".into(), js::num(now));
        let mut gains = vec![];
        let mut gained = 0.0;
        let mut pay = |a: &mut Value, n: f64, reason: &str, more: &[(&str, Value)]| {
            let g = self.credit(a, n, reason, more, true, now); // announced by the game
            if g != 0.0 {
                let mut o = Obj::new().set("coins", js::num(g)).set("reason", reason);
                for (k, v) in more {
                    o = o.set(k, v.clone());
                }
                gains.push(o.done());
            }
            g
        };
        let client = js::f64_of(e.get("today").and_then(|t| js::get(t, "client")));
        if client < CLIENT_CAP {
            let n = FINISH.min(CLIENT_CAP - client);
            js::obj(e.get_mut("today").unwrap()).insert("client".into(), js::num(client + n));
            gained += pay(a, n, "finish", &[]);
        }
        let short = &track[..16];
        let e = self.eco(a, now);
        if self.official.contains(&track) && !js::includes(e.get("maps"), &json!(short)) {
            js::arr(e, "maps").push(json!(short));
            gained += pay(a, FIRST_FINISH, "firstFinish", &[("trackId", json!(track))]);
        }
        if let Some(week) = self.weekly.current(now) {
            let e = self.eco(a, now);
            if week.track_id == track && e.get("week").and_then(Value::as_str) != Some(week.end_time.as_str()) {
                e.insert("week".into(), json!(week.end_time));
                let free = js::f64_of(e.get("free")) + 1.0;
                e.insert("free".into(), js::num(free));
                gained += pay(a, WEEKLY, "weekly", &[("trackId", json!(track))]);
            }
        }
        (200, self.with_state(a, json!({ "gained": js::num(gained), "gains": gains }), now))
    }
    // a new personal best on a track of the mod (records)
    pub fn record(&self, a: &mut Value, track: Option<&str>, now: f64) -> bool {
        let e = self.eco(a, now);
        let today = js::obj(e.get_mut("today").unwrap());
        let records = js::f64_of(today.get("records"));
        if records >= RECORDS_CAP {
            return false;
        }
        today.insert("records".into(), js::num(records + 1.0));
        let more: Vec<(&str, Value)> = track.map(|t| ("trackId", json!(t))).into_iter().collect();
        self.credit(a, RECORD, "record", &more, false, now);
        true
    }
    // a special tournament ended: the account at place `i` (0: the winner) of it
    pub fn tournament(&self, a: &mut Value, i: usize, track_name: &Value, now: f64) {
        let e = self.eco(a, now);
        let secret = js::f64_of(e.get("secret")) + 1.0; // and a Secret crate to each player
        e.insert("secret".into(), js::num(secret));
        let coins = TOURNAMENT.get(i).copied().unwrap_or(TOURNAMENT_ENTRY);
        let more = [("place", json!(i + 1)), ("track", track_name.clone()), ("secret", json!(1))];
        self.credit(a, coins, "tournament", &more, false, now);
    }

    // ---------------------------------------------------------------- races between players
    // Each player of a race sends what the host gave: { uid, kind, special, grid, seconds, standings (account numbers
    // by place, null for a player with no account) }. Once two accounts of the race sent the same, every account in it
    // is paid. Until then the reports wait RACE_WAIT. -> (status, body, the accounts paid)
    pub fn race(&mut self, me: &str, body: &Value, accounts: &mut IndexMap<String, Value>, by_id: &HashMap<i64, String>, now: f64) -> (u16, Value, Vec<String>) {
        self.pending.retain(|_, p| now - p.time <= RACE_WAIT);
        self.settled.retain(|_, t| now - *t <= 2.0 * RACE_WAIT);
        let bad = || (400, json!({ "error": "bad race" }), vec![]);
        let uid = js::string_or_empty(js::get(body, "uid"));
        let kind = js::string_or_empty(js::get(body, "kind"));
        let grid = js::to_number(js::get(body, "grid"));
        let seconds = js::round(js::to_number(js::get(body, "seconds")));
        let standings: Option<Vec<Option<f64>>> = js::get(body, "standings")
            .and_then(Value::as_array)
            .map(|l| l.iter().map(|id| js::safe_int_value(Some(id)).filter(|x| *x > 0.0)).collect());
        let uid_ok = (16..=32).contains(&uid.len()) && uid.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let Some(standings) = standings else { return bad() };
        if !uid_ok || !KINDS.contains(&kind.as_str()) || !js::is_integer(grid) || !(2.0..=64.0).contains(&grid)
            || !seconds.is_finite() || seconds < 0.0 || seconds > 4.0 * 3600.0 || standings.is_empty() || standings.len() as f64 > grid
        {
            return bad();
        }
        let ids: Vec<f64> = standings.iter().flatten().copied().collect();
        if ids.iter().map(|x| x.to_bits()).collect::<HashSet<_>>().len() != ids.len() {
            return bad();
        }
        let my_id = js::f64_of(accounts.get(me).and_then(|a| js::get(a, "id")));
        if !ids.contains(&my_id) {
            return (403, json!({ "error": "not in this race" }), vec![]);
        }
        let mine = accounts.get_mut(me).unwrap();
        if self.settled.contains_key(&uid) || js::includes(self.eco(mine, now).get("races"), &json!(uid)) {
            return (200, json!({ "counted": true }), vec![]);
        }
        if ids.len() < 2 {
            return (200, json!({ "counted": false, "reason": "alone" }), vec![]); // players with no account pay nothing
        }
        if kind != "endurance" && seconds < RACE_MIN_SECONDS {
            return (200, json!({ "counted": false, "reason": "short" }), vec![]);
        }
        let special = js::get(body, "special") == Some(&Value::Bool(true));
        let standings_json: Vec<Value> = standings.iter().map(|x| x.map_or(Value::Null, js::num)).collect();
        let key = js::stringify(&json!([kind, special, js::num(grid), js::num(seconds), standings_json]));
        let p = self.pending.entry(uid.clone()).or_insert_with(|| Pending { time: now, reports: IndexMap::new() });
        p.reports.insert(my_id as i64, key.clone());
        let agreeing = p.reports.values().filter(|k| **k == key).count();
        if agreeing < 2 {
            return (202, json!({ "counted": false, "reason": "waiting" }), vec![]);
        }
        // agreed: everybody in the race is paid, by place
        self.pending.remove(&uid);
        self.settled.insert(uid.clone(), now);
        let mut gained = 0.0;
        let mut paid = vec![];
        for (i, id) in standings.iter().enumerate() {
            let Some(id) = id else { continue };
            let Some(key) = by_id.get(&(*id as i64)).filter(|_| js::is_safe_integer(*id)) else { continue };
            let Some(a) = accounts.get_mut(key) else { continue };
            let e = self.eco(a, now);
            if js::includes(e.get("races"), &json!(uid)) {
                continue;
            }
            let races = js::arr(e, "races");
            races.push(json!(uid));
            if races.len() > 50 {
                races.drain(..races.len() - 50);
            }
            let today = js::obj(e.get_mut("today").unwrap());
            let races_today = js::f64_of(today.get("races"));
            let coins = pay_of(i + 1, grid, &kind, special, seconds, races_today);
            today.insert("races".into(), js::num(races_today + 1.0));
            let more = [("place", json!(i + 1)), ("grid", js::num(grid)), ("kind", json!(kind)), ("special", json!(special))];
            self.credit(a, coins, "race", &more, *id == my_id, now); // the reporter's game announces its own
            if *id == my_id {
                gained = coins;
            }
            paid.push(key.clone());
        }
        println!("economy: race {} ({kind}, {} cars, {} s) paid to {} account(s)", &uid[..8], js::fmt_number(grid), js::fmt_number(seconds), ids.len());
        (200, json!({ "counted": true, "gained": js::num(gained) }), paid)
    }

    // ---------------------------------------------------------------- spending
    fn roll_rarity(&self, e: &Map<String, Value>, floor: Option<&str>, odds: &Odds) -> Option<&'static str> {
        let pity = |k: &str| js::f64_of(e.get("pity").and_then(|p| js::get(p, k)));
        let mut ranks: Vec<(&'static str, f64)> = odds.to_vec();
        let at_least = |ranks: &[(&'static str, f64)], r: &str| ranks.iter().filter(|(x, _)| rank(x) >= rank(r)).copied().collect::<Vec<_>>();
        if pity("l") + 1.0 >= PITY_LEGENDARY {
            ranks = at_least(&ranks, "legendary");
        } else if pity("e") + 1.0 >= PITY_EPIC {
            ranks = at_least(&ranks, "epic");
        }
        if let Some(f) = floor {
            ranks = at_least(&ranks, f);
        }
        ranks.retain(|(x, _)| self.pool.get(*x).is_some_and(|p| !p.is_empty()));
        if ranks.is_empty() {
            return None;
        }
        let total: f64 = ranks.iter().map(|(_, o)| o).sum();
        let mut roll = f64::from(rand::thread_rng().gen_range(0..1_000_000_000u32)) / 1e9 * total;
        for (x, o) in &ranks {
            roll -= o;
            if roll < 0.0 {
                return Some(x);
            }
        }
        ranks.last().map(|(x, _)| *x)
    }

    fn draw(&self, a: &mut Value, floor: Option<&str>, odds: &Odds, now: f64) -> Option<Value> {
        let e = self.eco(a, now);
        let rarity = self.roll_rarity(e, floor, odds)?;
        let r = rank(rarity);
        let pity = js::obj(e.get_mut("pity").unwrap());
        let pe = if r >= rank("epic") { 0.0 } else { js::f64_of(pity.get("e")) + 1.0 };
        let pl = if r >= rank("legendary") { 0.0 } else { js::f64_of(pity.get("l")) + 1.0 };
        pity.insert("e".into(), js::num(pe));
        pity.insert("l".into(), js::num(pl));
        let list = &self.pool[rarity];
        let id = list[rand::thread_rng().gen_range(0..list.len())].clone();
        if self.owns(a, &id, now) {
            let e = self.eco(a, now);
            let dups = js::obj(e.get_mut("dups").unwrap());
            let copies = js::num_or_zero(dups.get(&id)) + 1.0;
            dups.insert(id.clone(), js::num(copies));
            return Some(json!({ "id": id, "rarity": rarity, "duplicate": true, "copies": js::num(copies) }));
        }
        js::arr(self.eco(a, now), "inv").push(json!(id));
        Some(json!({ "id": id, "rarity": rarity, "duplicate": false }))
    }

    pub fn chest(&self, a: &mut Value, body: &Value, now: f64) -> (u16, Value) {
        let kind = js::string_or_empty(js::get(body, "type"));
        let Some(c) = CHESTS.iter().find(|c| c.name == kind) else {
            return (400, json!({ "error": "no such crate" }));
        };
        if self.pool.is_empty() {
            return (503, json!({ "error": "no items" }));
        }
        let e = self.eco(a, now);
        if kind == "daily" && now < Self::daily_next(e) {
            return (409, self.with_state(a, json!({ "error": "tomorrow" }), now));
        }
        let (coins, free, secret) = (js::f64_of(e.get("coins")), js::f64_of(e.get("free")), js::f64_of(e.get("secret")));
        let short = match kind.as_str() {
            "daily" => false,
            "weekly" => free < 1.0,
            "secret" => secret < 1.0,
            _ => coins < c.price,
        };
        if short {
            return (402, self.with_state(a, json!({ "error": "not enough" }), now));
        }
        match kind.as_str() {
            "daily" => e.insert("daily".into(), js::num(now)),
            "weekly" => e.insert("free".into(), js::num(free - 1.0)),
            "secret" => e.insert("secret".into(), js::num(secret - 1.0)),
            _ => e.insert("coins".into(), js::num(coins - c.price)),
        };
        let mut got: Vec<Value> = vec![];
        for n in 0..c.items {
            // the floor: on the last item, if none of the others reached it
            let floor = c.floor.filter(|f| n == c.items - 1 && !got.iter().any(|g| rank(js::str_of(js::get(g, "rarity")).unwrap_or("")) >= rank(f)));
            if let Some(g) = self.draw(a, floor, &c.odds, now) {
                got.push(g);
            }
        }
        let names: Vec<String> = got.iter().map(|g| format!("{}{}", js::to_string(js::get(g, "id")), if js::truthy(js::get(g, "duplicate")) { "(x2)" } else { "" })).collect();
        println!("economy: #{} opened a {kind} crate: {}", js::to_string(js::get(a, "id")), names.join(", "));
        (200, self.with_state(a, json!({ "items": got }), now))
    }

    // a pack bought: its items not owned yet, given at once, shown as cards
    pub fn bundle(&self, a: &mut Value, body: &Value, now: f64) -> (u16, Value) {
        let key = js::string_or_empty(js::get(body, "bundle"));
        let Some((_, price, items)) = BUNDLES.iter().find(|(k, _, _)| *k == key) else {
            return (400, json!({ "error": "no such pack" }));
        };
        let missing: Vec<&str> = items.iter().copied().filter(|id| self.items.contains_key(*id) && !self.owns(a, id, now)).collect();
        if missing.is_empty() {
            return (409, self.with_state(a, json!({ "error": "owned" }), now));
        }
        let e = self.eco(a, now);
        let coins = js::f64_of(e.get("coins"));
        if coins < *price {
            return (402, self.with_state(a, json!({ "error": "not enough" }), now));
        }
        e.insert("coins".into(), js::num(coins - price));
        js::arr(e, "inv").extend(missing.iter().map(|id| json!(id)));
        println!("economy: #{} bought the {key} pack: {}", js::to_string(js::get(a, "id")), missing.join(", "));
        let cards: Vec<Value> = missing.iter().map(|id| json!({ "id": id, "rarity": self.items[*id].rarity, "duplicate": false })).collect();
        (200, self.with_state(a, json!({ "items": cards }), now))
    }

    // SCRAP copies of an item mixed into one card: better odds than a crate's, at least the rarity of the item
    pub fn scrap(&self, a: &mut Value, body: &Value, now: f64) -> (u16, Value) {
        let id = js::string_or_empty(js::get(body, "item"));
        let Some(item) = self.items.get(&id).filter(|i| self.pool.contains_key(&i.rarity)) else {
            return (400, json!({ "error": "cannot be scrapped" }));
        };
        let e = self.eco(a, now);
        let dups = js::obj(e.get_mut("dups").unwrap());
        let have = js::num_or_zero(dups.get(&id));
        if have < SCRAP {
            return (402, self.with_state(a, json!({ "error": "not enough" }), now));
        }
        let left = js::f64_of(dups.get(&id)) - SCRAP;
        if left == 0.0 {
            dups.shift_remove(&id);
        } else {
            dups.insert(id.clone(), js::num(left));
        }
        let g = self.draw(a, Some(&item.rarity), &SCRAP_ODDS, now);
        let into = g.as_ref().map_or("undefined".to_string(), |g| js::to_string(js::get(g, "id")));
        let dup = g.as_ref().is_some_and(|g| js::truthy(js::get(g, "duplicate")));
        println!("economy: #{} scrapped {SCRAP} {id} into {into}{}", js::to_string(js::get(a, "id")), if dup { "(x2)" } else { "" });
        (200, self.with_state(a, json!({ "items": g.into_iter().collect::<Vec<_>>() }), now))
    }

    // making an item with fragments: off (FRAGMENTS_ON)
    pub fn craft(&self, _a: &mut Value, _body: &Value, _now: f64) -> (u16, Value) {
        (404, json!({ "error": "not found" }))
    }

    // once per account: the parts of the cars it drove were its own; since RESET (which every account has gone
    // through as soon as it is read) nobody keeps them: an older game asking gets nothing more
    pub fn starter(&self, a: &mut Value, _body: &Value, now: f64) -> (u16, Value) {
        let e = self.eco(a, now);
        e.insert("starter".into(), json!(true));
        (200, self.with_state(a, json!({ "kept": [] }), now))
    }

    // a creator gives (or takes) an item that is not an icon (those are the account's unlocks)
    pub fn is_item(&self, id: &str) -> bool {
        self.items.get(id).is_some_and(|i| !i.unlock)
    }
    pub fn give(&self, a: &mut Value, id: &str, on: bool, now: f64) {
        let e = self.eco(a, now);
        let inv = js::arr(e, "inv");
        if on {
            inv.push(json!(id));
            let mut seen = HashSet::new();
            inv.retain(|x| seen.insert(js::stringify(x)));
        } else {
            inv.retain(|x| x.as_str() != Some(id));
        }
    }
    pub fn gift(&self, a: &mut Value, coins: f64, now: f64) {
        if coins >= 0.0 {
            self.credit(a, coins, "gift", &[], false, now);
        } else {
            let e = self.eco(a, now);
            let left = (js::f64_of(e.get("coins")) + coins).max(0.0);
            e.insert("coins".into(), js::num(left));
        }
    }

    // the Marché (market): the items a crate can give are the ones traded
    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.get(id)
    }
    pub fn tradable(&self, id: &str) -> bool {
        self.items.get(id).is_some_and(|i| !i.unlock && !i.reward && ODDS.iter().any(|(r, _)| *r == i.rarity))
    }
    pub fn item_count(&self) -> usize {
        self.items.len()
    }
}

fn pay_of(place: usize, grid: f64, kind: &str, special: bool, seconds: f64, races_today: f64) -> f64 {
    let beaten = (grid - place as f64).max(0.0);
    let base = RACE_FINISH + RACE_PER_BEATEN * beaten + if place == 1 { RACE_WIN } else { 0.0 };
    let mut mult = if kind == "endurance" || seconds >= 480.0 { 2.0 } else if seconds >= 180.0 { 1.5 } else { 1.0 };
    if special || kind == "tournament" {
        mult *= 1.5;
    }
    let rate = if races_today < RACES_FULL { 1.0 } else if races_today < RACES_HALF { 0.5 } else { 0.25 };
    js::round(base * mult * rate)
}
