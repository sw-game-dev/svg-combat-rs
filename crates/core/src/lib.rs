//! Core types, traits, and abstractions for the game library.
//!
//! This crate provides the foundational building blocks used across
//! all other game-lib crates, including:
//! - Common data structures
//! - Core traits and interfaces
//! - Error types
//! - Coordinate systems
//! - Resource identifiers

pub mod coords;
pub mod error;
pub mod traits;
pub mod types;

pub use error::{GameError, GameResult};
