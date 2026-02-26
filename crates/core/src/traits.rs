//! Core traits used across the game library

use crate::error::GameResult;
use serde::{Deserialize, Serialize};

/// Trait for game objects that can be saved and loaded
pub trait Persistable: Serialize + for<'de> Deserialize<'de> {
    fn save_to_file(&self, path: &std::path::Path) -> GameResult<()> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    fn load_from_file(path: &std::path::Path) -> GameResult<Self>
    where
        Self: Sized,
    {
        let json = std::fs::read_to_string(path)?;
        let obj = serde_json::from_str(&json)?;
        Ok(obj)
    }
}

/// Trait for objects that can be updated each frame/tick
pub trait Updatable {
    fn update(&mut self, delta_time: f32);
}

/// Trait for objects that can be rendered
pub trait Renderable {
    fn render(&self) -> String; // Returns SVG or other representation
}

/// Trait for game entities with unique identifiers
pub trait Identifiable {
    type Id: Clone + Eq + std::hash::Hash;
    fn id(&self) -> Self::Id;
}
