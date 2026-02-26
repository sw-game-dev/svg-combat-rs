//! Common data types

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Unique identifier for game entities
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityId(pub u64);

impl EntityId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// Resource type for managing game assets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    pub name: String,
    pub metadata: HashMap<String, String>,
}

/// Generic timer utility
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timer {
    pub elapsed: f32,
    pub duration: f32,
    pub repeating: bool,
}

impl Timer {
    pub fn new(duration: f32, repeating: bool) -> Self {
        Self {
            elapsed: 0.0,
            duration,
            repeating,
        }
    }

    pub fn tick(&mut self, delta: f32) -> bool {
        self.elapsed += delta;
        if self.elapsed >= self.duration {
            if self.repeating {
                self.elapsed -= self.duration;
            }
            true
        } else {
            false
        }
    }

    pub fn reset(&mut self) {
        self.elapsed = 0.0;
    }
}
