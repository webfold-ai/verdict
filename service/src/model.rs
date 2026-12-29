use serde::Deserialize;
use serde_json::{Value,json};
use verdict::{Choice,Engine,Example,Verdict};
use std::collections::BTreeSet;
pub const NAME:&str="verdict-api";
pub const PATH:&str="/v1/decide";
pub const INPUT:&str="text UTF-8, 1..4096 bytes; startup data has label names and indexed witness rows";
#[derive(Clone)]
struct Slot(usize);
impl Choice for Slot{
 const INSTRUCTIONS:&'static str="Choose from the operator's declared indexed labels";
 fn variants()->&'static [(&'static str,&'static str)]{
  &[("slot0","operator label"),("slot1","operator label"),("slot2","operator label"),("slot3","operator label"),("slot4","operator label"),("slot5","operator label"),("slot6","operator label"),("slot7","operator label")]
 }
 fn class_index(&self)->usize{self.0}
 fn from_class_index(i:usize)->Option<Self>{(i<8).then_some(Self(i))}
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row{text:String,class:usize}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dataset{labels:Vec<String>,witnesses:Vec<Row>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query{text:String}
pub struct Model{engine:Engine<Slot>,labels:Vec<String>}
fn valid_text(s:&str,max:usize)->bool{!s.trim().is_empty()&&s.len()<=max&&!s.chars().any(|c|c.is_control()&&!matches!(c,'\n'|'\r'|'\t'))}
impl Model{
 pub fn fit(bytes:&[u8])->Result<Self,&'static str>{
  let d:Dataset=serde_json::from_slice(bytes).map_err(|_|"invalid_operator_dataset")?;
  let n=d.labels.len(); let m=d.witnesses.len();
  if !(2..=8).contains(&n)||!(8..=256).contains(&m){return Err("dataset_bound");}
  if d.labels.iter().any(|s|!valid_text(s,100))||d.labels.iter().collect::<BTreeSet<_>>().len()!=n{return Err("invalid_labels");}
  let mut counts=vec![0usize;n];let mut seen=BTreeSet::new();
  for w in &d.witnesses{if w.class>=n||!valid_text(&w.text,4096)||!seen.insert(w.text.trim()){return Err("invalid_or_duplicate_witness");}counts[w.class]+=1;}
  if counts.iter().any(|&c|c<4){return Err("class_coverage");}
  let rows:Vec<Example<Slot>>=d.witnesses.into_iter().map(|w|Example::new(w.text,Slot(w.class))).collect();
  let engine=Engine::distill(&rows).map_err(|_|"distillation_refused")?;
  Ok(Self{engine,labels:d.labels})
 }
 pub fn invoke(&self,bytes:&[u8])->Result<Value,&'static str>{
  let q:Query=serde_json::from_slice(bytes).map_err(|_|"invalid_query")?;
  if !valid_text(&q.text,4096){return Err("invalid_text");}
  let (kind,guess)=match self.engine.decide(&q.text){Verdict::Act(Slot(i))=>("candidate",Some(i)),Verdict::Review(Slot(i))=>("review",Some(i)),Verdict::Escalate=>("escalate",None)};
  if let Some(label)=guess.and_then(|i|self.labels.get(i)){
   Ok(json!({"disposition":kind,"label":label,"external_calibration":false,"automatic_action":false}))
  }else{Ok(json!({"disposition":"escalate","external_calibration":false,"automatic_action":false}))}
 }
}
#[cfg(test)] pub const QUERY:&str=r#"{"text":"garden flower soil seed"}"#;
#[cfg(test)] pub const FIXTURE:&str=r#"{"labels":["garden","music"],"witnesses":[{"text":"garden flower soil seed","class":0},{"text":"music melody piano chord","class":1},{"text":"garden flower soil water","class":0},{"text":"music melody piano note","class":1},{"text":"garden flower soil pot","class":0},{"text":"music melody piano rhythm","class":1},{"text":"garden flower soil leaf","class":0},{"text":"music melody piano sound","class":1},{"text":"garden flower soil vine","class":0},{"text":"music melody piano tune","class":1},{"text":"garden flower soil roots","class":0},{"text":"music melody piano song","class":1},{"text":"garden flower soil bloom","class":0},{"text":"music melody piano keys","class":1},{"text":"garden flower soil grow","class":0},{"text":"music melody piano tones","class":1}]}"#;
#[cfg(test)] mod tests{use super::*;#[test] fn actual_typed_engine(){let m=Model::fit(FIXTURE.as_bytes()).unwrap();let a=m.invoke(QUERY.as_bytes()).unwrap();let b=m.invoke(br#"{"text":"music melody piano chord"}"#).unwrap();assert!(matches!(a["disposition"].as_str(),Some("candidate"|"review"|"escalate")));assert!(matches!(b["disposition"].as_str(),Some("candidate"|"review"|"escalate")));assert_eq!(a["automatic_action"],false);assert_eq!(b["automatic_action"],false);assert!(m.invoke(br#"{"text":""}"#).is_err());assert!(Model::fit(b"{}").is_err());}}
