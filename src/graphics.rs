use minifb::{Key, KeyRepeat, MouseButton, Window, WindowOptions};
use std::thread;
use std::time::Duration;
use std::collections::HashMap;
use image::GenericImageView;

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
    sprites: HashMap<String, SpriteAsset>,
    background: Option<SpriteAsset>,
    last_left_mouse: bool,
    last_click: bool,
}

#[derive(Clone)]
pub struct SpriteAsset {
    width: usize,
    height: usize,
    pixels: Vec<u32>,
}

impl Runtime {
    pub fn new() -> Result<Self, String> {
        let window = Window::new("SARAL", WIDTH, HEIGHT, WindowOptions::default())
            .map_err(|e| format!("Could not open graphics window: {}", e))?;
        Ok(Self {
            window,
            buffer: vec![0u32; WIDTH * HEIGHT],
            sprites: HashMap::new(),
            background: None,
            last_left_mouse: false,
            last_click: false,
        })
    }

    pub fn clear(&mut self) {
        if let Some(bg) = &self.background { blit(&mut self.buffer, bg, WIDTH / 2, HEIGHT / 2); }
        else { self.buffer.fill(0); }
    }

    pub fn load_sprite(&mut self, name: &str, path: &str) -> Result<(), String> {
        self.sprites.insert(name.to_string(), load_image(path)?);
        Ok(())
    }

    pub fn set_background(&mut self, path: &str) -> Result<(), String> {
        self.background = Some(load_image(path)?);
        Ok(())
    }

    pub fn draw_sprite(&mut self, name: &str, x: usize, y: usize) -> Result<(), String> {
        let asset = self.sprites.get(name).ok_or_else(|| format!("Unknown sprite '{}'", name))?;
        blit(&mut self.buffer, asset, x, y);
        Ok(())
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

    pub fn key_just_pressed(&self, name: &str) -> Result<bool, String> {
        let key = match name.to_uppercase().as_str() {
            "LEFT" => Key::Left, "RIGHT" => Key::Right, "UP" => Key::Up, "DOWN" => Key::Down,
            "SPACE" => Key::Space, "ENTER" => Key::Enter, "ESC" | "ESCAPE" => Key::Escape,
            "A" => Key::A, "B" => Key::B, "C" => Key::C, "D" => Key::D, "W" => Key::W,
            "S" => Key::S, "E" => Key::E, "Q" => Key::Q,
            _ => return Err(format!("Unknown key '{}'", name)),
        };
        Ok(self.window.is_key_pressed(key, KeyRepeat::No))
    }

    pub fn mouse_clicked(&self) -> bool {
        self.last_click
    }

    pub fn poll(&mut self) -> Result<(), String> {
        if !self.window.is_open() || self.window.is_key_down(Key::Escape) {
            return Err("Graphics window was closed".into());
        }
        self.window
            .update_with_buffer(&self.buffer, WIDTH, HEIGHT)
            .map_err(|e| format!("Could not update graphics window: {}", e))?;
        let current = self.window.get_mouse_down(MouseButton::Left);
        self.last_click = current && !self.last_left_mouse;
        self.last_left_mouse = current;
        Ok(())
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

fn load_image(path: &str) -> Result<SpriteAsset, String> {
    let image = image::open(path).map_err(|e| format!("Could not load image '{}': {}", path, e))?.to_rgba8();
    let (w,h) = image.dimensions();
    let pixels = image.pixels().map(|p| { let [r,g,b,a] = p.0; ((a as u32)<<24)|((r as u32)<<16)|((g as u32)<<8)|b as u32 }).collect();
    Ok(SpriteAsset { width:w as usize, height:h as usize, pixels })
}

fn blit(buffer: &mut [u32], asset: &SpriteAsset, cx: usize, cy: usize) {
    let left=cx.saturating_sub(asset.width/2); let top=cy.saturating_sub(asset.height/2);
    for sy in 0..asset.height { let dy=top+sy; if dy>=HEIGHT {continue;} for sx in 0..asset.width { let dx=left+sx; if dx>=WIDTH {continue;} let p=asset.pixels[sy*asset.width+sx]; if (p>>24)&255 != 0 { buffer[dy*WIDTH+dx]=p; } } }
}
