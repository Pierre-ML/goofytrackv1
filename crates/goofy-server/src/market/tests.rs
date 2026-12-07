use super::*;
use crate::weekly::Weekly;
use std::sync::Arc;

const T: f64 = 1_800_000_000_000.0;

fn economy() -> Economy {
    let catalogue = vec![
        json!({ "id": "pattern:0", "rarity": "common", "unlock": null, "reward": false }),
        json!({ "id": "pattern:3", "rarity": "rare", "unlock": null, "reward": false }),
        json!({ "id": "pattern:35", "rarity": "icon", "unlock": "mp4_7a", "reward": false }),
    ];
    Economy::new(&catalogue, Default::default(), Arc::new(Weekly::new(vec![])))
}
fn accounts(e: &Economy) -> Accounts {
    let mut all = Accounts::new();
    for (k, id) in [("seller", 1), ("buyer", 2)] {
        let mut a = json!({ "name": k, "id": id });
        e.eco(&mut a, T);
        all.insert(k.into(), a);
    }
    js::arr(e.eco(all.get_mut("seller").unwrap(), T), "inv").push(json!("pattern:3"));
    all
}
fn coins(e: &Economy, all: &mut Accounts, k: &str) -> f64 {
    js::f64_of(e.eco(all.get_mut(k).unwrap(), T).get("coins"))
}

#[test]
fn the_fee_is_five_percent() {
    assert_eq!(net(1000.0), 950.0);
    assert_eq!(net(777.0), 739.0); // floor(38.85) = 38
    assert_eq!(net(50.0), 48.0);
}

#[test]
fn a_sale_pays_the_seller_less_the_fee() {
    let e = economy();
    let mut all = accounts(&e);
    let mut changed = vec![];
    let (s, out) = post(&e, &mut all, "seller", &json!({ "action": "list", "item": "pattern:3", "price": 1000, "days": 3 }), T, &mut changed);
    assert_eq!(s, 200);
    let id = out["mine"]["list"][0]["id"].as_str().unwrap().to_string();
    assert_eq!(out["mine"]["list"][0]["seller"], json!({ "id": 1, "name": "seller", "countryCode": null }));
    // the item left its seller's garage
    assert!(!js::includes(e.eco(all.get_mut("seller").unwrap(), T).get("inv"), &json!("pattern:3")));
    // the buyer sees it, the seller does not
    let (_, v) = view(&e, &mut all, "buyer", T, &mut changed);
    assert_eq!(v["listings"].as_array().unwrap().len(), 1);
    assert_eq!(post(&e, &mut all, "seller", &json!({ "action": "buy", "listing": id }), T, &mut changed).0, 409);
    let (s, out) = post(&e, &mut all, "buyer", &json!({ "action": "buy", "listing": id }), T + 1.0, &mut changed);
    assert_eq!(s, 200);
    assert_eq!(out["bought"], json!({ "item": "pattern:3", "rarity": "rare", "price": 1000 }));
    assert_eq!(coins(&e, &mut all, "buyer"), 4000.0);
    assert_eq!(coins(&e, &mut all, "seller"), 5950.0);
    assert!(js::includes(e.eco(all.get_mut("buyer").unwrap(), T).get("inv"), &json!("pattern:3")));
    assert_eq!(out["stats"]["pattern:3"]["avg"], 1000);
    assert_eq!(post(&e, &mut all, "buyer", &json!({ "action": "buy", "listing": id }), T, &mut changed).0, 404);
}

#[test]
fn listings_checked_and_run_out() {
    let e = economy();
    let mut all = accounts(&e);
    let mut changed = vec![];
    let list = |item: &str, price: Value, days: Value| json!({ "action": "list", "item": item, "price": price, "days": days });
    assert_eq!(post(&e, &mut all, "seller", &list("pattern:0", json!(100), json!(1)), T, &mut changed).1["error"], "not tradable");
    assert_eq!(post(&e, &mut all, "seller", &list("pattern:35", json!(100), json!(1)), T, &mut changed).1["error"], "not tradable");
    assert_eq!(post(&e, &mut all, "seller", &list("pattern:3", json!(49), json!(1)), T, &mut changed).1["error"], "bad price");
    assert_eq!(post(&e, &mut all, "seller", &list("pattern:3", json!(100.5), json!(1)), T, &mut changed).1["error"], "bad price");
    assert_eq!(post(&e, &mut all, "seller", &list("pattern:3", json!(100), json!(2)), T, &mut changed).1["error"], "bad duration");
    assert_eq!(post(&e, &mut all, "buyer", &list("pattern:3", json!(100), json!(1)), T, &mut changed).1["error"], "not yours");
    assert_eq!(post(&e, &mut all, "seller", &list("pattern:3", json!("100"), json!("1")), T, &mut changed).0, 200);
    // a day later the listing is back with its seller
    let (_, v) = view(&e, &mut all, "buyer", T + DAY, &mut changed);
    assert_eq!(v["listings"], json!([]));
    assert!(js::includes(e.eco(all.get_mut("seller").unwrap(), T).get("inv"), &json!("pattern:3")));
}

#[test]
fn a_copy_sells_first_and_cancel_gives_back() {
    let e = economy();
    let mut all = accounts(&e);
    let mut changed = vec![];
    js::obj(e.eco(all.get_mut("seller").unwrap(), T).get_mut("dups").unwrap()).insert("pattern:3".into(), json!(1));
    let (_, out) = post(&e, &mut all, "seller", &json!({ "action": "list", "item": "pattern:3", "price": 60, "days": 1 }), T, &mut changed);
    let eco = e.eco(all.get_mut("seller").unwrap(), T);
    assert_eq!(eco["dups"], json!({}));
    assert!(js::includes(eco.get("inv"), &json!("pattern:3")));
    let id = out["mine"]["list"][0]["id"].clone();
    let (s, _) = post(&e, &mut all, "seller", &json!({ "action": "cancel", "listing": id }), T, &mut changed);
    assert_eq!(s, 200);
    // owned already: back as a copy
    assert_eq!(e.eco(all.get_mut("seller").unwrap(), T)["dups"], json!({ "pattern:3": 1 }));
}
