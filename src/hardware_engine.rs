//! Phase 34, Semantic Hardware and IoT Engine.
//! Devices and sensors use the same event/action semantics as software projects.
use std::collections::HashMap;
use crate::{event_system::{EventKind,EventSystem},semantic_model::{SemanticKind,SemanticModel}};
#[derive(Debug,Clone,PartialEq,Eq)] pub enum DeviceType{Board,Sensor,Actuator,Display,Motor,Led,Button,Network,Unknown}
#[derive(Debug,Clone)] pub struct HardwareDevice{pub semantic_id:String,pub name:String,pub kind:DeviceType,pub connected:bool,pub pins:HashMap<String,String>,pub state:HashMap<String,String>}
#[derive(Debug,Default)] pub struct HardwareEngine{pub devices:HashMap<String,HardwareDevice>,pub events:EventSystem}
impl HardwareEngine{
 pub fn from_semantic(model:&SemanticModel)->Self{let mut h=Self{devices:HashMap::new(),events:EventSystem::new()};for n in &model.nodes{if n.kind==SemanticKind::Device{h.devices.insert(n.id.clone(),HardwareDevice{semantic_id:n.id.clone(),name:n.name.clone().unwrap_or_else(||"device".into()),kind:device_type(n),connected:false,pins:HashMap::new(),state:HashMap::new()});}}h}
 pub fn connect(&mut self,id:&str)->Result<(),String>{let d=self.devices.get_mut(id).ok_or_else(||format!("Unknown device '{id}'."))?;d.connected=true;self.events.emit(id,EventKind::Device,"device.connected",HashMap::new());Ok(())}
 pub fn write(&mut self,id:&str,key:&str,value:&str)->Result<(),String>{let d=self.devices.get_mut(id).ok_or_else(||format!("Unknown device '{id}'."))?;if !d.connected{return Err(format!("Device '{id}' is not connected."));}d.state.insert(key.into(),value.into());let mut p=HashMap::new();p.insert(key.into(),value.into());self.events.emit(id,EventKind::Device,"device.changed",p);Ok(())}
 pub fn read(&self,id:&str,key:&str)->Result<Option<&String>,String>{let d=self.devices.get(id).ok_or_else(||format!("Unknown device '{id}'."))?;Ok(d.state.get(key))}
 pub fn sensor_event(&mut self,id:&str,name:&str,value:&str){let mut p=HashMap::new();p.insert("value".into(),value.into());self.events.emit(id,EventKind::Sensor,name,p);}
 pub fn tick(&mut self,ms:u64)->Vec<(crate::event_system::EventEnvelope,Vec<String>)>{self.events.advance(ms);self.events.dispatch()}
 pub fn summary(&self)->String{format!("devices={} pending_events={} subscriptions={}",self.devices.len(),self.events.pending(),self.events.subscription_count())}
}
fn device_type(n:&crate::semantic_model::SemanticNode)->DeviceType{match n.properties.iter().find(|(k,_)|k=="device_type").map(|(_,v)|v.as_str()){Some("sensor")=>DeviceType::Sensor,Some("actuator")=>DeviceType::Actuator,Some("motor")=>DeviceType::Motor,Some("led")=>DeviceType::Led,Some("button")=>DeviceType::Button,Some("display")=>DeviceType::Display,Some("board")=>DeviceType::Board,Some("network")=>DeviceType::Network,_=>DeviceType::Unknown}}