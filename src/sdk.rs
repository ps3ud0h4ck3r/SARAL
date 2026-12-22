//! Phase 39, SDK, documentation and package ecosystem contracts.
use std::collections::HashMap;
#[derive(Debug, Clone)] pub struct PackageManifest { pub name:String,pub version:String,pub description:String,pub entry:String,pub permissions:Vec<String>,pub semantic_extensions:Vec<String> }
#[derive(Debug, Clone)] pub struct SdkExtension { pub name:String,pub version:String,pub capabilities:Vec<String>,pub semantic_kinds:Vec<String> }
#[derive(Debug, Default)] pub struct PackageRegistry { pub packages:HashMap<String,PackageManifest>,pub extensions:HashMap<String,SdkExtension> }
impl PackageRegistry {
 pub fn publish(&mut self,m:PackageManifest)->Result<(),String>{if self.packages.contains_key(&m.name){return Err("package already exists".into())}self.packages.insert(m.name.clone(),m);Ok(())}
 pub fn install(&self,name:&str)->Result<&PackageManifest,String>{self.packages.get(name).ok_or_else(||"package not found".into())}
 pub fn register_extension(&mut self,e:SdkExtension){self.extensions.insert(e.name.clone(),e);}
 pub fn summary(&self)->String{format!("packages={} extensions={}",self.packages.len(),self.extensions.len())}
}
pub const DOCUMENTATION_SECTIONS:&[&str]=&["language","semantic-model","runtime","studio","classroom","packages","sdk","security","deployment"];