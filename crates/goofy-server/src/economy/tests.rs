use super::*;

const T: f64 = 1_800_000_000_000.0; // 2027-01-15
const WEEK_TRACK: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const OFFICIAL: &str = "2222222222222222222222222222222222222222222222222222222222222222";

fn catalogue() -> Vec<Value> {
    let mut c = vec![json!({ "id": "pattern:0", "rarity": "common", "unlock": null, "reward": false })];
    for (i, r) in ["rare", "veryRare", "epic", "legendary", "mythic"].iter().enumerate() {
        for k in 0..3 {
            c.push(json!({ "id": format!("pattern:{}", 10 + i * 3 + k), "rarity": r, "unlock": null, "reward": false }));
        }
    }
    c.push(json!({ "id": "body:4", "rarity": "epic", "unlock": null, "reward": false }));
    c.push(json!({ "id": "rims:21", "rarity": "rare", "unlock": null, "reward": false }));
    c.push(json!({ "id": "pattern:35", "rarity": "icon", "unlock": "mp4_7a", "reward": false }));
    c
}
fn economy() -> Economy {
    Economy::new(&catalogue(), [OFFICIAL.to_string()].into(), Arc::new(Weekly::new(vec![WEEK_TRACK.to_string()])))
}
fn account(id: u32) -> Value {
    json!({ "name": format!("p{id}"), "id": id })
}
fn coins(e: &Economy, a: &mut Value) -> f64 {
    js::f64_of(e.eco(a, T).get("coins"))
}

#[test]
fn welcome_and_reset_once() {
    let e = economy();
    let mut a = json!({ "name": "x", "id": 3, "eco": { "coins": 7000, "inv": ["pattern:10"], "reset": "2.26" } });
    let eco = e.eco(&mut a, T);
    assert_eq!(eco["coins"], 5000);
    assert_eq!(eco["inv"], json!([])); // body:3 is not in this catalogue
    assert_eq!(eco["news"], json!([])); // no gain: nothing announced
    let mut b = account(9);
    e.eco(&mut b, T);
    assert_eq!(e.news(&mut b, T), vec![json!({ "coins": 5000, "reason": "gift", "time": T as i64 })]);
    e.credit(&mut b, 10.0, "x", &[], false, T);
    assert_eq!(coins(&e, &mut b), 5010.0);
}

#[test]
fn login_streak() {
    let e = economy();
    let mut a = account(1);
    e.news(&mut a, T);
    assert!(e.login(&mut a, T));
    assert!(!e.login(&mut a, T + 1000.0));
    for d in 1..8 {
        assert!(e.login(&mut a, T + d as f64 * DAY));
    }
    let gains: Vec<f64> = e.news(&mut a, T).iter().map(|n| js::f64_of(n.get("coins"))).collect();
    assert_eq!(gains, [20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 70.0, 70.0]);
    // a day missed: back to the first
    assert!(e.login(&mut a, T + 10.0 * DAY));
    assert_eq!(e.eco(&mut a, T + 10.0 * DAY)["login"]["streak"], 1);
}

#[test]
fn finishes_capped_and_paid_once() {
    let e = economy();
    let mut a = account(1);
    let base = coins(&e, &mut a);
    let (_, out) = e.finish(&mut a, &json!({ "trackId": OFFICIAL }), T);
    assert_eq!(out["gained"], 30); // 5 + 25 the first time on an official track
    let (_, out) = e.finish(&mut a, &json!({ "trackId": OFFICIAL }), T + 1000.0);
    assert_eq!(out["gained"], 0); // too soon
    let mut t = T;
    for _ in 0..30 {
        t += FINISH_EVERY;
        e.finish(&mut a, &json!({ "trackId": OFFICIAL }), t);
    }
    assert_eq!(coins(&e, &mut a) - base, 25.0 + CLIENT_CAP);
    // the Track of the Week: 150 and a crate, once a week
    let (_, out) = e.finish(&mut a, &json!({ "trackId": WEEK_TRACK }), t + FINISH_EVERY);
    assert_eq!(out["gained"], 150);
    assert_eq!(out["free"], 1);
    assert_eq!(out["weekDone"], true);
    let (_, out) = e.finish(&mut a, &json!({ "trackId": WEEK_TRACK }), t + 2.0 * FINISH_EVERY);
    assert_eq!(out["gained"], 0);
    assert_eq!(e.finish(&mut a, &json!({ "trackId": "x" }), t).0, 400);
}

#[test]
fn records_capped_a_day() {
    let e = economy();
    let mut a = account(1);
    e.news(&mut a, T);
    let paid = (0..8).filter(|_| e.record(&mut a, None, T)).count();
    assert_eq!(paid, 5);
    assert_eq!(e.news(&mut a, T)[0], json!({ "coins": 30, "reason": "record", "time": T as i64 }));
}

#[test]
fn tournaments_pay_by_place() {
    let e = economy();
    let paid: Vec<f64> = (0..5)
        .map(|i| {
            let mut a = account(1);
            e.news(&mut a, T);
            e.tournament(&mut a, i, &json!("Loop"), T);
            assert_eq!(e.eco(&mut a, T)["secret"], 1);
            js::f64_of(e.news(&mut a, T)[0].get("coins"))
        })
        .collect();
    assert_eq!(paid, [600.0, 300.0, 300.0, 100.0, 100.0]);
}

#[test]
fn race_pay() {
    // 4 cars, 200 s: x1.5; the winner beats 3
    assert_eq!(pay_of(1, 4.0, "race", false, 200.0, 0.0), js::round((20.0 + 45.0 + 30.0) * 1.5));
    assert_eq!(pay_of(4, 4.0, "race", false, 100.0, 0.0), 20.0);
    assert_eq!(pay_of(2, 2.0, "endurance", true, 10.0, 0.0), 60.0); // x2 x1.5
    assert_eq!(pay_of(2, 2.0, "race", false, 600.0, 12.0), 20.0); // x2, half
    assert_eq!(pay_of(2, 2.0, "race", false, 60.0, 30.0), 5.0); // a quarter
}

#[test]
fn races_paid_once_two_accounts_agree() {
    let mut e = economy();
    let mut accounts: IndexMap<String, Value> = IndexMap::new();
    let mut by_id = HashMap::new();
    for id in 1..=3 {
        accounts.insert(format!("k{id}"), account(id));
        by_id.insert(id as i64, format!("k{id}"));
    }
    let body = json!({ "uid": "0123456789abcdef", "kind": "race", "grid": 3, "seconds": 100, "standings": [2, 1, 3] });
    let (s, out, paid) = e.race("k1", &body, &mut accounts, &by_id, T);
    assert_eq!((s, out, paid.len()), (202, json!({ "counted": false, "reason": "waiting" }), 0));
    let (s, out, paid) = e.race("k2", &body, &mut accounts, &by_id, T);
    assert_eq!((s, out), (200, json!({ "counted": true, "gained": 80 })));
    assert_eq!(paid, ["k2", "k1", "k3"]);
    let (_, out, _) = e.race("k3", &body, &mut accounts, &by_id, T);
    assert_eq!(out, json!({ "counted": true }));
    assert_eq!(e.race("k1", &json!({ "uid": "0123456789abcdef", "kind": "race", "grid": 3, "seconds": 100, "standings": [2, 2] }), &mut accounts, &by_id, T).0, 400);
}

#[test]
fn crates_cost_and_pity() {
    let e = economy();
    let mut a = account(1);
    let before = coins(&e, &mut a);
    let (s, out) = e.chest(&mut a, &json!({ "type": "epic" }), T);
    assert_eq!(s, 200);
    assert_eq!(out["coins"], before - 1000.0);
    let items = out["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    // the floor: one of the three epic or better
    assert!(items.iter().any(|i| rank(i["rarity"].as_str().unwrap()) >= rank("epic")));
    // the regular crate: free, once an hour
    assert_eq!(e.chest(&mut a, &json!({ "type": "daily" }), T).0, 200);
    assert_eq!(e.chest(&mut a, &json!({ "type": "daily" }), T + 1000.0).0, 409);
    assert_eq!(e.chest(&mut a, &json!({ "type": "daily" }), T + DAILY_EVERY).0, 200);
    assert_eq!(e.chest(&mut a, &json!({ "type": "weekly" }), T).0, 402);
    // pity: never more than 9 cards in a row below epic
    let mut b = account(2);
    js::obj(e.eco(&mut b, T).get_mut("coins").unwrap());
    let mut since_epic = 0;
    for k in 0..300 {
        let (_, out) = e.chest(&mut b, &json!({ "type": "daily" }), T + k as f64 * DAILY_EVERY);
        for i in out["items"].as_array().unwrap() {
            if rank(i["rarity"].as_str().unwrap()) >= rank("epic") { since_epic = 0 } else { since_epic += 1 }
            assert!(since_epic < 10);
        }
    }
}

#[test]
fn draws_follow_the_odds() {
    // the regular crate's odds, with the pity kept away: the share of each rarity over many draws
    let e = economy();
    let mut counts: HashMap<&str, f64> = HashMap::new();
    let n = 60000;
    let eco = json!({ "pity": { "e": 0, "l": 0 } });
    for _ in 0..n {
        let r = e.roll_rarity(eco.as_object().unwrap(), None, &ODDS).unwrap();
        *counts.entry(r).or_default() += 1.0;
    }
    for (r, odds) in ODDS {
        let share = counts.get(r).copied().unwrap_or(0.0) / n as f64 * 100.0;
        assert!((share - odds).abs() < 1.0, "{r}: {share} % for {odds} %");
    }
    // a floor keeps the rarities at or above it, in proportion
    let r = e.roll_rarity(eco.as_object().unwrap(), Some("legendary"), &ODDS).unwrap();
    assert!(r == "legendary" || r == "mythic");
}

#[test]
fn bundle_and_scrap() {
    let e = economy();
    let mut a = account(1);
    let (s, out) = e.bundle(&mut a, &json!({ "bundle": "calibra" }), T);
    assert_eq!(s, 200);
    assert_eq!(out["items"], json!([{ "id": "body:4", "rarity": "epic", "duplicate": false }, { "id": "rims:21", "rarity": "rare", "duplicate": false }]));
    assert_eq!(out["coins"], 0);
    assert_eq!(e.bundle(&mut a, &json!({ "bundle": "calibra" }), T).0, 409);
    assert_eq!(e.scrap(&mut a, &json!({ "item": "pattern:10" }), T).0, 402);
    js::obj(e.eco(&mut a, T).get_mut("dups").unwrap()).insert("pattern:10".into(), json!(3));
    let (s, out) = e.scrap(&mut a, &json!({ "item": "pattern:10" }), T);
    assert_eq!(s, 200);
    assert_eq!(out["items"].as_array().unwrap().len(), 1);
    assert!(out["dups"].get("pattern:10").is_none() || out["dups"]["pattern:10"] != 3);
    assert_eq!(e.scrap(&mut a, &json!({ "item": "pattern:0" }), T).0, 400); // a common
}

#[test]
fn gifts_never_below_zero() {
    let e = economy();
    let mut a = account(1);
    e.gift(&mut a, -99999.0, T);
    assert_eq!(coins(&e, &mut a), 0.0);
    e.gift(&mut a, 12.0, T);
    assert_eq!(coins(&e, &mut a), 12.0);
}
