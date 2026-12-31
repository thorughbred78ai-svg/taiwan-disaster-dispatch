
// Disaster resource dispatch planning from caller-supplied demands/supplies.
// Concept reference: international MIT dispatch/logistics examples
// (priority queue, greedy allocation, routing, human approval, audit);
// no third-party code copied. Planning aid only, not official dispatch.
use axum::{http::StatusCode, response::{IntoResponse, Json}};
use serde::Deserialize;
#[derive(Deserialize,Clone)]
pub struct Demand{pub id:String,pub resource:String,pub quantity:f64,pub severity:f64,#[serde(default)]pub population:Option<f64>,#[serde(default)]pub vulnerable:Option<f64>,#[serde(default)]pub wait_minutes:Option<f64>,#[serde(default)]pub distance_km:Option<f64>}
#[derive(Deserialize,Clone)]
pub struct Supply{pub id:String,pub resource:String,pub quantity:f64,#[serde(default)]pub distance_km:Option<f64>,#[serde(default)]pub speed_kmh:Option<f64>}
#[derive(Deserialize)]
pub struct PlanInput{pub demands:Vec<Demand>,pub supplies:Vec<Supply>,#[serde(default)]pub human_approved:bool}
fn priority(d:&Demand)->f64{d.severity*10.0+d.vulnerable.unwrap_or(0.0).min(100.0)*0.1+d.wait_minutes.unwrap_or(0.0)/10.0}
pub fn compute(i:&PlanInput)->Result<serde_json::Value,String>{
 if i.demands.is_empty()||i.supplies.is_empty(){return Err("cannot_judge: need demands and supplies".into())}
 if i.demands.iter().any(|d|!d.quantity.is_finite()||d.quantity<=0.0||!(0.0..=10.0).contains(&d.severity)){return Err("cannot_judge: demand quantity>0 and severity 0-10 required".into())}
 if i.supplies.iter().any(|s|!s.quantity.is_finite()||s.quantity<0.0){return Err("cannot_judge: supply quantity must be finite >=0".into())}
 let mut demands=i.demands.clone(); demands.sort_by(|a,b|priority(b).partial_cmp(&priority(a)).unwrap());
 let mut supplies=i.supplies.clone();
 let mut allocations=vec![]; let mut unmet=vec![]; let mut audit=vec![]; let mut prev=0u64;
 for d in &demands{
   let mut need=d.quantity;
   // nearest supply first when distance known
   supplies.sort_by(|a,b|a.distance_km.unwrap_or(f64::MAX).partial_cmp(&b.distance_km.unwrap_or(f64::MAX)).unwrap());
   for s in supplies.iter_mut().filter(|s|s.resource==d.resource&&s.quantity>0.0){
     if need<=0.0{break}
     let take=need.min(s.quantity); s.quantity-=take; need-=take;
     let eta=match(s.distance_km.or(d.distance_km),s.speed_kmh){(Some(dist),Some(sp)) if sp>0.0=>serde_json::json!(dist/sp*60.0),_=>serde_json::json!(null)};
     let eta_status=if eta.is_null(){"cannot_judge"}else{"estimated"};
     allocations.push(serde_json::json!({"demand_id":d.id,"supply_id":s.id,"resource":d.resource,"quantity":take,"priority_score":priority(d),"eta_minutes":eta,"eta_status":eta_status}));
     // simple FNV audit chain (tamper-evident locally, not cryptographic signature)
     let mut h=prev^1469598103934665603u64; for b in format!("{}:{}:{}",d.id,s.id,take).bytes(){h^=b as u64;h=h.wrapping_mul(1099511628211);}
     audit.push(serde_json::json!({"prev":format!("{prev:016x}"),"hash":format!("{h:016x}")})); prev=h;
   }
   if need>0.0{unmet.push(serde_json::json!({"demand_id":d.id,"resource":d.resource,"unmet_quantity":need,"status":"cannot_judge","note":"insufficient known supply; not proof no resource exists"}));}
 }
 Ok(serde_json::json!({"method":"severity priority queue + bounded greedy allocation + nearest-supply ETA estimate","allocations":allocations,"unmet":unmet,"audit_chain":audit,"dispatch_status":if i.human_approved{"approved_by_human"}else{"pending_human_approval"},"evidence":"caller_supplied","note_zh":"僅供調度規劃，未經人工核准不得派發，不取代119/官方災害應變中心","note_en":"Planning aid only; no dispatch without human approval; does not replace official emergency channels"}))
}
pub async fn api_plan(Json(i):Json<PlanInput>)->impl IntoResponse{match compute(&i){Ok(v)=>Json(v).into_response(),Err(e)=>(StatusCode::UNPROCESSABLE_ENTITY,Json(serde_json::json!({"status":"cannot_judge","error":e}))).into_response()}}
#[cfg(test)]mod tests{use super::*;fn inp(approved:bool)->PlanInput{PlanInput{demands:vec![Demand{id:"d1".into(),resource:"water".into(),quantity:10.0,severity:9.0,population:None,vulnerable:Some(20.0),wait_minutes:Some(30.0),distance_km:None}],supplies:vec![Supply{id:"s1".into(),resource:"water".into(),quantity:6.0,distance_km:Some(12.0),speed_kmh:Some(30.0)}],human_approved:approved}}
#[test]fn greedy_unmet(){let o=compute(&inp(false)).unwrap();assert_eq!(o["allocations"][0]["quantity"],6.0);assert_eq!(o["unmet"][0]["unmet_quantity"],4.0);assert_eq!(o["dispatch_status"],"pending_human_approval");}
#[test]fn empty_cannot_judge(){let i=PlanInput{demands:vec![],supplies:vec![],human_approved:false};assert!(compute(&i).is_err());}}
