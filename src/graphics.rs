use minifb::{Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

pub enum Command {
    Circle { radius: usize },
    Rectangle { width: usize, height: usize },
}

pub fn show(commands: &[Command]) -> Result<(), String> {
    if commands.is_empty() {
        return Ok(());
    }

    let mut buffer = vec![0u32; WIDTH * HEIGHT];

    for command in commands {
        match command {
            Command::Circle { radius } => draw_circle(&mut buffer, *radius),
            Command::Rectangle { width, height } => draw_rectangle(&mut buffer, *width, *height),
        }
    }

    let mut window = Window::new("SARAL", WIDTH, HEIGHT, WindowOptions::default())
        .map_err(|e| format!("Could not open graphics window: {}", e))?;

    while window.is_open() && !window.is_key_down(minifb::Key::Escape) {
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .map_err(|e| format!("Could not update graphics window: {}", e))?;
    }

    Ok(())
}

fn draw_circle(buffer: &mut [u32], radius: usize) {
    let cx = (WIDTH / 2) as i32;
    let cy = (HEIGHT / 2) as i32;
    let r = radius.min(WIDTH.min(HEIGHT) / 2) as i32;
    let r2 = r * r;

    for y in (cy - r)..=(cy + r) {
        for x in (cx - r)..=(cx + r) {
            if (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r2 {
                if x >= 0 && y >= 0 && (x as usize) < WIDTH && (y as usize) < HEIGHT {
                    buffer[y as usize * WIDTH + x as usize] = 0x00FFAA;
                }
            }
        }
    }
}

fn draw_rectangle(buffer: &mut [u32], width: usize, height: usize) {
    let w = width.min(WIDTH);
    let h = height.min(HEIGHT);
    let left = (WIDTH - w) / 2;
    let top = (HEIGHT - h) / 2;

    for y in top..top + h {
        for x in left..left + w {
            buffer[y * WIDTH + x] = 0x0066FF;
        }
    }
}
