//! Input handling for mouse and keyboard events

use std::collections::HashSet;
use wasm_bindgen::JsValue;
use web_sys::{KeyboardEvent, MouseEvent};

/// Mouse button state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// Mouse position
#[derive(Debug, Clone, Copy)]
pub struct MousePosition {
    pub x: f32,
    pub y: f32,
}

/// Input handler for tracking mouse and keyboard state
pub struct InputHandler {
    mouse_position: MousePosition,
    mouse_buttons: HashSet<MouseButton>,
    keys_pressed: HashSet<String>,
}

impl InputHandler {
    pub fn new() -> Self {
        Self {
            mouse_position: MousePosition { x: 0.0, y: 0.0 },
            mouse_buttons: HashSet::new(),
            keys_pressed: HashSet::new(),
        }
    }

    /// Handle mouse move event
    pub fn on_mouse_move(&mut self, event: &MouseEvent) {
        self.mouse_position.x = event.client_x() as f32;
        self.mouse_position.y = event.client_y() as f32;
    }

    /// Handle mouse down event
    pub fn on_mouse_down(&mut self, event: &MouseEvent) {
        let button = match event.button() {
            0 => MouseButton::Left,
            1 => MouseButton::Middle,
            2 => MouseButton::Right,
            _ => return,
        };
        self.mouse_buttons.insert(button);
    }

    /// Handle mouse up event
    pub fn on_mouse_up(&mut self, event: &MouseEvent) {
        let button = match event.button() {
            0 => MouseButton::Left,
            1 => MouseButton::Middle,
            2 => MouseButton::Right,
            _ => return,
        };
        self.mouse_buttons.remove(&button);
    }

    /// Handle key down event
    pub fn on_key_down(&mut self, event: &KeyboardEvent) {
        self.keys_pressed.insert(event.key());
    }

    /// Handle key up event
    pub fn on_key_up(&mut self, event: &KeyboardEvent) {
        self.keys_pressed.remove(&event.key());
    }

    /// Get current mouse position
    pub fn mouse_position(&self) -> MousePosition {
        self.mouse_position
    }

    /// Check if a mouse button is pressed
    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.mouse_buttons.contains(&button)
    }

    /// Check if a key is pressed
    pub fn is_key_pressed(&self, key: &str) -> bool {
        self.keys_pressed.contains(key)
    }

    /// Get all pressed keys
    pub fn pressed_keys(&self) -> Vec<String> {
        self.keys_pressed.iter().cloned().collect()
    }

    /// Clear all input state
    pub fn clear(&mut self) {
        self.mouse_buttons.clear();
        self.keys_pressed.clear();
    }
}

impl Default for InputHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Setup input event listeners on a given element
pub fn setup_input_listeners(
    _element: &web_sys::Element,
    _handler: &mut InputHandler,
) -> Result<(), JsValue> {
    // This is a simplified version
    // In a real implementation, you'd need to use closures with Rc<RefCell<InputHandler>>
    // and properly manage event listeners

    Ok(())
}
