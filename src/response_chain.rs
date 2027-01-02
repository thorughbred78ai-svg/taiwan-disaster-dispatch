// Disaster response chaining: unified event (OASIS CAP-aligned fields)
// -> alert phase -> task draft with human-approval gate and audit hash.
// References: OASIS Common Alerting Protocol (CAP) v1.2 field semantics;
// Sahana Eden (MIT) design concepts; Ushahidi (AGPL) design inspiration
// only, no code copied. Planning aid only: not an official emergency
// system, does not replace 119 / EOC, no official warning claim.
use axum::{http::{header, StatusCode}, response::{IntoResponse, Json}};
use serde::Deserialize;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Deserialize, Default, Clone)]
pub struct Event {
    pub identifier: Option<String>,
    pub sender: Option<String>,
    pub event_type: Option<String>, // e.g. "flood"
    pub severity: Option<String>,   // CAP: Extreme/Severe/Moderate/Minor/Unknown
    pub urgency: Option<String>,    // CAP: Immediate/Expected/Future/Past/Unknown
    pub certainty: Option<String>,  // CAP: Observed/Likely/Possible/Unlikely/Unknown
    pub area: Option<String>,
    pub effective: Option<String>,
    pub expires: Option<String>,
    pub affected_population: Option<f64>,
    pub depth_m: Option<f64>,
    pub confidence: Option<f64>, // 0..1
    #[serde(default)] pub human_approved: bool,
    pub previous_audit_hash: Option<String>,
}

fn sev_score(s: &str) -> Option<f64> {
    match s.to_ascii_lowercase().as_str() {
        "extreme" => Some(4.0), "severe" => Some(3.0), "moderate" => Some(2.0),
        "minor" => Some(1.0), _ => None,
    }
}

/// Transparent phase thresholds (documented in docs/EVENT-FORMAT.md):
/// score = severity(0-4) adjusted by depth/affected/confidence.
/// >=3 response, >=2 preparedness, >=1 watch, else normal.
pub fn compute(e: &Event) -> Result<serde_json::Value, String> {
    let sev = e.severity.as_deref().and_then(sev_score)
        .ok_or("cannot_judge: CAP severity (Extreme/Severe/Moderate/Minor) required")?;
    if e.confidence.map_or(false, |c| !(0.0..=1.0).contains(&c)) {
        return Err("cannot_judge: confidence must be 0..1".into());
    }
    let mut score = sev;
    let mut missing = vec![];
    match e.depth_m { Some(d) if d >= 0.5 => score += 0.5, Some(_) => {}, None => missing.push("depth_m") }
    match e.affected_population { Some(p) if p >= 1000.0 => score += 0.5, Some(_) => {}, None => missing.push("affected_population") }
    match e.confidence { Some(c) if c < 0.5 => score -= 0.5, Some(_) => {}, None => missing.push("confidence") }
    if e.area.is_none() { missing.push("area"); }
    let phase = if score >= 3.0 { "response" } else if score >= 2.0 { "preparedness" }
        else if score >= 1.0 { "watch" } else { "normal" };
    let gate = if e.human_approved { "approved" } else { "pending_human_approval" };
    let tasks = vec![
        serde_json::json!({"step":"notify","zh":"通報","status":gate,"human_approval_required":true}),
        serde_json::json!({"step":"dispatch","zh":"調度","status":if phase=="response"||phase=="preparedness"{"draft_dispatch_plan"}else{"monitor"},"human_approval_required":true}),
        serde_json::json!({"step":"evacuate","zh":"疏散","status":match e.depth_m{Some(d) if d>=0.3=>"draft_evacuation_plan",Some(_)=>"monitor",None=>"cannot_judge"},"human_approval_required":true}),
        serde_json::json!({"step":"shelter","zh":"收容","status":match e.affected_population{Some(p) if p>0.0=>"estimate_shelter_capacity",Some(_)=>"monitor",None=>"cannot_judge"}}),
        serde_json::json!({"step":"recovery","zh":"復原","status":"track_after_event"}),
    ];
    // Audit hash chain: hash(prev_hash + canonical event + phase)
    let canonical = format!("{:?}|{}|{}|{:?}|{:?}|{:?}", e.identifier, phase, score,
        e.affected_population, e.depth_m, e.confidence);
    let mut hasher = DefaultHasher::new();
    e.previous_audit_hash.clone().unwrap_or_default().hash(&mut hasher);
    canonical.hash(&mut hasher);
    let audit_hash = format!("{:016x}", hasher.finish());
    Ok(serde_json::json!({
        "phase": phase, "score": score, "tasks": tasks, "missing": missing,
        "human_approval": gate, "audit_hash": audit_hash,
        "previous_audit_hash": e.previous_audit_hash,
        "event": {"identifier": e.identifier, "event_type": e.event_type,
                  "severity": e.severity, "urgency": e.urgency, "certainty": e.certainty,
                  "area": e.area, "effective": e.effective, "expires": e.expires},
        "note_zh": "應變串連草稿，非官方警戒/疏散命令，不取代119/應變中心，須人工核准；缺值 cannot_judge 不代表安全",
        "note_en": "Response-chaining draft; not an official alert/evacuation order, does not replace 119/EOC; human approval required"
    }))
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// CAP v1.2 XML example (format-aligned with NCDR-style CAP; NOT an
/// official warning, sender is example.invalid).
pub fn cap_xml_example() -> String {
    let area = xml_escape("合成範例區 Synthetic Example District");
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<alert xmlns="urn:oasis:names:tc:emergency:cap:1.2">
  <identifier>EXAMPLE-2027-0001</identifier>
  <sender>example.invalid</sender>
  <sent>2027-01-02T17:00:00+08:00</sent>
  <status>Exercise</status>
  <msgType>Alert</msgType>
  <scope>Public</scope>
  <info>
    <category>Met</category>
    <event>Flood</event>
    <urgency>Expected</urgency>
    <severity>Severe</severity>
    <certainty>Likely</certainty>
    <effective>2027-01-02T18:00:00+08:00</effective>
    <expires>2027-01-03T06:00:00+08:00</expires>
    <headline>Synthetic exercise example - not an official warning</headline>
    <description>Format example aligned with OASIS CAP v1.2. Not issued by NCDR or any authority.</description>
    <area><areaDesc>{area}</areaDesc></area>
  </info>
</alert>
"#)
}

pub async fn api_from_event(Json(e): Json<Event>) -> impl IntoResponse {
    match compute(&e) {
        Ok(v) => Json(v).into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({"status":"cannot_judge","error":err}))).into_response(),
    }
}
pub async fn api_cap_example() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], cap_xml_example())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn severe_flood_response_phase() {
        let e = Event { severity: Some("Severe".into()), depth_m: Some(0.6),
            affected_population: Some(2000.0), confidence: Some(0.9),
            area: Some("X".into()), ..Default::default() };
        let v = compute(&e).unwrap();
        assert_eq!(v["phase"], "response");
        assert_eq!(v["human_approval"], "pending_human_approval");
        assert!(v["audit_hash"].as_str().unwrap().len() == 16);
    }
    #[test]
    fn missing_severity_cannot_judge() {
        assert!(compute(&Event::default()).is_err());
        assert!(cap_xml_example().contains("not an official warning"));
    }
}
