// What the team sets through the environment (accounts.js read the same variables, with the same defaults):
// RESERVED_IDS, REMOVED_ACCOUNTS, RENAMED_ACCOUNTS, CREATOR_IDS, VIP_IDS, UNLOCKS, NICKNAMES.
use indexmap::{IndexMap, IndexSet};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

use crate::js;

fn env(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}
fn items(list: &str) -> impl Iterator<Item = &str> {
    list.split(',').filter(|s| !s.is_empty())
}
// name.normalize('NFC').toLowerCase()
pub fn key_of(name: &str) -> String {
    name.nfc().collect::<String>().to_lowercase()
}
// a number as a key of the JS Maps and Sets (0 and -0 alike)
pub fn n(x: f64) -> u64 {
    (x + 0.0).to_bits()
}
fn pair(item: &str) -> (&str, Option<&str>) {
    let mut parts = item.split(':');
    (parts.next().unwrap_or(""), parts.next())
}

pub struct Config {
    pub reserved: IndexMap<String, f64>,
    pub removed: IndexSet<String>,
    pub renamed: IndexMap<String, String>,
    pub creators: HashSet<u64>,
    pub vip_ids: HashSet<u64>,
    pub vip_names: IndexSet<String>,
    pub unlocks: IndexMap<String, HashSet<u64>>,
    pub nicknames: HashMap<u64, String>,
}

impl Config {
    pub fn from_env() -> Config {
        let reserved = items(&env("RESERVED_IDS", "julio:7777,shyn:1,chlo:2"))
            .map(pair)
            .map(|(name, id)| (key_of(name), id.map_or(f64::NAN, js::str_to_number)))
            .collect();
        let removed = items(&env("REMOVED_ACCOUNTS", "chloooo")).map(key_of).collect();
        let renamed = items(&env("RENAMED_ACCOUNTS", "ffff:Dash"))
            .map(pair)
            .map(|(from, to)| (key_of(from), js::trim(to.unwrap_or("")).to_string()))
            .filter(|(_, to)| !to.is_empty())
            .collect();
        let creators = items(&env("CREATOR_IDS", "7777,1")).map(|x| n(js::str_to_number(x))).collect();
        let vip: Vec<String> = env("VIP_IDS", "2,3,befasel,teknah").split(',').map(|v| js::trim(v).to_string()).filter(|v| !v.is_empty()).collect();
        let digits = |v: &str| v.bytes().all(|b| b.is_ascii_digit());
        let vip_ids = vip.iter().filter(|v| digits(v)).map(|v| n(js::str_to_number(v))).collect();
        let vip_names = vip.iter().filter(|v| !digits(v)).map(|v| key_of(v)).collect();
        let unlocks = items(&env("UNLOCKS", "mp4_7a:7777+1,r26:7777+1+3"))
            .map(pair)
            .map(|(item, ids)| (item.to_string(), ids.unwrap_or("").split('+').filter(|s| !s.is_empty()).map(|x| n(js::str_to_number(x))).collect()))
            .collect();
        let nicknames = items(&env("NICKNAMES", "3:Dash"))
            .map(pair)
            .map(|(id, name)| (n(js::str_to_number(id)), js::slice(js::trim(name.unwrap_or("")), 32)))
            .filter(|(_, name)| !name.is_empty())
            .collect();
        Config { reserved, removed, renamed, creators, vip_ids, vip_names, unlocks, nicknames }
    }
    pub fn creator(&self, id: f64) -> bool {
        self.creators.contains(&n(id))
    }
    pub fn nickname(&self, id: f64) -> Option<&str> {
        self.nicknames.get(&n(id)).map(String::as_str)
    }
}

pub static CONFIG: LazyLock<Config> = LazyLock::new(Config::from_env);
