//! Phase 4, Linux runtime foundation.
//! Owns deterministic frame timing and a sandboxed workspace boundary for SARAL programs.

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub target_fps: u32,
    pub workspace: PathBuf,
    pub max_frame_delta: Duration,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            target_fps: 60,
            workspace: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            max_frame_delta: Duration::from_millis(250),
        }
    }
}

impl RuntimeConfig {
    pub fn frame_duration(&self) -> Duration {
        let fps = self.target_fps.max(1) as u64;
        Duration::from_nanos(1_000_000_000u64 / fps)
    }
}

#[derive(Debug)]
pub struct Runtime {
    config: RuntimeConfig,
    started: Instant,
    last_frame: Instant,
    frame: u64,
    delta: Duration,
}

impl Runtime {
    pub fn new(config: RuntimeConfig) -> Self {
        let now = Instant::now();
        Self {
            config,
            started: now,
            last_frame: now,
            frame: 0,
            delta: Duration::ZERO,
        }
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        self.delta = now
            .duration_since(self.last_frame)
            .min(self.config.max_frame_delta);
        self.last_frame = now;
        self.frame += 1;
    }

    pub fn sleep_to_next_frame(&self, frame_started: Instant) {
        let frame_time = self.config.frame_duration();
        if let Some(remaining) = frame_time.checked_sub(frame_started.elapsed()) {
            thread::sleep(remaining);
        }
    }

    pub fn frame(&self) -> u64 { self.frame }
    pub fn delta(&self) -> Duration { self.delta }
    pub fn elapsed(&self) -> Duration { self.started.elapsed() }
    pub fn config(&self) -> &RuntimeConfig { &self.config }

    pub fn workspace_path(&self, relative: impl AsRef<Path>) -> Result<PathBuf, String> {
        let relative = relative.as_ref();
        if relative.is_absolute() {
            return Err("Runtime workspace paths must be relative.".into());
        }
        if relative.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
            return Err("Runtime workspace path cannot escape the project workspace.".into());
        }
        Ok(self.config.workspace.join(relative))
    }

    pub fn read_workspace(&self, relative: impl AsRef<Path>) -> Result<String, String> {
        let path = self.workspace_path(relative)?;
        fs::read_to_string(&path)
            .map_err(|e| format!("Could not read workspace file '{}': {}", path.display(), e))
    }

    pub fn write_workspace(&self, relative: impl AsRef<Path>, contents: &str) -> Result<(), String> {
        let path = self.workspace_path(relative)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Could not create workspace directory: {}", e))?;
        }
        fs::write(&path, contents)
            .map_err(|e| format!("Could not write workspace file '{}': {}", path.display(), e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_ticks_and_clamps_delta() {
        let mut runtime = Runtime::new(RuntimeConfig {
            target_fps: 60,
            workspace: std::env::temp_dir(),
            max_frame_delta: Duration::from_millis(1),
        });
        runtime.tick();
        assert_eq!(runtime.frame(), 1);
        assert!(runtime.delta() <= Duration::from_millis(1));
    }

    #[test]
    fn workspace_rejects_escape_paths() {
        let runtime = Runtime::new(RuntimeConfig::default());
        assert!(runtime.workspace_path("../outside.txt").is_err());

        let absolute_outside = if cfg!(windows) {
            PathBuf::from("C:\\outside.txt")
        } else {
            PathBuf::from("/tmp/outside.txt")
        };
        assert!(runtime.workspace_path(absolute_outside).is_err());
    }

    #[test]
    fn workspace_round_trip() {
        let workspace = std::env::temp_dir().join(format!("saral-runtime-{}", std::process::id()));
        let runtime = Runtime::new(RuntimeConfig { workspace: workspace.clone(), ..RuntimeConfig::default() });
        runtime.write_workspace("state/test.txt", "SARAL").unwrap();
        assert_eq!(runtime.read_workspace("state/test.txt").unwrap(), "SARAL");
        let _ = fs::remove_dir_all(workspace);
    }
}
