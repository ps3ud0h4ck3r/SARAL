//! Phase 5, cross-platform input abstraction used by the Linux window runtime.

use minifb::{Key, MouseButton, Window};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputKey {
    Left, Right, Up, Down, Space, Enter, Escape,
    A, B, C, D, E, Q, W, S,
}

impl InputKey {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name.to_uppercase().as_str() {
            "LEFT" => Ok(Self::Left), "RIGHT" => Ok(Self::Right),
            "UP" => Ok(Self::Up), "DOWN" => Ok(Self::Down),
            "SPACE" => Ok(Self::Space), "ENTER" => Ok(Self::Enter),
            "ESC" | "ESCAPE" => Ok(Self::Escape),
            "A" => Ok(Self::A), "B" => Ok(Self::B), "C" => Ok(Self::C),
            "D" => Ok(Self::D), "E" => Ok(Self::E), "Q" => Ok(Self::Q),
            "W" => Ok(Self::W), "S" => Ok(Self::S),
            _ => Err(format!("Unknown key '{}'", name)),
        }
    }

    fn minifb(self) -> Key {
        match self {
            Self::Left => Key::Left, Self::Right => Key::Right,
            Self::Up => Key::Up, Self::Down => Key::Down,
            Self::Space => Key::Space, Self::Enter => Key::Enter,
            Self::Escape => Key::Escape,
            Self::A => Key::A, Self::B => Key::B, Self::C => Key::C,
            Self::D => Key::D, Self::E => Key::E, Self::Q => Key::Q,
            Self::W => Key::W, Self::S => Key::S,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MouseState {
    pub left: bool,
    pub left_just_pressed: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    mouse: MouseState,
}

impl InputState {
    pub fn update(&mut self, window: &Window, previous_left: bool) {
        let left = window.get_mouse_down(MouseButton::Left);
        self.mouse = MouseState {
            left,
            left_just_pressed: left && !previous_left,
        };
    }

    pub fn is_down(&self, window: &Window, key: InputKey) -> bool {
        window.is_key_down(key.minifb())
    }

    pub fn is_just_pressed(&self, window: &Window, key: InputKey) -> bool {
        window.is_key_pressed(key.minifb(), minifb::KeyRepeat::No)
    }

    pub fn mouse(&self) -> MouseState { self.mouse }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_keys() {
        assert_eq!(InputKey::parse("SPACE").unwrap(), InputKey::Space);
        assert_eq!(InputKey::parse("left").unwrap(), InputKey::Left);
        assert!(InputKey::parse("NO_SUCH_KEY").is_err());
    }
}
