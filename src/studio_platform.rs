//! Phase 35, SARAL Studio 1.0 platform contract.
//! The Studio is a client over the semantic backbone, never a competing source of truth.
use std::collections::HashMap;
#[derive(Debug,Clone,PartialEq,Eq)] pub enum StudioMode{Learn,Create,Developer}
#[derive(Debug,Clone,PartialEq,Eq)] pub enum Panel{Idea,Blocks,Code,Preview,Assets,Inspector,Problems,Output,Debugger,Packages,Build,Publish,AI}
#[derive(Debug,Clone)] pub struct StudioProject{pub name:String,pub entry:String,pub class_level:u8,pub confidence:String,pub mode:StudioMode,pub panels:Vec<Panel>}
#[derive(Debug,Default)] pub struct StudioState{pub project:Option<StudioProject>,pub active_panel:Option<Panel>,pub semantic_focus:Option<String>,pub surface_text:HashMap<String,String>,pub dirty:bool,pub running:bool}
impl StudioState{
 pub fn new()->Self{Self::default()}
 pub fn open_project(&mut self,name:&str,entry:&str,class_level:u8,confidence:&str){self.project=Some(StudioProject{name:name.into(),entry:entry.into(),class_level,confidence:confidence.into(),mode:default_mode(class_level),panels:panels_for(class_level)});self.dirty=false;}
 pub fn set_focus(&mut self,node_id:Option<String>){self.semantic_focus=node_id;}
 pub fn edit_surface(&mut self,surface:&str,text:&str){self.surface_text.insert(surface.into(),text.into());self.dirty=true;}
 pub fn start(&mut self){self.running=true;}
 pub fn stop(&mut self){self.running=false;}
 pub fn summary(&self)->String{match &self.project{Some(p)=>format!("project={} class={} mode={:?} panels={} focus={} dirty={} running={}",p.name,p.class_level,p.mode,p.panels.len(),self.semantic_focus.as_deref().unwrap_or("none"),self.dirty,self.running),None=>"no project".into()}}
}
fn default_mode(c:u8)->StudioMode{if c<=6{StudioMode::Learn}else if c<=8{StudioMode::Create}else{StudioMode::Developer}}
fn panels_for(c:u8)->Vec<Panel>{if c<=6{vec![Panel::Idea,Panel::Blocks,Panel::Preview,Panel::AI]}else if c<=8{vec![Panel::Idea,Panel::Blocks,Panel::Code,Panel::Preview,Panel::Assets,Panel::AI]}else{vec![Panel::Idea,Panel::Code,Panel::Blocks,Panel::Preview,Panel::Assets,Panel::Inspector,Panel::Problems,Panel::Output,Panel::Debugger,Panel::Packages,Panel::Build,Panel::Publish,Panel::AI]}}