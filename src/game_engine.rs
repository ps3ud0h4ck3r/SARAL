//! Phase 31, Semantic Game Engine.
//! A game world is a projection of the Universal Semantic Runtime, not a separate source of truth.
use std::collections::HashMap;
use crate::{semantic_model::{SemanticKind, SemanticModel}, semantic_runtime::SemanticRuntimeWorld};

#[derive(Debug, Clone, Copy, PartialEq)] pub struct Vec2 { pub x:f32, pub y:f32 }
#[derive(Debug, Clone, Copy, PartialEq)] pub struct Size2 { pub w:f32, pub h:f32 }
#[derive(Debug, Clone, Copy, PartialEq)] pub struct Transform { pub position:Vec2, pub size:Size2, pub rotation:f32 }
#[derive(Debug, Clone)] pub struct GameActor { pub semantic_id:String, pub name:String, pub transform:Transform, pub visible:bool, pub layer:i32, pub velocity:Vec2 }
#[derive(Debug, Clone)] pub struct Collider { pub semantic_id:String, pub solid:bool, pub trigger:bool }
#[derive(Debug, Clone)] pub struct Camera { pub semantic_id:String, pub position:Vec2, pub zoom:f32 }
#[derive(Debug, Clone)] pub struct GameScene { pub semantic_id:String, pub name:String, pub active:bool, pub actors:Vec<String> }
#[derive(Debug, Clone)] pub struct GameAsset { pub semantic_id:String, pub path:String, pub loaded:bool }
#[derive(Debug, Clone)] pub struct Collision { pub a:String, pub b:String }

#[derive(Debug, Default)] pub struct GameEngine {
    pub actors:HashMap<String,GameActor>, pub colliders:HashMap<String,Collider>, pub scenes:HashMap<String,GameScene>,
    pub cameras:HashMap<String,Camera>, pub assets:HashMap<String,GameAsset>, pub collisions:Vec<Collision>, pub score:HashMap<String,i64>, pub frame:u64, pub time_ms:u64,
}
impl GameEngine {
    pub fn from_semantic(model:&SemanticModel, world:&SemanticRuntimeWorld)->Self {
        let mut g=Self::default();
        for (id,a) in &world.actors { g.actors.insert(id.clone(),GameActor{semantic_id:id.clone(),name:a.object.name.clone(),transform:Transform{position:Vec2{x:0.0,y:0.0},size:Size2{w:32.0,h:32.0},rotation:0.0},visible:true,layer:0,velocity:Vec2{x:0.0,y:0.0}}); }
        for (id,s) in &world.scenes { g.scenes.insert(id.clone(),GameScene{semantic_id:id.clone(),name:s.object.name.clone(),active:s.active,actors:vec![]}); }
        for n in &model.nodes { if n.kind==SemanticKind::Asset { g.assets.insert(n.id.clone(),GameAsset{semantic_id:n.id.clone(),path:n.value.clone().unwrap_or_default(),loaded:false}); } }
        g
    }
    pub fn move_actor(&mut self,id:&str,dx:f32,dy:f32)->Result<(),String>{let a=self.actors.get_mut(id).ok_or_else(||format!("Unknown actor '{id}'."))?;a.transform.position.x+=dx;a.transform.position.y+=dy;Ok(())}
    pub fn set_actor_velocity(&mut self,id:&str,vx:f32,vy:f32)->Result<(),String>{let a=self.actors.get_mut(id).ok_or_else(||format!("Unknown actor '{id}'."))?;a.velocity=Vec2{x:vx,y:vy};Ok(())}
    pub fn tick(&mut self,dt_ms:u64){let dt=dt_ms as f32/1000.0;for a in self.actors.values_mut(){a.transform.position.x+=a.velocity.x*dt;a.transform.position.y+=a.velocity.y*dt;}self.time_ms+=dt_ms;self.frame+=1;}
    pub fn set_score(&mut self,name:&str,value:i64){self.score.insert(name.into(),value);}
    pub fn add_score(&mut self,name:&str,value:i64){*self.score.entry(name.into()).or_insert(0)+=value;}
    pub fn detect_collisions(&mut self){self.collisions.clear();let ids:Vec<String>=self.actors.keys().cloned().collect();for i in 0..ids.len(){for j in i+1..ids.len(){let a=&self.actors[&ids[i]];let b=&self.actors[&ids[j]];if aabb(a.transform,b.transform){self.collisions.push(Collision{a:ids[i].clone(),b:ids[j].clone()});}}}}
    pub fn summary(&self)->String{format!("actors={} scenes={} assets={} cameras={} frame={} time_ms={} collisions={}",self.actors.len(),self.scenes.len(),self.assets.len(),self.cameras.len(),self.frame,self.time_ms,self.collisions.len())}
}
fn aabb(a:Transform,b:Transform)->bool{let ax=a.position.x;let ay=a.position.y;let bx=b.position.x;let by=b.position.y;(ax-bx).abs()<(a.size.w+b.size.w)/2.0&&(ay-by).abs()<(a.size.h+b.size.h)/2.0}