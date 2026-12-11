// The Marché (2.30): the players sell each other the garage items of the crates, for Goofy Coins.
//
// An item put on sale leaves its seller at once (a copy drawn again first, else the item itself, which the garage then
// locks): the server holds it until somebody buys it, its seller takes it back, or the listing runs out (it then goes
// back to its seller). A sale pays the seller the price less FEE % (those coins leave the game). Only the items a crate
// can give are traded: no commons, no icons, no rewards. Nothing is ever bought with real money.
//
// The listings and the sales are kept with each account (a.eco.market), saved with it:
//   { list: [{ id, item, price, created, expires, copy }], sold: [{ item, price, time }], bought: [{ item, price, time }] }
// Over all accounts, the sales of the last STATS_DAYS days give each item its average price and trend.
//
//   GET  /account/market                        -> { listings, stats, mine, rules, coins }
//   POST /account/market { action: 'list', item, price, days }
//   POST /account/market { action: 'buy', listing }
//   POST /account/market { action: 'cancel', listing }
use indexmap::IndexMap;
use rand::RngCore;
use serde_json::{Map, Value, json};

use crate::economy::Economy;
use crate::js::{self, Obj};

#[cfg(test)]
mod tests;

pub const FEE: f64 = 5.0; // % of the price, paid by the seller
const MIN_PRICE: f64 = 50.0;
const MAX_PRICE: f64 = 20000.0;
const MAX_LISTINGS: usize = 10; // per player at a time
const DAYS: [f64; 3] = [1.0, 3.0, 7.0]; // how long a listing may stay
const STATS_DAYS: usize = 30;
const KEEP_SALES: usize = 50;
const DAY: f64 = 24.0 * 3600.0 * 1000.0;

pub type Accounts = IndexMap<String, Value>;

// what the seller gets of a sale
pub fn net(price: f64) -> f64 {
    price - (price * FEE / 100.0).floor()
}

fn market_of<'a>(eco: &Economy, a: &'a mut Value, now: f64) -> &'a mut Map<String, Value> {
    let e = eco.eco(a, now);
    js::nullish_assign(e, "market", || json!({}));
    let m = js::obj(e.get_mut("market").unwrap());
    for k in ["list", "sold", "bought"] {
        js::nullish_assign(m, k, || json!([]));
    }
    m
}
// the listings of an account, without making anything
fn listings(a: &Value) -> &[Value] {
    js::get(a, "eco").and_then(|e| js::get(e, "market")).and_then(|m| js::get(m, "list")).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
// an item to an account: to its garage if it has not got it, else as a copy (Recycling)
fn receive(eco: &Economy, a: &mut Value, id: &str, now: f64) {
    if eco.owns(a, id, now) {
        let dups = js::obj(eco.eco(a, now).get_mut("dups").unwrap());
        let n = js::num_or_zero(dups.get(id)) + 1.0;
        dups.insert(id.into(), js::num(n));
    } else {
        js::arr(eco.eco(a, now), "inv").push(json!(id));
    }
}

// the listings run out: back to their sellers
pub fn sweep(eco: &Economy, accounts: &mut Accounts, now: f64, changed: &mut Vec<String>) {
    for (key, account) in accounts.iter_mut() {
        let list = listings(account).to_vec();
        if list.is_empty() {
            continue;
        }
        let left: Vec<Value> = list.iter().filter(|l| js::f64_of(js::get(l, "expires")) > now).cloned().collect();
        if left.len() == list.len() {
            continue;
        }
        for l in list.iter().filter(|l| js::f64_of(js::get(l, "expires")).partial_cmp(&now) != Some(std::cmp::Ordering::Greater)) {
            receive(eco, account, &js::to_string(js::get(l, "item")), now);
        }
        let m = js::get_mut(account, "eco").and_then(|e| js::get_mut(e, "market")).unwrap();
        js::obj(m).insert("list".into(), Value::Array(left));
        changed.push(key.clone());
    }
}

fn seller_of(a: &Value) -> Value {
    let p = js::get(a, "profile");
    let nick = p.and_then(|p| js::get(p, "nickname"));
    json!({
        "id": js::get(a, "id"),
        "name": if js::truthy(nick) { nick.cloned() } else { js::get(a, "name").cloned() },
        "countryCode": js::present(p.and_then(|p| js::get(p, "countryCode"))).cloned().unwrap_or(Value::Null),
    })
}
fn public_listing(eco: &Economy, l: &Value, a: &Value) -> Value {
    let item = js::to_string(js::get(l, "item"));
    Obj::new()
        .opt("id", js::get(l, "id").cloned())
        .opt("item", js::get(l, "item").cloned())
        .opt("rarity", eco.item(&item).map(|i| json!(i.rarity)))
        .opt("price", js::get(l, "price").cloned())
        .opt("created", js::get(l, "created").cloned())
        .opt("expires", js::get(l, "expires").cloned())
        .set("seller", seller_of(a))
        .done()
}

// each item's sales of the last STATS_DAYS days: average, count, trend (last week against the weeks before), and the
// average by day (oldest first) for the chart
fn stats(accounts: &Accounts, now: f64) -> Value {
    let since = now - STATS_DAYS as f64 * DAY;
    let mut by: IndexMap<String, Vec<(f64, f64)>> = IndexMap::new(); // item -> (time, price)
    for a in accounts.values() {
        let sold = js::get(a, "eco").and_then(|e| js::get(e, "market")).and_then(|m| js::get(m, "sold")).and_then(Value::as_array);
        for s in sold.into_iter().flatten() {
            let time = js::f64_of(js::get(s, "time"));
            if time < since {
                continue;
            }
            by.entry(js::to_string(js::get(s, "item"))).or_default().push((time, js::f64_of(js::get(s, "price"))));
        }
    }
    let avg = |list: &[&(f64, f64)]| -> Option<f64> {
        (!list.is_empty()).then(|| js::round(list.iter().map(|s| s.1).sum::<f64>() / list.len() as f64))
    };
    let mut out = Map::new();
    let week = now - 7.0 * DAY;
    for (id, sales) in &by {
        let all: Vec<&(f64, f64)> = sales.iter().collect();
        let recent = avg(&sales.iter().filter(|s| s.0 >= week).collect::<Vec<_>>());
        let before = avg(&sales.iter().filter(|s| s.0 < week).collect::<Vec<_>>());
        let days: Vec<Value> = (0..STATS_DAYS)
            .map(|i| avg(&sales.iter().filter(|s| ((s.0 - since) / DAY).floor() == i as f64).collect::<Vec<_>>()).map_or(Value::Null, js::num))
            .collect();
        let trend = match (recent, before) {
            (Some(r), Some(b)) if b != 0.0 => js::round((r - b) / b * 100.0),
            _ => 0.0,
        };
        out.insert(id.clone(), json!({ "avg": avg(&all).map(js::num), "count": sales.len(), "trend": js::num(trend), "days": days }));
    }
    Value::Object(out)
}

pub fn rules() -> Value {
    json!({ "fee": js::num(FEE), "minPrice": js::num(MIN_PRICE), "maxPrice": js::num(MAX_PRICE), "maxListings": MAX_LISTINGS, "days": DAYS.map(js::num) })
}

pub fn view(eco: &Economy, accounts: &mut Accounts, me: &str, now: f64, changed: &mut Vec<String>) -> (u16, Value) {
    sweep(eco, accounts, now, changed);
    let mut all = vec![];
    for (key, account) in accounts.iter() {
        if key != me {
            all.extend(listings(account).iter().map(|l| public_listing(eco, l, account)));
        }
    }
    all.sort_by(|x, y| js::f64_of(js::get(y, "created")).partial_cmp(&js::f64_of(js::get(x, "created"))).unwrap_or(std::cmp::Ordering::Equal));
    let stats = stats(accounts, now);
    let a = accounts.get_mut(me).unwrap();
    let m = market_of(eco, a, now).clone();
    let last20 = |k: &str| {
        let l = m.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
        Value::Array(l[l.len().saturating_sub(20)..].to_vec())
    };
    let mine_list: Vec<Value> = m.get("list").and_then(Value::as_array).into_iter().flatten().map(|l| public_listing(eco, l, a)).collect();
    let coins = eco.eco(a, now).get("coins").cloned().unwrap_or(Value::Null);
    let body = json!({
        "listings": all, "stats": stats,
        "mine": { "list": mine_list, "sold": last20("sold"), "bought": last20("bought") },
        "rules": rules(), "coins": coins,
    });
    (200, body)
}

// { ...extra, ...view(a)[1] }
fn with_view(eco: &Economy, accounts: &mut Accounts, me: &str, now: f64, changed: &mut Vec<String>, extra: Value) -> Value {
    let (_, v) = view(eco, accounts, me, now, changed);
    Obj::new().spread(&extra).spread(&v).done()
}

fn list(eco: &Economy, accounts: &mut Accounts, me: &str, body: &Value, now: f64, changed: &mut Vec<String>) -> (u16, Value) {
    let id = js::string_or_empty(js::get(body, "item"));
    let price = js::to_number(js::get(body, "price"));
    let days = js::to_number(js::get(body, "days"));
    let a = accounts.get_mut(me).unwrap();
    let count = market_of(eco, a, now).get("list").and_then(Value::as_array).map_or(0, Vec::len);
    if !eco.tradable(&id) {
        return (400, json!({ "error": "not tradable" }));
    }
    if !js::is_integer(price) || price < MIN_PRICE || price > MAX_PRICE {
        return (400, json!({ "error": "bad price" }));
    }
    if !DAYS.contains(&days) {
        return (400, json!({ "error": "bad duration" }));
    }
    if count >= MAX_LISTINGS {
        return (409, json!({ "error": "too many listings" }));
    }
    // a copy first (nothing changes on the car), else the item itself
    let e = eco.eco(a, now);
    let dups = js::obj(e.get_mut("dups").unwrap());
    let have = js::num_or_zero(dups.get(&id));
    let copy = if have > 0.0 {
        let left = js::f64_of(dups.get(&id)) - 1.0;
        if left == 0.0 || left.is_nan() {
            dups.shift_remove(&id);
        } else {
            dups.insert(id.clone(), js::num(left));
        }
        true
    } else if js::includes(e.get("inv"), &json!(id)) {
        js::arr(e, "inv").retain(|x| x.as_str() != Some(id.as_str()));
        false
    } else {
        return (403, json!({ "error": "not yours" }));
    };
    let mut bytes = [0u8; 6];
    rand::thread_rng().fill_bytes(&mut bytes);
    let l = json!({ "id": hex::encode(bytes), "item": id, "price": js::num(price), "created": js::num(now), "expires": js::num(now + days * DAY), "copy": copy });
    js::arr(market_of(eco, a, now), "list").push(l);
    changed.push(me.to_string());
    println!("market: #{} sells {id} for {} GC ({} d)", js::to_string(js::get(a, "id")), js::fmt_number(price), js::fmt_number(days));
    view(eco, accounts, me, now, changed)
}

// the account holding a listing, and the listing
fn find(accounts: &Accounts, listing: &str) -> Option<(String, Value)> {
    for (key, account) in accounts {
        if let Some(l) = listings(account).iter().find(|x| js::str_of(js::get(x, "id")) == Some(listing)) {
            return Some((key.clone(), l.clone()));
        }
    }
    None
}
fn remove_listing(eco: &Economy, a: &mut Value, l: &Value, now: f64) {
    let id = js::get(l, "id").cloned();
    js::arr(market_of(eco, a, now), "list").retain(|x| js::get(x, "id").cloned() != id);
}
fn push_kept(list: &mut Vec<Value>, v: Value) {
    list.push(v);
    if list.len() > KEEP_SALES {
        list.drain(..list.len() - KEEP_SALES);
    }
}

fn buy(eco: &Economy, accounts: &mut Accounts, me: &str, body: &Value, now: f64, changed: &mut Vec<String>) -> (u16, Value) {
    sweep(eco, accounts, now, changed);
    let Some((seller_key, l)) = find(accounts, &js::string_or_empty(js::get(body, "listing"))) else {
        return (404, with_view(eco, accounts, me, now, changed, json!({ "error": "gone" })));
    };
    if seller_key == me {
        return (409, json!({ "error": "your own" }));
    }
    let price = js::f64_of(js::get(&l, "price"));
    let item = js::to_string(js::get(&l, "item"));
    let a = accounts.get_mut(me).unwrap();
    let e = eco.eco(a, now);
    let coins = js::f64_of(e.get("coins"));
    if coins < price {
        return (402, with_view(eco, accounts, me, now, changed, json!({ "error": "not enough" })));
    }
    e.insert("coins".into(), js::num(coins - price));
    receive(eco, a, &item, now);
    let sale = json!({ "item": item, "price": js::num(price), "time": js::num(now) });
    push_kept(js::arr(market_of(eco, a, now), "bought"), sale.clone());
    let buyer_id = js::to_string(js::get(a, "id"));
    let seller = accounts.get_mut(&seller_key).unwrap();
    remove_listing(eco, seller, &l, now);
    eco.credit(seller, net(price), "sale", &[("item", json!(item)), ("price", js::num(price))], false, now);
    push_kept(js::arr(market_of(eco, seller, now), "sold"), sale);
    changed.push(me.to_string());
    changed.push(seller_key.clone());
    println!("market: #{buyer_id} bought {item} from #{} for {} GC", js::to_string(js::get(seller, "id")), js::fmt_number(price));
    let (_, out) = view(eco, accounts, me, now, changed);
    let bought = Obj::new().set("item", item.clone()).opt("rarity", eco.item(&item).map(|i| json!(i.rarity))).set("price", js::num(price)).done();
    (200, Obj::new().set("bought", bought).spread(&out).done())
}

fn cancel(eco: &Economy, accounts: &mut Accounts, me: &str, body: &Value, now: f64, changed: &mut Vec<String>) -> (u16, Value) {
    let a = accounts.get_mut(me).unwrap();
    let listing = js::string_or_empty(js::get(body, "listing"));
    let found = market_of(eco, a, now).get("list").and_then(Value::as_array).and_then(|l| l.iter().find(|x| js::str_of(js::get(x, "id")) == Some(listing.as_str())).cloned());
    let Some(l) = found else {
        return (404, with_view(eco, accounts, me, now, changed, json!({ "error": "gone" })));
    };
    remove_listing(eco, a, &l, now);
    receive(eco, a, &js::to_string(js::get(&l, "item")), now);
    changed.push(me.to_string());
    view(eco, accounts, me, now, changed)
}

pub fn post(eco: &Economy, accounts: &mut Accounts, me: &str, body: &Value, now: f64, changed: &mut Vec<String>) -> (u16, Value) {
    match js::get(body, "action").and_then(Value::as_str) {
        Some("list") => list(eco, accounts, me, body, now, changed),
        Some("buy") => buy(eco, accounts, me, body, now, changed),
        Some("cancel") => cancel(eco, accounts, me, body, now, changed),
        _ => (400, json!({ "error": "bad action" })),
    }
}
