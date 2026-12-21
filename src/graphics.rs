use minifb::{Key, Window, WindowOptions};
use std::thread;
use std::time::Duration;

pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;

pub enum Command {
    Circle {
        radius: usize,
        x: usize,
        y: usize,
    },
    Rectangle {
        width: usize,
        height: usize,
        x: usize,
        y: usize,
    },
}

pub struct Runtime {
    window: Window,
    buffer: Vec<u32>,
}

impl Runtime {
    pub fn new() -> Result<Self, String> {
        let window = Window::new("SARAL", WIDTH, HEIGHT, WindowOptions::default())
            .map_err(|e| format!("Could not open graphics window: {}", e))?;
        Ok(Self {
            window,
            buffer: vec![0u32; WIDTH * HEIGHT],
        })
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0);
    }

    pub fn draw(&mut self, command: Command) {
        match command {
            Command::Circle { radius, x, y } => draw_circle(&mut self.buffer, radius, x, y),
            Command::Rectangle {
                width,
                height,
                x,
                y,
            } => draw_rectangle(&mut self.buffer, width, height, x, y),
        }
    }

    pub fn key_pressed(&mut self, name: &str) -> Result<bool, String> {
        self.window.update();
        let key = match name.to_uppercase().as_str() {
            "LEFT" => Key::Left,
            "RIGHT" => Key::Right,
            "UP" => Key::Up,
            "DOWN" => Key::Down,
            "SPACE" => Key::Space,
            "ENTER" => Key::Enter,
            "ESC" | "ESCAPE" => Key::Escape,
            "A" => Key::A,
            "B" => Key::B,
            "C" => Key::C,
            "D" => Key::D,
            "W" => Key::W,
            "S" => Key::S,
            "E" => Key::E,
            "Q" => Key::Q,
            _ => return Err(format!("Unknown key '{}'", name)),
        };
        Ok(self.window.is_key_down(key))
    }

    pub fn present(&mut self) -> Result<(), String> {
        if !self.window.is_open() || self.window.is_key_down(Key::Escape) {
            return Err("Graphics window was closed".into());
        }
        self.window
            .update_with_buffer(&self.buffer, WIDTH, HEIGHT)
            .map_err(|e| format!("Could not update graphics window: {}", e))
    }

    pub fn wait(&mut self, milliseconds: u64) -> Result<(), String> {
        self.present()?;
        thread::sleep(Duration::from_millis(milliseconds));
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), String> {
        if self.window.is_open() && !self.window.is_key_down(Key::Escape) {
            self.present()?;
        }
        Ok(())
    }
}

pub fn show(commands: &[Command]) -> Result<(), String> {
    if commands.is_empty() {
        return Ok(());
    }
    let mut runtime = Runtime::new()?;
    for command in commands {
        runtime.draw(match command {
            Command::Circle { radius, x, y } => Command::Circle {
                radius: *radius,
                x: *x,
                y: *y,
            },
            Command::Rectangle {
                width,
                height,
                x,
                y,
            } => Command::Rectangle {
                width: *width,
                height: *height,
                x: *x,
                y: *y,
            },
        });
    }
    while runtime.window.is_open() && !runtime.window.is_key_down(Key::Escape) {
        runtime.present()?;
    }
    Ok(())
}

fn draw_circle(buffer: &mut [u32], radius: usize, x: usize, y: usize) {
    let cx = x.min(WIDTH.saturating_sub(1)) as i32;
    let cy = y.min(HEIGHT.saturating_sub(1)) as i32;
    let r = radius.min(WIDTH.min(HEIGHT) / 2) as i32;
    let r2 = r * r;
    for py in (cy - r)..=(cy + r) {
        for px in (cx - r)..=(cx + r) {
            if (px - cx) * (px - cx) + (py - cy) * (py - cy) <= r2
                && px >= 0
                && py >= 0
                && (px as usize) < WIDTH
                && (py as usize) < HEIGHT
            {
                buffer[py as usize * WIDTH + px as usize] = 0x00FFAA;
            }
        }
    }
}

fn draw_rectangle(buffer: &mut [u32], width: usize, height: usize, x: usize, y: usize) {
    let w = width.min(WIDTH);
    let h = height.min(HEIGHT);
    let left = x.saturating_sub(w / 2).min(WIDTH.saturating_sub(w));
    let top = y.saturating_sub(h / 2).min(HEIGHT.saturating_sub(h));
    for py in top..top + h {
        for px in left..left + w {
            buffer[py * WIDTH + px] = 0x0066FF;
        }
    }
}
