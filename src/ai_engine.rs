//! Phase 33, Semantic AI Development System.
//! AI operates on semantic meaning and produces proposals, never uncontrolled source rewrites.
use std::collections::HashMap;
use crate::semantic_model::{SemanticKind,SemanticModel};
#[derive(Debug,Clone,PartialEq,Eq)] pub enum AiStatus{Pending,Running,Completed,Failed}
#[derive(Debug,Clone)] pub struct AiTask{pub id:String,pub intent:String,pub status:AiStatus,pub input:Option<String>,pub output:Option<String>}
#[derive(Debug,Clone)] pub struct SemanticProposal{pub target_node:String,pub property:String,pub old_value:Option<String>,pub new_value:String,pub reason:String}
#[derive(Debug,Default)] pub struct AiEngine{pub tasks:HashMap<String,AiTask>,pub proposals:Vec<SemanticProposal>,pub memory:Vec<String>}
impl AiEngine{
 pub fn from_semantic(model:&SemanticModel)->Self{let mut e=Self::default();for n in &model.nodes{if n.kind==SemanticKind::AiOperation{e.tasks.insert(n.id.clone(),AiTask{id:n.id.clone(),intent:n.intent.clone(),status:AiStatus::Pending,input:n.value.clone(),output:None});}}e}
 pub fn start(&mut self,id:&str)->Result<(),String>{let t=self.tasks.get_mut(id).ok_or_else(||format!("Unknown AI task '{id}'."))?;t.status=AiStatus::Running;Ok(())}
 pub fn complete(&mut self,id:&str,out:&str)->Result<(),String>{let t=self.tasks.get_mut(id).ok_or_else(||format!("Unknown AI task '{id}'."))?;t.status=AiStatus::Completed;t.output=Some(out.into());Ok(())}
 pub fn propose(&mut self,target:&str,property:&str,old:Option<String>,new_value:&str,reason:&str){self.proposals.push(SemanticProposal{target_node:target.into(),property:property.into(),old_value:old,new_value:new_value.into(),reason:reason.into()});}
 pub fn context(&self,model:&SemanticModel,focus:Option<&str>)->String{model.ai_context(focus)}
 pub fn remember(&mut self,text:&str){self.memory.push(text.into());}
 pub fn summary(&self)->String{format!("tasks={} proposals={} memory={}",self.tasks.len(),self.proposals.len(),self.memory.len())}
}