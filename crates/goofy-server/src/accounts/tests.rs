use super::*;
use crate::http::Form;

const T: f64 = 1_800_000_000_000.0;

fn accounts() -> Accounts {
    let economy = Economy::new(&[json!({ "id": "pattern:3", "rarity": "rare", "unlock": null, "reward": false })], HashSet::new(), Arc::new(Weekly::new(vec![])));
    Accounts::with_economy(economy, false)
}
fn records() -> Records {
    let mut r = Records::with_tracks(false, None, HashSet::new());
    r.loaded(None);
    r
}
fn session(a: &mut Accounts, key: &str) -> Session {
    let s = a.new_session(key);
    a.session_of(Some(&format!("Bearer {s}"))).unwrap()
}

#[test]
fn scrypt_like_node() {
    // require('crypto').scryptSync('a'.repeat(64), '0'.repeat(32), 32).toString('hex')
    assert_eq!(scrypt(&"a".repeat(64), &"0".repeat(32)), "2698a539aa8534259184d9b00d128f3af26182ee49b84e552ac900e4543b5037");
    assert_eq!(same_hex("ab", "ab"), Some(true));
    assert_eq!(same_hex("ab", "ac"), Some(false));
    assert_eq!(same_hex("ab", "abcd"), None);
}

#[test]
fn the_file_name_of_an_account() {
    assert_eq!(file_of("bob"), format!("account-{}.json", &sha256("bob")[..16]));
}

#[test]
fn numbers_reserved_removed_renamed_on_load() {
    let mut a = accounts();
    let list = vec![
        json!({ "name": "Old", "sessions": [], "updated": "2025-01-02T00:00:00.000Z" }), // before the numbers
        json!({ "name": "Shyn", "id": 4, "sessions": ["s1"], "friends": [], "requests": [] }),
        json!({ "name": "Chloooo", "id": 2, "sessions": [], "friends": [4], "requests": [] }),
        json!({ "name": "ffff", "id": 3, "sessions": ["s2"], "friends": [4, 2], "requests": [2] }),
    ];
    a.loaded(list);
    // Old: the first free number past the reserved ones
    assert_eq!(a.get("old").unwrap()["id"], 5); // 1 and 2 reserved, 3 and 4 taken
    assert_eq!(a.get("old").unwrap()["created"], "2025-01-02T00:00:00.000Z");
    // Chloooo removed: out of the others' lists
    assert!(!a.has("chloooo"));
    assert_eq!(a.get("dash").unwrap()["requests"], json!([]));
    // ffff renamed Dash, keeping the name its keys come from
    let dash = a.get("dash").unwrap();
    assert_eq!(dash["name"], "Dash");
    assert_eq!(dash["keyName"], "ffff");
    assert_eq!(a.key_for("ffff"), "dash");
    assert_eq!(a.key_name(&json!({ "name": "FFFF" })).1, json!({ "keyName": "ffff" }));
    // Shyn takes the number kept for it, and the lists follow
    assert_eq!(a.get("shyn").unwrap()["id"], 1);
    assert_eq!(a.get("dash").unwrap()["friends"], json!([1]));
    assert!(a.dirty.contains("chloooo") && a.dirty.contains("ffff"));
}

#[test]
fn saves_versioned() {
    let mut a = accounts();
    a.loaded(vec![]);
    let (s, out) = a.create("Bob", "bob", "salt".into(), "hash".into(), T);
    assert_eq!(s, 200);
    assert_eq!(out["id"], 3);
    let me = session(&mut a, "bob");
    assert_eq!(a.put_save(&me, &json!({ "version": 0, "blob": "QUJD" }), T), (200, json!({ "version": 1 })));
    assert_eq!(a.put_save(&me, &json!({ "version": 0, "blob": "QUJD" }), T), (409, json!({ "version": 1, "blob": "QUJD" })));
    assert_eq!(a.put_save(&me, &json!({ "version": 1, "blob": "!" }), T).0, 400);
    assert_eq!(a.get_save(&me, Some("1")), (200, json!({ "version": 1 })));
    assert_eq!(a.get_save(&me, None), (200, json!({ "version": 1, "blob": "QUJD" })));
    a.logout(&me);
    assert!(a.session_of(Some(&format!("Bearer {}", "0".repeat(64)))).is_none());
}

#[test]
fn ten_sessions_at_most() {
    let mut a = accounts();
    a.loaded(vec![]);
    a.create("Bob", "bob", "s".into(), "h".into(), T);
    let first = a.new_session("bob");
    for _ in 0..10 {
        a.new_session("bob");
    }
    assert!(a.session_of(Some(&format!("Bearer {first}"))).is_none());
    assert_eq!(a.get("bob").unwrap()["sessions"].as_array().unwrap().len(), MAX_SESSIONS);
}

#[test]
fn friends_and_presence() {
    let mut a = accounts();
    a.loaded(vec![]);
    a.create("Shyn", "shyn", "s".into(), "h".into(), T);
    a.create("Bob", "bob", "s".into(), "h".into(), T);
    let (shyn, bob) = (session(&mut a, "shyn"), session(&mut a, "bob"));
    assert_eq!(a.friend_action(&bob, &json!({ "action": "add", "id": "#1" })), (200, json!({ "sent": true })));
    assert_eq!(a.friend_action(&shyn, &json!({ "action": "accept", "id": 3 })), (200, json!({ "friends": true })));
    let r = records();
    let open = |c: &str| c == "ROOM1";
    let ctx = Ctx { records: &r, room_open: &open };
    let (_, out) = a.update_presence(&shyn, &json!({ "state": "playing", "room": "room-1", "profile": { "nickname": " S ", "badges": ["creator", "x"], "frame": "creator", "distance": 600000 } }), &ctx, T);
    assert_eq!(out["verified"], "creator");
    assert_eq!(out["badges"], json!(["creator", "km:500"]));
    assert_eq!(out["unlocks"], json!(["mp4_7a", "r26"]));
    assert_eq!(out["eco"]["coins"], 5000 + 20 + 100); // the day's first visit, the 500 km tier
    let (_, friends) = a.get_friends(&bob, &ctx, T + 1000.0);
    let s = &friends["friends"][0];
    assert_eq!((s["name"].clone(), s["state"].clone(), s["room"].clone(), s["frame"].clone()), (json!("Shyn"), json!("room"), json!("ROOM1"), json!("creator")));
    assert_eq!(s["badges"], json!(["creator"]));
    // a minute and a quarter later, offline
    let (_, friends) = a.get_friends(&bob, &ctx, T + ONLINE + 1.0);
    assert_eq!(friends["friends"][0]["state"], "offline");
    assert_eq!(a.friend_action(&bob, &json!({ "action": "add", "id": 3 })).0, 400);
}

#[test]
fn creators_give_coins_and_items() {
    let mut a = accounts();
    a.loaded(vec![]);
    a.create("Shyn", "shyn", "s".into(), "h".into(), T);
    a.create("Bob", "bob", "s".into(), "h".into(), T);
    let (shyn, bob) = (session(&mut a, "shyn"), session(&mut a, "bob"));
    assert_eq!(a.give_coins(&bob, &json!({ "id": 1, "coins": 5 }), T).0, 403);
    assert_eq!(a.give_coins(&shyn, &json!({ "id": 3, "coins": 10.7 }), T), (200, json!({ "id": 3, "coins": 5010 })));
    assert_eq!(a.give_coins(&shyn, &json!({ "id": 3, "coins": 2e6 }), T).0, 400);
    let (_, out) = a.give_unlock(&shyn, &json!({ "id": 3, "item": "pattern:3" }), T);
    assert_eq!(out["inv"], json!(["pattern:3"]));
    let (_, out) = a.give_unlock(&shyn, &json!({ "id": 3, "item": "mp4_7a" }), T);
    assert_eq!(out["unlocks"], json!(["mp4_7a", "r26"])); // r26: #0003 in UNLOCKS
    a.give_unlock(&shyn, &json!({ "id": 3, "item": "mp4_7a", "give": false }), T);
    assert!(a.get("bob").unwrap().get("unlocks").is_none());
}

#[test]
fn rankings_tied_values_share_a_rank() {
    let mut a = accounts();
    let stats = |m: u32| json!({ "nickname": null, "stats": { "metres": m, "seconds": 3600, "timedMetres": 36000 } });
    a.loaded(vec![
        json!({ "name": "bee", "id": 6, "sessions": [], "profile": stats(10) }),
        json!({ "name": "Ann", "id": 7, "sessions": [], "profile": stats(10) }),
        json!({ "name": "cid", "id": 8, "sessions": [], "profile": stats(20) }),
    ]);
    let (_, out) = a.get_rankings(&Form::parse("stat=metres"), None, T);
    let top: Vec<(Value, Value)> = out["top"].as_array().unwrap().iter().map(|e| (e["name"].clone(), e["rank"].clone())).collect();
    assert_eq!(top, vec![(json!("cid"), json!(1)), (json!("Ann"), json!(2)), (json!("bee"), json!(2))]);
    assert!(out.get("minSeconds").is_none());
    let (_, out) = a.get_rankings(&Form::parse("stat=avgSpeed"), None, T);
    assert_eq!(out["minSeconds"], 1800);
    assert_eq!(out["top"][0]["value"], 36);
    assert_eq!(a.get_rankings(&Form::parse("stat=nope"), None, T).0, 400);
}

#[test]
fn names_sorted_as_js_does() {
    use std::cmp::Ordering::*;
    assert_eq!(locale_cmp("ann", "Bob"), Less);
    assert_eq!(locale_cmp("a", "A"), Less);
    assert_eq!(locale_cmp("é", "f"), Less);
    assert_eq!(locale_cmp("_x", "1"), Less);
    assert_eq!(locale_cmp("2025-01-02T00:00:00.000Z", "2025-01-01T00:00:00.000Z"), Greater);
}

#[test]
fn names_allowed() {
    assert!(NAME.is_match("Cara.é"));
    assert!(NAME.is_match("dan_42"));
    assert!(!NAME.is_match("ab"));
    assert!(!NAME.is_match("a b c"));
}

#[test]
fn rate_limits() {
    let mut l = Limiter::new(2, 1000.0);
    l.hit("x", 0.0);
    assert!(!l.over("x", 1.0));
    l.hit("x", 1.0);
    assert!(l.over("x", 2.0));
    assert!(!l.over("x", 1001.0));
}
