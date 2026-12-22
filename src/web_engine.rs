//! Phase 32, Semantic Web and App Engine.
//! Provides one semantic model for websites, apps, APIs, data and UI.
use std::collections::HashMap;
use crate::semantic_model::{SemanticKind,SemanticModel};
#[derive(Debug,Clone)] pub enum UiNodeKind{Page,Text,Button,Image,Input,List,Container,Component,Unknown}
#[derive(Debug,Clone)] pub struct UiNode{pub semantic_id:String,pub kind:UiNodeKind,pub name:String,pub children:Vec<String>,pub props:HashMap<String,String>}
#[derive(Debug,Clone)] pub struct Route{pub semantic_id:String,pub path:String,pub page:String}
#[derive(Debug,Clone)] pub struct ApiEndpoint{pub semantic_id:String,pub method:String,pub path:String,pub handler:String}
#[derive(Debug,Clone)] pub struct DataStore{pub semantic_id:String,pub name:String,pub rows:Vec<HashMap<String,String>>}
#[derive(Debug,Default)] pub struct WebAppEngine{pub nodes:HashMap<String,UiNode>,pub routes:Vec<Route>,pub apis:Vec<ApiEndpoint>,pub stores:HashMap<String,DataStore>,pub state:HashMap<String,String>}
impl WebAppEngine{
 pub fn from_semantic(model:&SemanticModel)->Self{let mut e=Self::default();for n in &model.nodes{match n.kind{SemanticKind::Scene=>{e.routes.push(Route{semantic_id:n.id.clone(),path:format!("/{}",n.name.clone().unwrap_or_else(||"page".into()).to_lowercase().replace(' ','-')),page:n.name.clone().unwrap_or_else(||"Page".into())});},SemanticKind::Asset=>{},SemanticKind::Variable=>{e.state.insert(n.name.clone().unwrap_or_default(),n.value.clone().unwrap_or_default());},_=>{}}}e}
 pub fn add_ui(&mut self,node:UiNode){self.nodes.insert(node.semantic_id.clone(),node);}
 pub fn navigate(&self,path:&str)->Option<&Route>{self.routes.iter().find(|r|r.path==path)}
 pub fn set_state(&mut self,key:&str,value:&str){self.state.insert(key.into(),value.into());}
 pub fn call_api(&self,method:&str,path:&str)->Option<&ApiEndpoint>{self.apis.iter().find(|a|a.method.eq_ignore_ascii_case(method)&&a.path==path)}
 pub fn add_row(&mut self,store:&str,row:HashMap<String,String>)->Result<(),String>{self.stores.get_mut(store).ok_or_else(||format!("Unknown data store '{store}'."))?.rows.push(row);Ok(())}
 pub fn summary(&self)->String{format!("ui_nodes={} routes={} apis={} stores={} state={}",self.nodes.len(),self.routes.len(),self.apis.len(),self.stores.len(),self.state.len())}
}