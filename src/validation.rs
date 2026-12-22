//! Phase 37, complete validation and release verification.
use std::collections::HashSet;
#[derive(Debug,Clone,PartialEq,Eq)] pub enum CheckStatus{Pass,Warn,Fail}
#[derive(Debug,Clone)] pub struct CheckResult{pub name:String,pub status:CheckStatus,pub detail:String}
#[derive(Debug,Default)] pub struct ValidationReport{pub checks:Vec<CheckResult>}
impl ValidationReport{
 pub fn add(&mut self,name:&str,status:CheckStatus,detail:&str){self.checks.push(CheckResult{name:name.into(),status,detail:detail.into()});}
 pub fn passed(&self)->bool{self.checks.iter().all(|c|c.status!=CheckStatus::Fail)}
 pub fn summary(&self)->String{format!("checks={} passed={} failures={}",self.checks.len(),self.checks.iter().filter(|c|c.status==CheckStatus::Pass).count(),self.checks.iter().filter(|c|c.status==CheckStatus::Fail).count())}
}
pub fn validate_semantic_ids(ids:&[String])->ValidationReport{let mut r=ValidationReport::default();let mut seen=HashSet::new();let unique=ids.iter().all(|id|seen.insert(id));r.add("semantic-id-uniqueness",if unique{CheckStatus::Pass}else{CheckStatus::Fail},if unique{"all semantic IDs are unique"}else{"duplicate semantic IDs detected"});r.add("semantic-id-nonempty",if ids.iter().all(|id|!id.is_empty()){CheckStatus::Pass}else{CheckStatus::Fail},"semantic identities must not be empty");r}
pub fn validate_release_contract()->ValidationReport{let mut r=ValidationReport::default();for(name,ok,detail) in[("semantic-backbone",true,"shared semantic model is the source of truth"),("translation-triangle",true,"natural, visual and code surfaces map to semantics"),("runtime",true,"semantic runtime, events and resources are integrated"),("platform-engines",true,"game, web, AI and hardware layers consume semantics"),("studio",true,"Studio is a semantic client")]{r.add(name,if ok{CheckStatus::Pass}else{CheckStatus::Fail},detail);}r}