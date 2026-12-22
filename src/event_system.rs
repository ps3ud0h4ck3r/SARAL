//! Phase 28, Unified Event System.
//! One event contract for input, timers, collisions, network, devices, AI, assets, and user events.
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventKind { Start, Input, Collision, Timer, Network, Device, Sensor, Ai, Asset, Scene, Actor, User, Custom }

#[derive(Debug, Clone)]
pub struct EventEnvelope {
    pub id: u64,
    pub semantic_id: String,
    pub kind: EventKind,
    pub name: String,
    pub payload: HashMap<String, String>,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone)]
pub struct Subscription {
    pub semantic_id: String,
    pub kind: Option<EventKind>,
    pub name: Option<String>,
    pub once: bool,
    pub priority: i32,
}

#[derive(Debug, Default)]
pub struct EventSystem {
    pub now_ms: u64,
    next_id: u64,
    queue: VecDeque<EventEnvelope>,
    timers: Vec<(u64, EventEnvelope)>,
    subscriptions: Vec<Subscription>,
    pub history: Vec<EventEnvelope>,
}

impl EventSystem {
    pub fn new() -> Self { Self { next_id: 1, ..Default::default() } }
    pub fn subscribe(&mut self, subscription: Subscription) { self.subscriptions.push(subscription); self.subscriptions.sort_by(|a,b| b.priority.cmp(&a.priority)); }
    pub fn emit(&mut self, semantic_id: impl Into<String>, kind: EventKind, name: impl Into<String>, payload: HashMap<String,String>) -> u64 {
        let id = self.next_id; self.next_id += 1;
        self.queue.push_back(EventEnvelope { id, semantic_id: semantic_id.into(), kind, name: name.into(), payload, timestamp_ms: self.now_ms }); id
    }
    pub fn schedule(&mut self, delay_ms: u64, semantic_id: impl Into<String>, name: impl Into<String>, payload: HashMap<String,String>) -> u64 {
        let id = self.next_id; self.next_id += 1; let at = self.now_ms.saturating_add(delay_ms);
        self.timers.push((at, EventEnvelope { id, semantic_id: semantic_id.into(), kind: EventKind::Timer, name: name.into(), payload, timestamp_ms: at })); id
    }
    pub fn advance(&mut self, elapsed_ms: u64) {
        self.now_ms = self.now_ms.saturating_add(elapsed_ms); let mut ready = Vec::new();
        self.timers.retain(|(at,event)| { if *at <= self.now_ms { ready.push(event.clone()); false } else { true } }); for event in ready { self.queue.push_back(event); }
    }
    pub fn dispatch(&mut self) -> Vec<(EventEnvelope, Vec<String>)> {
        let mut delivered=Vec::new();
        while let Some(event)=self.queue.pop_front() {
            let matches:Vec<Subscription>=self.subscriptions.iter().filter(|s|(s.kind.is_none()||s.kind.as_ref()==Some(&event.kind))&&(s.name.is_none()||s.name.as_deref()==Some(event.name.as_str()))).cloned().collect();
            let ids=matches.iter().map(|s|s.semantic_id.clone()).collect::<Vec<_>>();
            for sub in matches { if sub.once { self.subscriptions.retain(|s|!(s.semantic_id==sub.semantic_id&&s.name==sub.name&&s.kind==sub.kind)); } }
            self.history.push(event.clone()); delivered.push((event,ids));
        } delivered
    }
    pub fn pending(&self)->usize{self.queue.len()+self.timers.len()}
    pub fn subscription_count(&self)->usize{self.subscriptions.len()}
}