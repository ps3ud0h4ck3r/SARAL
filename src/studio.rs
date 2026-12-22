//! SARAL Studio for Linux, L9.
//! A native, keyboard-driven project workspace over the same compiler/runtime.
//! This is deliberately small and dependable: project creation, source editing,
//! run/check/build commands, and a live output panel are the first Studio shell.

use minifb::{Key, KeyRepeat, Window, WindowOptions};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const WIDTH: usize = 1100;
const HEIGHT: usize = 700;

fn main() {
    let smoke = std::env::args().any(|arg| arg == "--smoke");
    let project = std::env::args().skip(1).find(|arg| arg != "--smoke").unwrap_or_else(|| "saral-project".into());
    let root = PathBuf::from(&project);
    fs::create_dir_all(&root).expect("could not create project directory");
    let source_path = root.join("main.srl");
    if !source_path.exists() {
        fs::write(&source_path, "SHOW \"Hello from SARAL Studio!\"\n").expect("could not create main.srl");
    }

    let mut window = Window::new("SARAL Studio", WIDTH, HEIGHT, WindowOptions::default())
        .expect("could not open SARAL Studio window");
    window.limit_update_rate(Some(Duration::from_micros(16_600)));

    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let mut source = fs::read_to_string(&source_path).unwrap_or_default();
    let mut output = String::from("Ready. F5 Run, F6 Check, F7 Build, Ctrl+S Save, Esc Quit.");
    let mut cursor = source.len();

    if smoke {
        draw(&mut buffer, &source, &output);
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).expect("render failed");
        return;
    }

    while window.is_open() && !window.is_key_down(Key::Escape) {
        if window.is_key_pressed(Key::F5, KeyRepeat::No) {
            save(&source_path, &source);
            output = run_cli(&root, "run");
        }
        if window.is_key_pressed(Key::F6, KeyRepeat::No) {
            save(&source_path, &source);
            output = run_cli(&root, "check");
        }
        if window.is_key_pressed(Key::F7, KeyRepeat::No) {
            save(&source_path, &source);
            output = run_cli(&root, "build");
        }
        if window.is_key_pressed(Key::S, KeyRepeat::No) && window.is_key_down(Key::LeftCtrl) {
            save(&source_path, &source);
            output = "Saved main.srl".into();
        }

        for key in window.get_keys_pressed(KeyRepeat::Yes) {
            if key == Key::Backspace && cursor > 0 {
                source.remove(cursor - 1);
                cursor -= 1;
            } else if key == Key::Enter {
                source.insert(cursor, '\n');
                cursor += 1;
            } else if let Some(ch) = key_to_char(key, window.is_key_down(Key::LeftShift)) {
                source.insert(cursor, ch);
                cursor += ch.len_utf8();
            }
        }

        draw(&mut buffer, &source, &output);
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).expect("render failed");
    }
}

fn save(path: &PathBuf, source: &str) {
    let _ = fs::write(path, source);
}

fn run_cli(root: &PathBuf, command: &str) -> String {
    let binary = std::env::current_exe().ok()
        .and_then(|p| p.parent().map(|p| p.join("saral")));
    let binary = binary.filter(|p| p.exists()).unwrap_or_else(|| PathBuf::from("saral"));
    match Command::new(binary).arg(command).arg(root.join("main.srl")).output() {
        Ok(out) => format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)),
        Err(e) => format!("Studio command failed: {e}"),
    }
}

fn draw(buffer: &mut [u32], source: &str, output: &str) {
    buffer.fill(0x10151c);
    rect(buffer, 0, 0, WIDTH, 56, 0x18222d);
    rect(buffer, 0, 56, 720, HEIGHT - 56, 0x0e1319);
    rect(buffer, 720, 56, WIDTH - 720, HEIGHT - 56, 0x151b23);
    text(buffer, "SARAL STUDIO", 20, 18, 0x8ed1ff);
    text(buffer, "F5 Run   F6 Check   F7 Build   Ctrl+S Save   Esc Quit", 220, 20, 0xd7e2ea);
    text(buffer, "main.srl", 20, 72, 0xffffff);
    for (line_no, line) in source.lines().enumerate().take(27) {
        text(buffer, &format!("{:>2} {}", line_no + 1, line), 22, 100 + line_no * 20, 0xc9d3dc);
    }
    text(buffer, "OUTPUT", 742, 76, 0x8ed1ff);
    for (line_no, line) in output.lines().enumerate().take(27) {
        text(buffer, line, 742, 105 + line_no * 20, 0xd7e2ea);
    }
}

fn rect(buffer: &mut [u32], x: usize, y: usize, w: usize, h: usize, color: u32) {
    for yy in y..(y+h).min(HEIGHT) {
        let start = yy * WIDTH + x.min(WIDTH);
        let end = (start + w).min((yy + 1) * WIDTH);
        for px in &mut buffer[start..end] { *px = color; }
    }
}

// Tiny built-in 5x7 text renderer. Studio remains dependency-light and offline-capable.
fn text(buffer: &mut [u32], value: &str, x: usize, y: usize, color: u32) {
    let mut cx = x;
    for ch in value.chars().take(90) {
        glyph(buffer, ch, cx, y, color);
        cx += 6;
    }
}
fn glyph(buffer: &mut [u32], ch: char, x: usize, y: usize, color: u32) {
    let p = glyph_pattern(ch);
    for (row, bits) in p.iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4-col)) != 0 {
                let xx=x+col; let yy=y+row;
                if xx<WIDTH && yy<HEIGHT { buffer[yy*WIDTH+xx]=color; }
            }
        }
    }
}
fn glyph_pattern(ch: char) -> [u8;7] {
    match ch.to_ascii_uppercase() {
        'A'=>[14,17,17,31,17,17,17], 'B'=>[30,17,17,30,17,17,30],
        'C'=>[15,16,16,16,16,16,15], 'D'=>[30,17,17,17,17,17,30],
        'E'=>[31,16,16,30,16,16,31], 'F'=>[31,16,16,30,16,16,16],
        'G'=>[15,16,16,23,17,17,15], 'H'=>[17,17,17,31,17,17,17],
        'I'=>[31,4,4,4,4,4,31], 'J'=>[7,2,2,2,18,18,12],
        'K'=>[17,18,20,24,20,18,17], 'L'=>[16,16,16,16,16,16,31],
        'M'=>[17,27,21,21,17,17,17], 'N'=>[17,25,21,19,17,17,17],
        'O'=>[14,17,17,17,17,17,14], 'P'=>[30,17,17,30,16,16,16],
        'Q'=>[14,17,17,17,21,18,13], 'R'=>[30,17,17,30,20,18,17],
        'S'=>[15,16,16,14,1,1,30], 'T'=>[31,4,4,4,4,4,4],
        'U'=>[17,17,17,17,17,17,14], 'V'=>[17,17,17,17,17,10,4],
        'W'=>[17,17,17,21,21,27,17], 'X'=>[17,17,10,4,10,17,17],
        'Y'=>[17,17,10,4,4,4,4], 'Z'=>[31,1,2,4,8,16,31],
        '0'=>[14,17,19,21,25,17,14], '1'=>[4,12,4,4,4,4,14],
        '2'=>[14,17,1,2,4,8,31], '3'=>[30,1,1,14,1,1,30],
        '4'=>[2,6,10,18,31,2,2], '5'=>[31,16,16,30,1,1,30],
        '6'=>[14,16,16,30,17,17,14], '7'=>[31,1,2,4,8,8,8],
        '8'=>[14,17,17,14,17,17,14], '9'=>[14,17,17,15,1,1,14],
        ':'=>[0,4,0,0,4,0,0], '.'=>[0,0,0,0,0,12,12],
        '"' => [10,10,0,0,0,0,0], '_' => [0,0,0,0,0,0,31],
        '-' => [0,0,0,31,0,0,0], ' ' => [0,0,0,0,0,0,0],
        _ => [31,1,2,4,8,0,8],
    }
}

fn key_to_char(key: Key, shift: bool) -> Option<char> {
    let ch = match key {
        Key::A => 'a', Key::B => 'b', Key::C => 'c', Key::D => 'd', Key::E => 'e',
        Key::F => 'f', Key::G => 'g', Key::H => 'h', Key::I => 'i', Key::J => 'j',
        Key::K => 'k', Key::L => 'l', Key::M => 'm', Key::N => 'n', Key::O => 'o',
        Key::P => 'p', Key::Q => 'q', Key::R => 'r', Key::S => 's', Key::T => 't',
        Key::U => 'u', Key::V => 'v', Key::W => 'w', Key::X => 'x', Key::Y => 'y', Key::Z => 'z',
        Key::Key0 => '0', Key::Key1 => '1', Key::Key2 => '2', Key::Key3 => '3',
        Key::Key4 => '4', Key::Key5 => '5', Key::Key6 => '6', Key::Key7 => '7',
        Key::Key8 => '8', Key::Key9 => '9',
        Key::Space => ' ',
        Key::Period => '.', Key::Comma => ',', Key::Minus => '-',
        Key::Semicolon => ';', Key::Slash => '/', Key::Apostrophe => '"',
        Key::Backslash => '\\',
        _ => return None,
    };
    if shift && ch.is_ascii_alphabetic() { Some(ch.to_ascii_uppercase()) } else { Some(ch) }
}
