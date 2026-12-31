
// Flood emergency response team workflow (caller-supplied state).
// Concept reference: international MIT disaster-response examples
// (alert, notify, dispatch, evacuate, recovery tracking); original code.
// Planning aid only; not an official emergency order.
use axum::{http::StatusCode,response::{IntoResponse,Json}};
use serde::Deserialize;
#[derive(Deserialize)] pub struct Input{pub alert_level:Option<f64>,#[serde(default)]pub affected_people:Option<f64>,#[serde(default)]pub teams_available:Option<f64>,#[serde(default)]pub shelters_open:Option<f64>,#[serde(default)]pub roads_blocked:Option<f64>,#[serde(default)]pub human_approved:bool}
pub fn compute(i:&Input)->Result<serde_json::Value,String>{
 let a=i.alert_level.ok_or("cannot_judge: alert_level 0-4 required")?;
 if !(0.0..=4.0).contains(&a){return Err("cannot_judge: alert_level 0-4".into())}
 let phase=if a>=3.0{"response"}else if a>=2.0{"preparedness"}else if a>=1.0{"watch"}else{"normal"};
 let mut missing=vec![]; for (n,v) in [("affected_people",i.affected_people),("teams_available",i.teams_available),("shelters_open",i.shelters_open),("roads_blocked",i.roads_blocked)]{if v.is_none(){missing.push(n)}}
 let tasks=vec![
  serde_json::json!({"step":"alert","status":if a>=2.0{"issue_advisory_draft"}else{"monitor"},"human_approval_required":true}),
  serde_json::json!({"step":"notify","status":if i.human_approved{"ready_to_notify"}else{"pending_human_approval"}}),
  serde_json::json!({"step":"dispatch","status":match i.teams_available{Some(t) if t>0.0=>"teams_available_estimate",Some(_)=>"no_teams_reported",None=>"cannot_judge"}}),
  serde_json::json!({"step":"evacuate","status":match (i.shelters_open,i.roads_blocked){(Some(s),Some(r)) if s>0.0&&r==0.0=>"shelter_and_route_estimate_ok",(Some(_),Some(_))=>"route_or_shelter_constraint",_=>"cannot_judge"}}),
  serde_json::json!({"step":"recovery","status":"track_after_event"})];
 Ok(serde_json::json!({"phase":phase,"tasks":tasks,"missing":missing,"evidence":"caller_supplied","note_zh":"水患應變小組工作流草稿，非官方警戒/疏散命令，須人工核准","note_en":"Emergency-team workflow draft; not an official alert or evacuation order; human approval required"}))}
pub async fn api(Json(i):Json<Input>)->impl IntoResponse{match compute(&i){Ok(v)=>Json(v).into_response(),Err(e)=>(StatusCode::UNPROCESSABLE_ENTITY,Json(serde_json::json!({"status":"cannot_judge","error":e}))).into_response()}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let v=compute(&Input{alert_level:Some(3.0),affected_people:Some(100.0),teams_available:Some(2.0),shelters_open:Some(1.0),roads_blocked:Some(0.0),human_approved:false}).unwrap();assert_eq!(v["phase"],"response");assert!(compute(&Input{alert_level:None,affected_people:None,teams_available:None,shelters_open:None,roads_blocked:None,human_approved:false}).is_err());}}
