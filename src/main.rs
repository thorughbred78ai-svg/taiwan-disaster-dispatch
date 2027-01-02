//! Taiwan disaster unified dispatch and matching platform.
//! 台灣災害統一調度媒合平台（Rust axum，單一服務、前端內嵌）。
//! Creator: HHHuang. License: MIT.
//!
//! Unofficial community tool: it does NOT replace 119 / 110, local disaster
//! response centers, or any official dispatch channel. In an emergency call
//! 119 first.
//!
//! Privacy by design: contact details are optional, stored only in the local
//! JSON file, and the public API always returns them masked. The intended
//! operating principle is that raw contact details are revealed only to the
//! matched counterpart after a match is confirmed; this no-login local build
//! therefore never returns raw contacts over HTTP at all. Put authentication
//! and access control in front of it before any public deployment.

// Global allocator: mimalloc (feature `mimalloc`, on by default;
// build with --no-default-features to fall back to the system allocator).
#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
};

mod ai_feature;
mod dispatch_plan;
mod emergency_team;
mod response_chain;
mod ai_status;
#[allow(dead_code)]
mod pmtiles;
const INDEX: &str = include_str!("index.html");
const MAX_RECORDS: usize = 5000;
const MAX_BODY: usize = 256 * 1024;

// ---------------------------------------------------------------- counties
#[derive(Clone, Copy, Serialize)]
struct County {
    code: &'static str,
    zh: &'static str,
    en: &'static str,
    region: &'static str, // north | central | south | east | islands
    lat: f64,
    lng: f64,
}

/// Taiwan's 22 counties/cities with approximate administrative-centre
/// coordinates (built in, no geocoding service needed).
const COUNTIES: &[County] = &[
    County { code: "taipei", zh: "臺北市", en: "Taipei City", region: "north", lat: 25.0375, lng: 121.5637 },
    County { code: "new-taipei", zh: "新北市", en: "New Taipei City", region: "north", lat: 25.0169, lng: 121.4628 },
    County { code: "keelung", zh: "基隆市", en: "Keelung City", region: "north", lat: 25.1276, lng: 121.7392 },
    County { code: "taoyuan", zh: "桃園市", en: "Taoyuan City", region: "north", lat: 24.9936, lng: 121.3010 },
    County { code: "hsinchu-city", zh: "新竹市", en: "Hsinchu City", region: "north", lat: 24.8039, lng: 120.9647 },
    County { code: "hsinchu-county", zh: "新竹縣", en: "Hsinchu County", region: "north", lat: 24.8387, lng: 121.0177 },
    County { code: "yilan", zh: "宜蘭縣", en: "Yilan County", region: "north", lat: 24.7021, lng: 121.7378 },
    County { code: "miaoli", zh: "苗栗縣", en: "Miaoli County", region: "central", lat: 24.5602, lng: 120.8214 },
    County { code: "taichung", zh: "臺中市", en: "Taichung City", region: "central", lat: 24.1372, lng: 120.6869 },
    County { code: "changhua", zh: "彰化縣", en: "Changhua County", region: "central", lat: 24.0518, lng: 120.5161 },
    County { code: "nantou", zh: "南投縣", en: "Nantou County", region: "central", lat: 23.9609, lng: 120.9719 },
    County { code: "yunlin", zh: "雲林縣", en: "Yunlin County", region: "central", lat: 23.7092, lng: 120.4313 },
    County { code: "chiayi-city", zh: "嘉義市", en: "Chiayi City", region: "south", lat: 23.4801, lng: 120.4491 },
    County { code: "chiayi-county", zh: "嘉義縣", en: "Chiayi County", region: "south", lat: 23.4518, lng: 120.2555 },
    County { code: "tainan", zh: "臺南市", en: "Tainan City", region: "south", lat: 22.9999, lng: 120.2269 },
    County { code: "kaohsiung", zh: "高雄市", en: "Kaohsiung City", region: "south", lat: 22.6203, lng: 120.3120 },
    County { code: "pingtung", zh: "屏東縣", en: "Pingtung County", region: "south", lat: 22.5519, lng: 120.5487 },
    County { code: "hualien", zh: "花蓮縣", en: "Hualien County", region: "east", lat: 23.9872, lng: 121.6016 },
    County { code: "taitung", zh: "臺東縣", en: "Taitung County", region: "east", lat: 22.7583, lng: 121.1444 },
    County { code: "penghu", zh: "澎湖縣", en: "Penghu County", region: "islands", lat: 23.5711, lng: 119.5793 },
    County { code: "kinmen", zh: "金門縣", en: "Kinmen County", region: "islands", lat: 24.4493, lng: 118.3767 },
    County { code: "lienchiang", zh: "連江縣", en: "Lienchiang County", region: "islands", lat: 26.1605, lng: 119.9517 },
];

fn county(code: &str) -> Option<&'static County> {
    COUNTIES.iter().find(|c| c.code == code)
}

const CATEGORIES: &[&str] = &["manpower", "goods", "equipment"];
const URGENCIES: &[&str] = &["critical", "high", "medium", "low"];
const PROVIDER_TYPES: &[&str] = &["central", "local", "ngo", "public"];

// ------------------------------------------------------------------- model
#[derive(Clone, Serialize, Deserialize)]
struct Demand {
    id: String,
    county: String,
    township: String,
    area: String,
    category: String, // manpower | goods | equipment
    item: String,
    quantity: f64,
    fulfilled: f64,
    unit: String,
    urgency: String, // critical | high | medium | low
    status: String,  // pending | matched | delivering | completed | cancelled
    contact_name: String,
    contact: String, // raw, local file only; API returns masked
    note: String,
    demo: bool,
    created_at: u64,
    updated_at: u64,
}

#[derive(Clone, Serialize, Deserialize)]
struct Supply {
    id: String,
    provider_type: String, // central | local | ngo | public
    provider_name: String,
    county: String,
    township: String,
    category: String,
    item: String,
    quantity: f64,
    available: f64,
    unit: String,
    eta_hours: Option<f64>,
    eta_note: String,
    status: String, // active | exhausted | cancelled
    contact_name: String,
    contact: String,
    note: String,
    demo: bool,
    created_at: u64,
    updated_at: u64,
}

#[derive(Clone, Serialize, Deserialize)]
struct MatchRec {
    id: String,
    demand_id: String,
    supply_id: String,
    quantity: f64,
    unit: String,
    status: String, // matched | delivering | completed | cancelled
    note: String,
    demo: bool,
    created_at: u64,
    updated_at: u64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Store {
    demands: Vec<Demand>,
    supplies: Vec<Supply>,
    matches: Vec<MatchRec>,
    seq: u64,
}

// ------------------------------------------------------------- persistence
fn data_file() -> PathBuf {
    // Fixed filename inside the data directory: no user-controlled path
    // segment ever reaches the filesystem (path-traversal safe).
    let dir = std::env::var("DISPATCH_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data"));
    dir.join("state.json")
}

fn load_store() -> Store {
    let p = data_file();
    match std::fs::read(&p) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            eprintln!("warning: {} is not valid JSON ({e}); starting empty", p.display());
            Store::default()
        }),
        Err(_) => {
            // First run: seed clearly-labelled synthetic demo data.
            let mut s = Store::default();
            seed_demo(&mut s);
            if let Err(e) = save_store(&s) {
                eprintln!("warning: cannot persist demo seed: {e}");
            }
            s
        }
    }
}

/// Atomic write: write to a temp file in the same directory, fsync, rename.
fn save_store(s: &Store) -> std::io::Result<()> {
    let p = data_file();
    let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&dir)?;
    let tmp = dir.join(".state.json.tmp");
    let bytes = serde_json::to_vec_pretty(s).unwrap_or_default();
    {
        use std::io::Write;
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, &p)
}

type Shared = Arc<Mutex<Store>>;

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn next_id(s: &mut Store, prefix: &str) -> String {
    s.seq += 1;
    format!("{prefix}-{:06}", s.seq)
}

// ----------------------------------------------------------------- masking
/// Mask a contact string for public display.
/// Email: `a***@example.org`; phone-like: keep last 3 digits; else first
/// character + `***`. Empty stays empty.
fn mask_contact(raw: &str) -> String {
    let v = raw.trim();
    if v.is_empty() {
        return String::new();
    }
    if let Some((user, domain)) = v.split_once('@') {
        let first = user.chars().next().unwrap_or('*');
        return format!("{first}***@{domain}");
    }
    let digits: String = v.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 7 {
        let tail = &digits[digits.len() - 3..];
        return format!("**** ***{tail}");
    }
    let first = v.chars().next().unwrap_or('*');
    format!("{first}***")
}

fn demand_public(d: &Demand) -> Value {
    let c = county(&d.county);
    json!({
        "id": d.id, "county": d.county,
        "county_zh": c.map(|x| x.zh).unwrap_or(""),
        "county_en": c.map(|x| x.en).unwrap_or(""),
        "region": c.map(|x| x.region).unwrap_or(""),
        "lat": c.map(|x| x.lat), "lng": c.map(|x| x.lng),
        "township": d.township, "area": d.area, "category": d.category,
        "item": d.item, "quantity": d.quantity, "fulfilled": d.fulfilled,
        "remaining": (d.quantity - d.fulfilled).max(0.0),
        "unit": d.unit, "urgency": d.urgency, "status": d.status,
        "contact_name": d.contact_name, "contact_masked": mask_contact(&d.contact),
        "note": d.note, "demo": d.demo,
        "created_at": d.created_at, "updated_at": d.updated_at,
    })
}

fn supply_public(s: &Supply) -> Value {
    let c = county(&s.county);
    json!({
        "id": s.id, "provider_type": s.provider_type, "provider_name": s.provider_name,
        "county": s.county,
        "county_zh": c.map(|x| x.zh).unwrap_or(""),
        "county_en": c.map(|x| x.en).unwrap_or(""),
        "region": c.map(|x| x.region).unwrap_or(""),
        "lat": c.map(|x| x.lat), "lng": c.map(|x| x.lng),
        "township": s.township, "category": s.category, "item": s.item,
        "quantity": s.quantity, "available": s.available, "unit": s.unit,
        "eta_hours": s.eta_hours, "eta_note": s.eta_note, "status": s.status,
        "contact_name": s.contact_name, "contact_masked": mask_contact(&s.contact),
        "note": s.note, "demo": s.demo,
        "created_at": s.created_at, "updated_at": s.updated_at,
    })
}

fn match_public(m: &MatchRec) -> Value {
    json!({
        "id": m.id, "demand_id": m.demand_id, "supply_id": m.supply_id,
        "quantity": m.quantity, "unit": m.unit, "status": m.status,
        "note": m.note, "demo": m.demo,
        "created_at": m.created_at, "updated_at": m.updated_at,
    })
}

// --------------------------------------------------------------- validation
fn clean(v: &str, max_chars: usize, field: &str) -> Result<String, String> {
    let t = v.trim();
    if t.chars().count() > max_chars {
        return Err(format!("{field} is too long (max {max_chars} chars)"));
    }
    Ok(t.to_string())
}

fn required(v: &str, max_chars: usize, field: &str) -> Result<String, String> {
    let t = clean(v, max_chars, field)?;
    if t.is_empty() {
        return Err(format!("{field} is required"));
    }
    Ok(t)
}

fn valid_quantity(q: f64) -> Result<f64, String> {
    if !q.is_finite() || q <= 0.0 || q > 1_000_000.0 {
        return Err("quantity must be in (0, 1000000]".into());
    }
    Ok(q)
}

fn err(code: StatusCode, msg: impl Into<String>) -> Response {
    (code, Json(json!({ "error": msg.into() }))).into_response()
}
fn bad(msg: impl Into<String>) -> Response {
    err(StatusCode::BAD_REQUEST, msg)
}
fn not_found(what: &str) -> Response {
    err(StatusCode::NOT_FOUND, format!("{what} not found"))
}

// ------------------------------------------------------------ demo seeding
/// Synthetic demo scenario inspired by the Hualien Guangfu / Matai'an
/// flooding response. All names, quantities and contacts are invented and
/// every record is flagged `demo: true`.
fn seed_demo(s: &mut Store) {
    let now = now_secs();
    let demands = [
        // county, township, area, category, item, qty, unit, urgency, note
        ("hualien", "光復鄉", "大馬村一帶（示範）", "manpower", "清淤志工", 200.0, "人", "critical", "示範資料：協助住戶清理淤泥，需自備雨鞋手套"),
        ("hualien", "光復鄉", "光復車站前進指揮所（示範）", "goods", "飲用水 600ml", 5000.0, "瓶", "critical", "示範資料：供受災戶與志工飲用"),
        ("hualien", "光復鄉", "大同村（示範）", "equipment", "小型挖土機", 6.0, "台", "high", "示範資料：巷道清淤，需操作手"),
        ("hualien", "鳳林鎮", "收容所（示範）", "goods", "毛毯", 300.0, "件", "high", "示範資料：夜間保暖"),
        ("hualien", "光復鄉", "佛祖街一帶（示範）", "manpower", "醫療志工（護理）", 12.0, "人", "medium", "示範資料：傷口照護與衛教"),
        ("taitung", "池上鄉", "備援集結點（示範）", "goods", "沙包", 1000.0, "包", "medium", "示範資料：低窪地區預置"),
    ];
    for (county_code, township, area, category, item, qty, unit, urgency, note) in demands {
        let id = next_id(s, "d");
        s.demands.push(Demand {
            id,
            county: county_code.into(),
            township: township.into(),
            area: area.into(),
            category: category.into(),
            item: item.into(),
            quantity: qty,
            fulfilled: 0.0,
            unit: unit.into(),
            urgency: urgency.into(),
            status: "pending".into(),
            contact_name: "示範聯絡窗口".into(),
            contact: "demo@example.org".into(),
            note: note.into(),
            demo: true,
            created_at: now,
            updated_at: now,
        });
    }
    let supplies = [
        // provider_type, provider_name, county, township, category, item, qty, unit, eta_hours, note
        ("central", "中央機關支援隊（示範）", "taipei", "", "equipment", "小型挖土機", 4.0, "台", Some(10.0), "示範資料：含操作手與油料"),
        ("local", "鄰近縣市政府（示範）", "taitung", "臺東市", "goods", "飲用水 600ml", 3000.0, "瓶", Some(4.0), "示範資料：貨車直送"),
        ("ngo", "民間救災團體（示範）", "hualien", "花蓮市", "manpower", "清淤志工", 80.0, "人", Some(2.0), "示範資料：已投保志工保險"),
        ("public", "民眾自發登記（示範）", "hualien", "吉安鄉", "goods", "毛毯", 120.0, "件", Some(3.0), "示範資料：全新未拆封"),
        ("ngo", "醫療志工團（示範）", "taichung", "", "manpower", "醫療志工（護理）", 8.0, "人", Some(8.0), "示範資料：具護理師證書"),
        ("local", "鄉鎮公所備援（示範）", "taitung", "關山鎮", "goods", "沙包", 600.0, "包", Some(2.0), "示範資料：可自載運送"),
    ];
    for (ptype, pname, county_code, township, category, item, qty, unit, eta, note) in supplies {
        let id = next_id(s, "s");
        s.supplies.push(Supply {
            id,
            provider_type: ptype.into(),
            provider_name: pname.into(),
            county: county_code.into(),
            township: township.into(),
            category: category.into(),
            item: item.into(),
            quantity: qty,
            available: qty,
            unit: unit.into(),
            eta_hours: eta,
            eta_note: String::new(),
            status: "active".into(),
            contact_name: "示範聯絡窗口".into(),
            contact: "0900-000-000".into(),
            note: note.into(),
            demo: true,
            created_at: now,
            updated_at: now,
        });
    }
}

// ---------------------------------------------------------- matching logic
fn item_similarity(a: &str, b: &str) -> f64 {
    let (a, b) = (a.trim().to_lowercase(), b.trim().to_lowercase());
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    if a == b {
        return 1.0;
    }
    if a.contains(&b) || b.contains(&a) {
        return 0.8;
    }
    // Character bigram overlap (works for Chinese item names too).
    let grams = |s: &str| -> Vec<String> {
        let ch: Vec<char> = s.chars().collect();
        if ch.len() < 2 {
            return vec![s.to_string()];
        }
        ch.windows(2).map(|w| w.iter().collect()).collect()
    };
    let (ga, gb) = (grams(&a), grams(&b));
    let hit = ga.iter().filter(|g| gb.contains(g)).count();
    if hit == 0 {
        0.0
    } else {
        (hit as f64 / ga.len().max(gb.len()) as f64) * 0.7
    }
}

/// Suggestion score 0..=100 for pairing a supply with a demand.
/// Category must match (caller filters); item similarity, same county /
/// same region, quantity coverage and ETA contribute.
fn match_score(d: &Demand, s: &Supply) -> f64 {
    let mut score = item_similarity(&d.item, &s.item) * 50.0;
    let (dc, sc) = (county(&d.county), county(&s.county));
    if d.county == s.county {
        score += 25.0;
    } else if let (Some(a), Some(b)) = (dc, sc) {
        if a.region == b.region {
            score += 12.0;
        }
    }
    let remaining = (d.quantity - d.fulfilled).max(0.0);
    if remaining > 0.0 {
        score += (s.available.min(remaining) / remaining) * 15.0;
    }
    match s.eta_hours {
        Some(h) if h <= 4.0 => score += 10.0,
        Some(h) if h <= 12.0 => score += 6.0,
        Some(h) if h <= 24.0 => score += 3.0,
        Some(_) => {}
        None => score += 2.0,
    }
    (score * 10.0).round() / 10.0
}

/// Recompute a demand's status from its matches (unless cancelled).
fn refresh_demand_status(store: &mut Store, demand_id: &str) {
    let active: Vec<&MatchRec> = store
        .matches
        .iter()
        .filter(|m| m.demand_id == demand_id && m.status != "cancelled")
        .collect();
    let any_delivering = active.iter().any(|m| m.status == "delivering");
    let all_completed = !active.is_empty() && active.iter().all(|m| m.status == "completed");
    if let Some(d) = store.demands.iter_mut().find(|d| d.id == demand_id) {
        if d.status == "cancelled" {
            return;
        }
        d.status = if all_completed && d.fulfilled >= d.quantity {
            "completed".into()
        } else if any_delivering {
            "delivering".into()
        } else if d.fulfilled > 0.0 {
            "matched".into()
        } else {
            "pending".into()
        };
        d.updated_at = now_secs();
    }
}

fn refresh_supply_status(store: &mut Store, supply_id: &str) {
    if let Some(s) = store.supplies.iter_mut().find(|s| s.id == supply_id) {
        if s.status != "cancelled" {
            s.status = if s.available > 0.0 { "active".into() } else { "exhausted".into() };
        }
        s.updated_at = now_secs();
    }
}

/// Cancel one match, returning its quantity to both sides.
fn cancel_match(store: &mut Store, match_id: &str) -> Result<(), String> {
    let m = store
        .matches
        .iter()
        .find(|m| m.id == match_id)
        .cloned()
        .ok_or_else(|| "match not found".to_string())?;
    if m.status == "cancelled" {
        return Err("match is already cancelled".into());
    }
    if m.status == "completed" {
        return Err("a completed match cannot be cancelled".into());
    }
    if let Some(d) = store.demands.iter_mut().find(|d| d.id == m.demand_id) {
        d.fulfilled = (d.fulfilled - m.quantity).max(0.0);
    }
    if let Some(s) = store.supplies.iter_mut().find(|s| s.id == m.supply_id) {
        s.available = (s.available + m.quantity).min(s.quantity);
    }
    if let Some(mm) = store.matches.iter_mut().find(|x| x.id == match_id) {
        mm.status = "cancelled".into();
        mm.updated_at = now_secs();
    }
    refresh_demand_status(store, &m.demand_id);
    refresh_supply_status(store, &m.supply_id);
    Ok(())
}

fn create_match(store: &mut Store, demand_id: &str, supply_id: &str, qty: f64, note: &str) -> Result<MatchRec, String> {
    valid_quantity(qty)?;
    let d = store.demands.iter().find(|d| d.id == demand_id).cloned()
        .ok_or_else(|| "demand not found".to_string())?;
    let s = store.supplies.iter().find(|s| s.id == supply_id).cloned()
        .ok_or_else(|| "supply not found".to_string())?;
    if d.status == "cancelled" || d.status == "completed" {
        return Err(format!("demand is {}", d.status));
    }
    if s.status == "cancelled" {
        return Err("supply is cancelled".into());
    }
    if d.category != s.category {
        return Err("category mismatch: demand and supply categories must match".into());
    }
    let remaining = d.quantity - d.fulfilled;
    if qty > remaining {
        return Err(format!("quantity exceeds demand remaining ({remaining})"));
    }
    if qty > s.available {
        return Err(format!("quantity exceeds supply available ({})", s.available));
    }
    if store.matches.len() >= MAX_RECORDS {
        return Err("match record limit reached".into());
    }
    let now = now_secs();
    let id = next_id(store, "m");
    let rec = MatchRec {
        id,
        demand_id: demand_id.into(),
        supply_id: supply_id.into(),
        quantity: qty,
        unit: d.unit.clone(),
        status: "matched".into(),
        note: note.into(),
        demo: d.demo && s.demo,
        created_at: now,
        updated_at: now,
    };
    if let Some(dd) = store.demands.iter_mut().find(|x| x.id == demand_id) {
        dd.fulfilled += qty;
    }
    if let Some(ss) = store.supplies.iter_mut().find(|x| x.id == supply_id) {
        ss.available -= qty;
    }
    store.matches.push(rec.clone());
    refresh_demand_status(store, demand_id);
    refresh_supply_status(store, supply_id);
    Ok(rec)
}

// ------------------------------------------------------------------- stats
fn compute_stats(store: &Store) -> Value {
    let open: Vec<&Demand> = store
        .demands
        .iter()
        .filter(|d| d.status != "cancelled" && d.status != "completed")
        .collect();
    let active_supplies: Vec<&Supply> =
        store.supplies.iter().filter(|s| s.status != "cancelled").collect();

    let mut by_county: BTreeMap<String, Value> = BTreeMap::new();
    for c in COUNTIES {
        let ds: Vec<&&Demand> = open.iter().filter(|d| d.county == c.code).collect();
        let ss: Vec<&&Supply> = active_supplies.iter().filter(|s| s.county == c.code).collect();
        if ds.is_empty() && ss.is_empty() {
            continue;
        }
        let needed: f64 = ds.iter().map(|d| d.quantity).sum();
        let fulfilled: f64 = ds.iter().map(|d| d.fulfilled).sum();
        let available: f64 = ss.iter().map(|s| s.available).sum();
        by_county.insert(c.code.into(), json!({
            "county": c.code, "county_zh": c.zh, "county_en": c.en, "region": c.region,
            "lat": c.lat, "lng": c.lng,
            "open_demands": ds.len(), "needed": needed, "fulfilled": fulfilled,
            "gap": (needed - fulfilled).max(0.0),
            "supplies": ss.len(), "supply_available": available,
        }));
    }

    let mut by_category: BTreeMap<String, Value> = BTreeMap::new();
    for cat in CATEGORIES {
        let ds: Vec<&&Demand> = open.iter().filter(|d| &d.category == cat).collect();
        let ss: Vec<&&Supply> = active_supplies.iter().filter(|s| &s.category == cat).collect();
        let needed: f64 = ds.iter().map(|d| d.quantity).sum();
        let fulfilled: f64 = ds.iter().map(|d| d.fulfilled).sum();
        let available: f64 = ss.iter().map(|s| s.available).sum();
        by_category.insert(cat.to_string(), json!({
            "category": cat, "open_demands": ds.len(), "needed": needed,
            "fulfilled": fulfilled, "gap": (needed - fulfilled).max(0.0),
            "supplies": ss.len(), "supply_available": available,
            "net_gap_after_supply": ((needed - fulfilled) - available).max(0.0),
        }));
    }

    let count_status = |status: &str| store.demands.iter().filter(|d| d.status == status).count();
    let count_urgency = |u: &str| open.iter().filter(|d| d.urgency == u).count();
    let needed: f64 = open.iter().map(|d| d.quantity).sum();
    let fulfilled: f64 = open.iter().map(|d| d.fulfilled).sum();

    json!({
        "totals": {
            "demands": store.demands.len(),
            "open_demands": open.len(),
            "supplies": store.supplies.len(),
            "active_supplies": active_supplies.iter().filter(|s| s.available > 0.0).count(),
            "matches": store.matches.iter().filter(|m| m.status != "cancelled").count(),
            "needed": needed, "fulfilled": fulfilled,
            "gap": (needed - fulfilled).max(0.0),
            "fulfilment_rate": if needed > 0.0 { fulfilled / needed } else { 0.0 },
        },
        "demand_status": {
            "pending": count_status("pending"), "matched": count_status("matched"),
            "delivering": count_status("delivering"), "completed": count_status("completed"),
            "cancelled": count_status("cancelled"),
        },
        "open_by_urgency": {
            "critical": count_urgency("critical"), "high": count_urgency("high"),
            "medium": count_urgency("medium"), "low": count_urgency("low"),
        },
        "by_county": by_county.values().collect::<Vec<_>>(),
        "by_category": by_category.values().collect::<Vec<_>>(),
        "note": "Quantities use each record's own unit; cross-unit totals are indicative only.",
    })
}

// ---------------------------------------------------------------- handlers
async fn health(State(st): State<Shared>) -> impl IntoResponse {
    let s = st.lock().unwrap();
    Json(json!({
        "status": "ok", "service": "taiwan-disaster-dispatch",
        "version": env!("CARGO_PKG_VERSION"),
        "demands": s.demands.len(), "supplies": s.supplies.len(), "matches": s.matches.len(),
    }))
}

async fn api_counties() -> impl IntoResponse {
    Json(json!({ "counties": COUNTIES }))
}

async fn list_demands(State(st): State<Shared>) -> impl IntoResponse {
    let s = st.lock().unwrap();
    let mut items: Vec<Value> = s.demands.iter().map(demand_public).collect();
    items.reverse();
    Json(json!({ "demands": items }))
}

async fn list_supplies(State(st): State<Shared>) -> impl IntoResponse {
    let s = st.lock().unwrap();
    let mut items: Vec<Value> = s.supplies.iter().map(supply_public).collect();
    items.reverse();
    Json(json!({ "supplies": items }))
}

async fn list_matches(State(st): State<Shared>) -> impl IntoResponse {
    let s = st.lock().unwrap();
    let mut items: Vec<Value> = s.matches.iter().map(match_public).collect();
    items.reverse();
    Json(json!({ "matches": items }))
}

#[derive(Deserialize)]
struct DemandReq {
    county: String,
    #[serde(default)]
    township: String,
    #[serde(default)]
    area: String,
    category: String,
    item: String,
    quantity: f64,
    unit: String,
    #[serde(default = "default_urgency")]
    urgency: String,
    #[serde(default)]
    contact_name: String,
    #[serde(default)]
    contact: String,
    #[serde(default)]
    note: String,
}
fn default_urgency() -> String {
    "medium".into()
}

async fn create_demand(State(st): State<Shared>, Json(req): Json<DemandReq>) -> Response {
    let built = (|| -> Result<Demand, String> {
        if county(&req.county).is_none() {
            return Err("unknown county code".into());
        }
        if !CATEGORIES.contains(&req.category.as_str()) {
            return Err("category must be manpower|goods|equipment".into());
        }
        if !URGENCIES.contains(&req.urgency.as_str()) {
            return Err("urgency must be critical|high|medium|low".into());
        }
        let now = now_secs();
        Ok(Demand {
            id: String::new(),
            county: req.county.clone(),
            township: clean(&req.township, 50, "township")?,
            area: clean(&req.area, 100, "area")?,
            category: req.category.clone(),
            item: required(&req.item, 100, "item")?,
            quantity: valid_quantity(req.quantity)?,
            fulfilled: 0.0,
            unit: required(&req.unit, 20, "unit")?,
            urgency: req.urgency.clone(),
            status: "pending".into(),
            contact_name: clean(&req.contact_name, 50, "contact_name")?,
            contact: clean(&req.contact, 100, "contact")?,
            note: clean(&req.note, 500, "note")?,
            demo: false,
            created_at: now,
            updated_at: now,
        })
    })();
    let mut d = match built {
        Ok(d) => d,
        Err(m) => return bad(m),
    };
    let mut s = st.lock().unwrap();
    if s.demands.len() >= MAX_RECORDS {
        return bad("demand record limit reached");
    }
    d.id = next_id(&mut s, "d");
    s.demands.push(d.clone());
    if let Err(e) = save_store(&s) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    (StatusCode::CREATED, Json(demand_public(&d))).into_response()
}

#[derive(Deserialize)]
struct SupplyReq {
    provider_type: String,
    provider_name: String,
    county: String,
    #[serde(default)]
    township: String,
    category: String,
    item: String,
    quantity: f64,
    unit: String,
    #[serde(default)]
    eta_hours: Option<f64>,
    #[serde(default)]
    eta_note: String,
    #[serde(default)]
    contact_name: String,
    #[serde(default)]
    contact: String,
    #[serde(default)]
    note: String,
}

async fn create_supply(State(st): State<Shared>, Json(req): Json<SupplyReq>) -> Response {
    let built = (|| -> Result<Supply, String> {
        if !PROVIDER_TYPES.contains(&req.provider_type.as_str()) {
            return Err("provider_type must be central|local|ngo|public".into());
        }
        if county(&req.county).is_none() {
            return Err("unknown county code".into());
        }
        if !CATEGORIES.contains(&req.category.as_str()) {
            return Err("category must be manpower|goods|equipment".into());
        }
        if let Some(h) = req.eta_hours {
            if !h.is_finite() || h < 0.0 || h > 24.0 * 30.0 {
                return Err("eta_hours must be in [0, 720]".into());
            }
        }
        let now = now_secs();
        let qty = valid_quantity(req.quantity)?;
        Ok(Supply {
            id: String::new(),
            provider_type: req.provider_type.clone(),
            provider_name: required(&req.provider_name, 100, "provider_name")?,
            county: req.county.clone(),
            township: clean(&req.township, 50, "township")?,
            category: req.category.clone(),
            item: required(&req.item, 100, "item")?,
            quantity: qty,
            available: qty,
            unit: required(&req.unit, 20, "unit")?,
            eta_hours: req.eta_hours,
            eta_note: clean(&req.eta_note, 100, "eta_note")?,
            status: "active".into(),
            contact_name: clean(&req.contact_name, 50, "contact_name")?,
            contact: clean(&req.contact, 100, "contact")?,
            note: clean(&req.note, 500, "note")?,
            demo: false,
            created_at: now,
            updated_at: now,
        })
    })();
    let mut sup = match built {
        Ok(v) => v,
        Err(m) => return bad(m),
    };
    let mut s = st.lock().unwrap();
    if s.supplies.len() >= MAX_RECORDS {
        return bad("supply record limit reached");
    }
    sup.id = next_id(&mut s, "s");
    s.supplies.push(sup.clone());
    if let Err(e) = save_store(&s) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    (StatusCode::CREATED, Json(supply_public(&sup))).into_response()
}

#[derive(Deserialize)]
struct StatusReq {
    status: String,
}

async fn demand_status(State(st): State<Shared>, Path(id): Path<String>, Json(req): Json<StatusReq>) -> Response {
    let mut s = st.lock().unwrap();
    if !s.demands.iter().any(|d| d.id == id) {
        return not_found("demand");
    }
    match req.status.as_str() {
        "cancelled" => {
            // Release every live match first so supply quantities return.
            let live: Vec<String> = s
                .matches
                .iter()
                .filter(|m| m.demand_id == id && (m.status == "matched" || m.status == "delivering"))
                .map(|m| m.id.clone())
                .collect();
            for mid in live {
                if let Err(m) = cancel_match(&mut s, &mid) {
                    return bad(m);
                }
            }
            if let Some(d) = s.demands.iter_mut().find(|d| d.id == id) {
                d.status = "cancelled".into();
                d.updated_at = now_secs();
            }
        }
        "pending" | "matched" | "delivering" | "completed" => {
            // Manual override is allowed for dispatchers; match-derived
            // refresh resumes on the next match change.
            if let Some(d) = s.demands.iter_mut().find(|d| d.id == id) {
                if d.status == "cancelled" {
                    return bad("a cancelled demand cannot change status");
                }
                d.status = req.status.clone();
                d.updated_at = now_secs();
            }
        }
        _ => return bad("status must be pending|matched|delivering|completed|cancelled"),
    }
    if let Err(e) = save_store(&s) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let d = s.demands.iter().find(|d| d.id == id).unwrap().clone();
    Json(demand_public(&d)).into_response()
}

async fn supply_status(State(st): State<Shared>, Path(id): Path<String>, Json(req): Json<StatusReq>) -> Response {
    let mut s = st.lock().unwrap();
    if !s.supplies.iter().any(|x| x.id == id) {
        return not_found("supply");
    }
    match req.status.as_str() {
        "cancelled" => {
            let live: Vec<String> = s
                .matches
                .iter()
                .filter(|m| m.supply_id == id && (m.status == "matched" || m.status == "delivering"))
                .map(|m| m.id.clone())
                .collect();
            for mid in live {
                if let Err(m) = cancel_match(&mut s, &mid) {
                    return bad(m);
                }
            }
            if let Some(x) = s.supplies.iter_mut().find(|x| x.id == id) {
                x.status = "cancelled".into();
                x.updated_at = now_secs();
            }
        }
        "active" => {
            if let Some(x) = s.supplies.iter_mut().find(|x| x.id == id) {
                if x.status == "cancelled" {
                    return bad("a cancelled supply cannot be reactivated");
                }
                x.status = if x.available > 0.0 { "active".into() } else { "exhausted".into() };
                x.updated_at = now_secs();
            }
        }
        _ => return bad("status must be active|cancelled"),
    }
    if let Err(e) = save_store(&s) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let x = s.supplies.iter().find(|x| x.id == id).unwrap().clone();
    Json(supply_public(&x)).into_response()
}

#[derive(Deserialize)]
struct SuggestQuery {
    #[serde(default)]
    demand_id: Option<String>,
}

async fn suggestions(State(st): State<Shared>, Query(q): Query<SuggestQuery>) -> Response {
    let s = st.lock().unwrap();
    let demands: Vec<&Demand> = s
        .demands
        .iter()
        .filter(|d| d.status != "cancelled" && d.status != "completed" && d.fulfilled < d.quantity)
        .filter(|d| q.demand_id.as_deref().map(|id| id == d.id).unwrap_or(true))
        .collect();
    if q.demand_id.is_some() && demands.is_empty() {
        // Distinguish unknown id from an already-satisfied demand.
        let known = s.demands.iter().any(|d| Some(&d.id) == q.demand_id.as_ref());
        if !known {
            return not_found("demand");
        }
    }
    let mut out: Vec<Value> = Vec::new();
    for d in demands {
        let mut cands: Vec<Value> = s
            .supplies
            .iter()
            .filter(|x| x.status != "cancelled" && x.available > 0.0 && x.category == d.category)
            .map(|x| {
                json!({
                    "demand_id": d.id, "supply_id": x.id, "score": match_score(d, x),
                    "item_similarity": (item_similarity(&d.item, &x.item) * 100.0).round() / 100.0,
                    "same_county": d.county == x.county,
                    "suggested_quantity": x.available.min(d.quantity - d.fulfilled),
                    "supply": supply_public(x),
                })
            })
            .collect();
        cands.sort_by(|a, b| {
            b["score"].as_f64().unwrap_or(0.0)
                .partial_cmp(&a["score"].as_f64().unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        cands.truncate(10);
        out.push(json!({ "demand": demand_public(d), "candidates": cands }));
    }
    Json(json!({ "suggestions": out })).into_response()
}

#[derive(Deserialize)]
struct MatchReq {
    demand_id: String,
    supply_id: String,
    quantity: f64,
    #[serde(default)]
    note: String,
}

async fn create_match_handler(State(st): State<Shared>, Json(req): Json<MatchReq>) -> Response {
    let note = match clean(&req.note, 500, "note") {
        Ok(n) => n,
        Err(m) => return bad(m),
    };
    let mut s = st.lock().unwrap();
    match create_match(&mut s, &req.demand_id, &req.supply_id, req.quantity, &note) {
        Ok(rec) => {
            if let Err(e) = save_store(&s) {
                return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
            }
            let d = s.demands.iter().find(|d| d.id == rec.demand_id).cloned();
            let sup = s.supplies.iter().find(|x| x.id == rec.supply_id).cloned();
            (
                StatusCode::CREATED,
                Json(json!({
                    "match": match_public(&rec),
                    "demand": d.as_ref().map(demand_public),
                    "supply": sup.as_ref().map(supply_public),
                })),
            )
                .into_response()
        }
        Err(m) => bad(m),
    }
}

async fn match_status(State(st): State<Shared>, Path(id): Path<String>, Json(req): Json<StatusReq>) -> Response {
    let mut s = st.lock().unwrap();
    let m = match s.matches.iter().find(|m| m.id == id).cloned() {
        Some(m) => m,
        None => return not_found("match"),
    };
    match req.status.as_str() {
        "cancelled" => {
            if let Err(msg) = cancel_match(&mut s, &id) {
                return bad(msg);
            }
        }
        "delivering" | "completed" | "matched" => {
            if m.status == "cancelled" {
                return bad("a cancelled match cannot change status");
            }
            if m.status == "completed" && req.status != "completed" {
                return bad("a completed match cannot change status");
            }
            if let Some(mm) = s.matches.iter_mut().find(|x| x.id == id) {
                mm.status = req.status.clone();
                mm.updated_at = now_secs();
            }
            refresh_demand_status(&mut s, &m.demand_id);
        }
        _ => return bad("status must be matched|delivering|completed|cancelled"),
    }
    if let Err(e) = save_store(&s) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let rec = s.matches.iter().find(|x| x.id == id).unwrap().clone();
    let d = s.demands.iter().find(|d| d.id == rec.demand_id).cloned();
    Json(json!({
        "match": match_public(&rec),
        "demand": d.as_ref().map(demand_public),
    }))
    .into_response()
}

async fn api_stats(State(st): State<Shared>) -> impl IntoResponse {
    let s = st.lock().unwrap();
    Json(compute_stats(&s))
}

/// Reset to the synthetic demo dataset (local dispatcher convenience).
async fn reset_demo(State(st): State<Shared>) -> Response {
    let mut s = st.lock().unwrap();
    *s = Store::default();
    seed_demo(&mut s);
    if let Err(e) = save_store(&s) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    Json(json!({
        "ok": true, "demands": s.demands.len(), "supplies": s.supplies.len(),
        "note": "Synthetic demo data restored; all records are flagged demo.",
    }))
    .into_response()
}

// ------------------------------------------- socket activation + idle exit


// ---- Batch B flagship rollout: local AI gate + evidence + PMTiles info ----
fn ai_gate_b() -> &'static std::sync::atomic::AtomicBool {
    static GATE: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    GATE.get_or_init(|| std::sync::atomic::AtomicBool::new(
        std::env::var("AI_ENABLED").map(|v| v.trim() != "0").unwrap_or(true)))
}
fn ai_enabled_b() -> bool { ai_gate_b().load(std::sync::atomic::Ordering::Relaxed) }
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(true, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(false, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(false, "127.0.0.1:11434"))
}
async fn ai_task_h(axum::Json(req): axum::Json<serde_json::Value>) -> axum::Json<serde_json::Value> {
    let enabled = ai_enabled_b();
    axum::Json(tokio::task::spawn_blocking(move || {
        ai_feature::run_task(enabled, &req, "disaster needs/supply dispatch (unofficial, not 119/EOC)", "127.0.0.1:11434")
    }).await.unwrap_or_else(|_| serde_json::json!({"status":"cannot_judge","cannot_judge":true,"reason":"task_panicked"})))
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    axum::Json(serde_json::json!({
        "service": "taiwan-disaster-dispatch",
        "evidence_status": "partial",
        "provenance_zh": "資料來源清單見 README.md 與 docs/API.md；本服務未儲存逐筆來源紀錄，未記錄者為 cannot_judge，不代表安全/正常/合格",
        "provenance_en": "Sources are listed in README.md and docs/API.md; per-record provenance is not stored by this service and unrecorded provenance is cannot_judge, never safe",
        "per_record_provenance": "cannot_judge",
        "ai_status_endpoint": "/api/ai/status",
        "generated_at_unix": now
    }))
}

async fn pmtiles_info_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "service": "taiwan-disaster-dispatch", "status": "cannot_judge", "judgeable": false,
        "format": "PMTiles v3 (MVT, uncompressed)",
        "reason_zh": "PMTiles v3 writer 已納入 src/pmtiles.rs（含單元測試），但本批尚未將本服務 collection 接上封存產生；回 cannot_judge，絕不回空檔或臆測幾何",
        "reason_en": "PMTiles v3 writer is included (src/pmtiles.rs, unit-tested) but no collection of this service is wired to archive generation in this batch; cannot_judge, never an empty or guessed archive",
        "existing_geo_endpoints": ["/api/demands", "/api/supplies", "/api/matches"],
        "max_zoom_range": [0, 14],
        "languages": ["zh-TW", "en", "ja", "ko", "fr", "de"],
        "i18n_note": "Homepage main copy only in six languages; untranslated content remains zh-TW/en (partial, labelled in UI)"
    }))
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8909);
    let state: Shared = Arc::new(Mutex::new(load_store()));
    let app = Router::new()
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/ai/status", axum::routing::get(ai_status_h))
        .route("/api/ai/start", axum::routing::post(ai_start_h))
        .route("/api/ai/stop", axum::routing::post(ai_stop_h))
        .route("/api/ai/task", axum::routing::post(ai_task_h))
        .route("/api/evidence", axum::routing::get(evidence_h))
        .route("/api/pmtiles", axum::routing::get(pmtiles_info_h))
        .route("/api/dispatch/plan", post(dispatch_plan::api_plan))
        .route("/api/emergency-team/workflow", post(emergency_team::api))
        .route("/api/response/from-event", post(response_chain::api_from_event))
        .route("/api/response/cap-example", get(response_chain::api_cap_example))
        .route("/api/health", get(health))
        .route("/api/counties", get(api_counties))
        .route("/api/demands", get(list_demands).post(create_demand))
        .route("/api/demands/{id}/status", post(demand_status))
        .route("/api/supplies", get(list_supplies).post(create_supply))
        .route("/api/supplies/{id}/status", post(supply_status))
        .route("/api/suggestions", get(suggestions))
        .route("/api/matches", get(list_matches).post(create_match_handler))
        .route("/api/matches/{id}/status", post(match_status))
        .route("/api/stats", get(api_stats))
        .route("/api/demo/reset", post(reset_demo))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(state);
    let addr = service_core::resolve_bind(std::env::var("BIND_ADDR").ok().as_deref(), None, port);
    println!("taiwan-disaster-dispatch listening on http://{addr}");
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}

// ------------------------------------------------------------------- tests
#[cfg(test)]
mod tests {
    use super::*;

    fn demo_store() -> Store {
        let mut s = Store::default();
        seed_demo(&mut s);
        s
    }

    #[test]
    fn counties_complete_and_unique() {
        assert_eq!(COUNTIES.len(), 22);
        let mut codes: Vec<&str> = COUNTIES.iter().map(|c| c.code).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), 22);
        for c in COUNTIES {
            assert!((21.0..27.0).contains(&c.lat), "{}", c.code);
            assert!((117.0..123.0).contains(&c.lng), "{}", c.code);
        }
        assert_eq!(county("hualien").unwrap().region, "east");
    }

    #[test]
    fn contact_masking() {
        assert_eq!(mask_contact(""), "");
        assert_eq!(mask_contact("demo@example.org"), "d***@example.org");
        assert_eq!(mask_contact("0912-345-678"), "**** ***678");
        assert_eq!(mask_contact("LINE: frank"), "L***");
        // Public views must never leak the raw contact.
        let s = demo_store();
        let v = demand_public(&s.demands[0]);
        assert!(v.get("contact").is_none());
        assert_eq!(v["contact_masked"], "d***@example.org");
    }

    #[test]
    fn demo_seed_flagged() {
        let s = demo_store();
        assert_eq!(s.demands.len(), 6);
        assert_eq!(s.supplies.len(), 6);
        assert!(s.demands.iter().all(|d| d.demo && d.status == "pending"));
        assert!(s.supplies.iter().all(|x| x.demo && x.available == x.quantity));
    }

    #[test]
    fn match_deducts_and_cancel_restores() {
        let mut s = demo_store();
        // Demand 2 = drinking water 5000 bottles; supply 2 = 3000 bottles.
        let d_id = s.demands[1].id.clone();
        let s_id = s.supplies[1].id.clone();
        let rec = create_match(&mut s, &d_id, &s_id, 3000.0, "").unwrap();
        let d = s.demands.iter().find(|d| d.id == d_id).unwrap();
        assert_eq!(d.fulfilled, 3000.0);
        assert_eq!(d.status, "matched");
        let sup = s.supplies.iter().find(|x| x.id == s_id).unwrap();
        assert_eq!(sup.available, 0.0);
        assert_eq!(sup.status, "exhausted");
        // Over-matching is rejected on both sides.
        assert!(create_match(&mut s, &d_id, &s_id, 1.0, "").is_err());
        cancel_match(&mut s, &rec.id).unwrap();
        let d = s.demands.iter().find(|d| d.id == d_id).unwrap();
        assert_eq!(d.fulfilled, 0.0);
        assert_eq!(d.status, "pending");
        let sup = s.supplies.iter().find(|x| x.id == s_id).unwrap();
        assert_eq!(sup.available, 3000.0);
        assert_eq!(sup.status, "active");
        assert!(cancel_match(&mut s, &rec.id).is_err()); // already cancelled
    }

    #[test]
    fn match_validation() {
        let mut s = demo_store();
        let d_goods = s.demands[1].id.clone(); // goods
        let s_manpower = s.supplies[2].id.clone(); // manpower
        assert!(create_match(&mut s, &d_goods, &s_manpower, 1.0, "").is_err());
        assert!(create_match(&mut s, "d-999999", &s_manpower, 1.0, "").is_err());
        assert!(create_match(&mut s, &d_goods, &s_manpower, 0.0, "").is_err());
        assert!(valid_quantity(-1.0).is_err());
        assert!(valid_quantity(f64::NAN).is_err());
    }

    #[test]
    fn suggestion_scoring_prefers_same_item_and_county() {
        let s = demo_store();
        // Blankets demand (Hualien) vs blankets supply (Hualien, public).
        let d = s.demands.iter().find(|d| d.item == "毛毯").unwrap();
        let same = s.supplies.iter().find(|x| x.item == "毛毯").unwrap();
        let other = s.supplies.iter().find(|x| x.item == "沙包").unwrap();
        assert!(match_score(d, same) > match_score(d, other));
        assert_eq!(item_similarity("飲用水 600ml", "飲用水 600ml"), 1.0);
        assert!(item_similarity("清淤志工", "志工") >= 0.8);
        assert_eq!(item_similarity("毛毯", "挖土機"), 0.0);
    }

    #[test]
    fn stats_gap_and_categories() {
        let mut s = demo_store();
        let before = compute_stats(&s);
        assert_eq!(before["totals"]["open_demands"], 6);
        let gap_before = before["totals"]["gap"].as_f64().unwrap();
        let d_id = s.demands[1].id.clone();
        let s_id = s.supplies[1].id.clone();
        create_match(&mut s, &d_id, &s_id, 3000.0, "").unwrap();
        let after = compute_stats(&s);
        assert_eq!(after["totals"]["gap"].as_f64().unwrap(), gap_before - 3000.0);
        assert_eq!(after["demand_status"]["matched"], 1);
        assert_eq!(after["open_by_urgency"]["critical"], 2);
        let hualien = after["by_county"]
            .as_array().unwrap().iter()
            .find(|r| r["county"] == "hualien").unwrap().clone();
        assert_eq!(hualien["open_demands"], 5);
        let goods = after["by_category"]
            .as_array().unwrap().iter()
            .find(|r| r["category"] == "goods").unwrap().clone();
        assert!(goods["gap"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn delivery_flow_completes_demand() {
        let mut s = demo_store();
        // Excavators: demand 6, central supply 4 -> partial; add a supply of 2.
        let d_id = s.demands[2].id.clone();
        let s_id = s.supplies[0].id.clone();
        let m1 = create_match(&mut s, &d_id, &s_id, 4.0, "").unwrap();
        let extra_id = next_id(&mut s, "s");
        let mut extra = s.supplies[0].clone();
        extra.id = extra_id.clone();
        extra.quantity = 2.0;
        extra.available = 2.0;
        extra.status = "active".into();
        s.supplies.push(extra);
        let m2 = create_match(&mut s, &d_id, &extra_id, 2.0, "").unwrap();
        for (mid, status) in [(&m1.id, "delivering"), (&m2.id, "delivering")] {
            s.matches.iter_mut().find(|m| &m.id == mid).unwrap().status = status.into();
        }
        refresh_demand_status(&mut s, &d_id);
        assert_eq!(s.demands.iter().find(|d| d.id == d_id).unwrap().status, "delivering");
        for mid in [&m1.id, &m2.id] {
            s.matches.iter_mut().find(|m| &m.id == mid).unwrap().status = "completed".into();
        }
        refresh_demand_status(&mut s, &d_id);
        assert_eq!(s.demands.iter().find(|d| d.id == d_id).unwrap().status, "completed");
        // Completed matches cannot be cancelled.
        assert!(cancel_match(&mut s, &m1.id).is_err());
    }
}
