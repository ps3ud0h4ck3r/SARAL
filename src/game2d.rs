//! L6, Linux 2D game runtime.
//! Student-facing game concepts map to actors, scenes, collisions and a camera.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size2 { pub width: f32, pub height: f32 }

#[derive(Debug, Clone)]
pub struct Actor {
    pub name: String,
    pub position: Vec2,
    pub size: Size2,
    pub velocity: Vec2,
    pub visible: bool,
}

impl Actor {
    pub fn new(name: impl Into<String>, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            name: name.into(),
            position: Vec2 { x, y },
            size: Size2 { width, height },
            velocity: Vec2 { x: 0.0, y: 0.0 },
            visible: true,
        }
    }

    pub fn overlaps(&self, other: &Actor) -> bool {
        let dx = (self.position.x - other.position.x).abs();
        let dy = (self.position.y - other.position.y).abs();
        dx < (self.size.width + other.size.width) / 2.0
            && dy < (self.size.height + other.size.height) / 2.0
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub position: Vec2,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self { position: Vec2 { x: 0.0, y: 0.0 }, zoom: 1.0 }
    }
}

#[derive(Debug, Default)]
pub struct GameWorld {
    actors: HashMap<String, Actor>,
    camera: Camera,
    frame: u64,
    elapsed_ms: u64,
    score: i64,
}

impl GameWorld {
    pub fn add_actor(&mut self, actor: Actor) {
        self.actors.insert(actor.name.clone(), actor);
    }

    pub fn actor(&self, name: &str) -> Option<&Actor> { self.actors.get(name) }
    pub fn actor_mut(&mut self, name: &str) -> Option<&mut Actor> { self.actors.get_mut(name) }

    pub fn move_actor(&mut self, name: &str, dx: f32, dy: f32) -> Result<(), String> {
        let actor = self.actors.get_mut(name)
            .ok_or_else(|| format!("Unknown actor '{}'.", name))?;
        actor.position.x += dx;
        actor.position.y += dy;
        Ok(())
    }

    pub fn set_velocity(&mut self, name: &str, x: f32, y: f32) -> Result<(), String> {
        let actor = self.actors.get_mut(name)
            .ok_or_else(|| format!("Unknown actor '{}'.", name))?;
        actor.velocity = Vec2 { x, y };
        Ok(())
    }

    pub fn tick(&mut self, delta_ms: u64) {
        let dt = delta_ms as f32 / 1000.0;
        for actor in self.actors.values_mut() {
            actor.position.x += actor.velocity.x * dt;
            actor.position.y += actor.velocity.y * dt;
        }
        self.elapsed_ms += delta_ms;
        self.frame += 1;
    }

    pub fn collides(&self, first: &str, second: &str) -> Result<bool, String> {
        let a = self.actor(first).ok_or_else(|| format!("Unknown actor '{}'.", first))?;
        let b = self.actor(second).ok_or_else(|| format!("Unknown actor '{}'.", second))?;
        Ok(a.overlaps(b))
    }

    pub fn add_score(&mut self, points: i64) { self.score += points; }
    pub fn score(&self) -> i64 { self.score }
    pub fn frame(&self) -> u64 { self.frame }
    pub fn elapsed_ms(&self) -> u64 { self.elapsed_ms }
    pub fn camera(&self) -> Camera { self.camera }
    pub fn set_camera(&mut self, camera: Camera) { self.camera = camera; }
    pub fn actor_count(&self) -> usize { self.actors.len() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actors_move_with_time() {
        let mut game = GameWorld::default();
        game.add_actor(Actor::new("player", 0.0, 0.0, 32.0, 32.0));
        game.set_velocity("player", 100.0, 0.0).unwrap();
        game.tick(500);
        assert_eq!(game.actor("player").unwrap().position.x, 50.0);
    }

    #[test]
    fn collision_detection_works() {
        let mut game = GameWorld::default();
        game.add_actor(Actor::new("player", 100.0, 100.0, 32.0, 32.0));
        game.add_actor(Actor::new("coin", 110.0, 100.0, 16.0, 16.0));
        assert!(game.collides("player", "coin").unwrap());
    }
}
