//! Phase 29, Universal Asset and Resource System.
//! Resources have stable semantic identities and explicit lifecycle states.
use std::collections::HashMap;
#[derive(Debug, Clone, PartialEq, Eq)] pub enum ResourceKind { Image, Sound, Font, Data, Model, Video, Script, Package, File, Unknown }
#[derive(Debug, Clone, PartialEq, Eq)] pub enum ResourceState { Declared, Loading, Loaded, Failed, Unloaded }
#[derive(Debug, Clone)] pub struct Resource { pub semantic_id:String, pub name:String, pub kind:ResourceKind, pub location:Option<String>, pub state:ResourceState, pub size_bytes:Option<u64>, pub metadata:HashMap<String,String> }
#[derive(Debug, Default)] pub struct ResourceSystem { pub resources:HashMap<String,Resource>, pub aliases:HashMap<String,String>, pub total_loaded_bytes:u64 }
impl ResourceSystem {
 pub fn declare(&mut self,semantic_id:impl Into<String>,name:impl Into<String>,kind:ResourceKind,location:Option<String>){let id=semantic_id.into();self.resources.insert(id.clone(),Resource{semantic_id:id,name:name.into(),kind,location,state:ResourceState::Declared,size_bytes:None,metadata:HashMap::new()});}
 pub fn alias(&mut self,alias:impl Into<String>,semantic_id:impl Into<String>){self.aliases.insert(alias.into(),semantic_id.into());}
 pub fn resolve(&self,key:&str)->Option<&Resource>{let id=self.aliases.get(key).map(String::as_str).unwrap_or(key);self.resources.get(id)}
 pub fn load(&mut self,key:&str,size_bytes:u64)->Result<(),String>{let id=self.aliases.get(key).cloned().unwrap_or_else(||key.to_string());let r=self.resources.get_mut(&id).ok_or_else(||format!("Unknown resource '{key}'."))?;if let Some(old)=r.size_bytes{self.total_loaded_bytes=self.total_loaded_bytes.saturating_sub(old);}r.state=ResourceState::Loaded;r.size_bytes=Some(size_bytes);self.total_loaded_bytes=self.total_loaded_bytes.saturating_add(size_bytes);Ok(())}
 pub fn fail(&mut self,key:&str,reason:impl Into<String>)->Result<(),String>{let id=self.aliases.get(key).cloned().unwrap_or_else(||key.to_string());let r=self.resources.get_mut(&id).ok_or_else(||format!("Unknown resource '{key}'."))?;r.state=ResourceState::Failed;r.metadata.insert("error".into(),reason.into());Ok(())}
 pub fn unload(&mut self,key:&str)->Result<(),String>{let id=self.aliases.get(key).cloned().unwrap_or_else(||key.to_string());let r=self.resources.get_mut(&id).ok_or_else(||format!("Unknown resource '{key}'."))?;if let Some(size)=r.size_bytes.take(){self.total_loaded_bytes=self.total_loaded_bytes.saturating_sub(size);}r.state=ResourceState::Unloaded;Ok(())}
 pub fn loaded(&self)->usize{self.resources.values().filter(|r|r.state==ResourceState::Loaded).count()}
}