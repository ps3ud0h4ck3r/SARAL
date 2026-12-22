//! Phase 36, SARAL Classroom and Education Platform.
//! The classroom layer orchestrates policy, learner experience, assignments and progress,
//! while project meaning remains owned by the semantic backbone.
use std::collections::HashMap;
#[derive(Debug,Clone,PartialEq,Eq)] pub enum LearnerMode{Learn,Create,Developer}
#[derive(Debug,Clone)] pub struct ClassroomPolicy{pub internet:bool,pub ai:bool,pub packages:String,pub file_access:String,pub publishing:bool,pub hardware:bool,pub external_processes:bool}
impl Default for ClassroomPolicy{fn default()->Self{Self{internet:false,ai:false,packages:"approved-only".into(),file_access:"project-only".into(),publishing:false,hardware:false,external_processes:false}}}
#[derive(Debug,Clone)] pub struct Assignment{pub id:String,pub title:String,pub objective:String,pub class_level:u8,pub required_nodes:Vec<String>,pub completed:bool}
#[derive(Debug,Clone)] pub struct LearnerProfile{pub learner_id:String,pub class_level:u8,pub confidence:String,pub mode:LearnerMode,pub progress:HashMap<String,u8>}
#[derive(Debug,Default)] pub struct ClassroomState{pub policy:ClassroomPolicy,pub learners:HashMap<String,LearnerProfile>,pub assignments:HashMap<String,Assignment>,pub active_assignment:Option<String>}
impl ClassroomState{
 pub fn new(policy:ClassroomPolicy)->Self{Self{policy,..Self::default()}}
 pub fn enroll(&mut self,learner_id:&str,class_level:u8,confidence:&str){let mode=if class_level<=6{LearnerMode::Learn}else if class_level<=8{LearnerMode::Create}else{LearnerMode::Developer};self.learners.insert(learner_id.into(),LearnerProfile{learner_id:learner_id.into(),class_level,confidence:confidence.into(),mode,progress:HashMap::new()});}
 pub fn add_assignment(&mut self,id:&str,title:&str,objective:&str,class_level:u8,required_nodes:Vec<String>){self.assignments.insert(id.into(),Assignment{id:id.into(),title:title.into(),objective:objective.into(),class_level,required_nodes,completed:false});}
 pub fn complete_assignment(&mut self,learner_id:&str,assignment_id:&str)->Result<(),String>{if !self.learners.contains_key(learner_id){return Err("learner is not enrolled".into())}let a=self.assignments.get_mut(assignment_id).ok_or("assignment not found")?;a.completed=true;if let Some(l)=self.learners.get_mut(learner_id){l.progress.insert(assignment_id.into(),100);}Ok(())}
 pub fn can(&self,capability:&str)->bool{match capability{"internet"=>self.policy.internet,"ai"=>self.policy.ai,"publishing"=>self.policy.publishing,"hardware"=>self.policy.hardware,"external_processes"=>self.policy.external_processes,_=>true}}
 pub fn summary(&self)->String{format!("learners={} assignments={} active={} internet={} ai={} hardware={}",self.learners.len(),self.assignments.len(),self.active_assignment.as_deref().unwrap_or("none"),self.policy.internet,self.policy.ai,self.policy.hardware)}
}