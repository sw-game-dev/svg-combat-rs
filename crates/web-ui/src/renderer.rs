//! Main renderer for the game

use crate::svg::{SvgBuilder, SvgElement};
use game_lib_core::coords::WorldCoord;
use std::collections::HashMap;

/// Main renderer for SVG-based game graphics
pub struct Renderer {
    builder: SvgBuilder,
    root_svg: Option<SvgElement>,
    layers: HashMap<String, SvgElement>,
    camera_x: f32,
    camera_y: f32,
    zoom: f32,
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            builder: SvgBuilder::new(),
            root_svg: None,
            layers: HashMap::new(),
            camera_x: 0.0,
            camera_y: 0.0,
            zoom: 1.0,
        }
    }

    /// Initialize the renderer with a root SVG element
    pub fn init(&mut self, width: u32, height: u32, container_id: &str) -> Result<(), String> {
        let svg = self.builder.create_svg(width, height)?;

        // Set pointer-events to none so clicks pass through to the container
        svg.element()
            .set_attribute("pointer-events", "none")
            .map_err(|_| "Failed to set pointer-events")?;

        // Append to container
        let document = crate::document();
        let container = document
            .get_element_by_id(container_id)
            .ok_or_else(|| format!("Container '{}' not found", container_id))?;

        container
            .append_child(svg.element())
            .map_err(|_| "Failed to append SVG to container")?;

        self.root_svg = Some(svg);
        Ok(())
    }

    /// Create a rendering layer
    pub fn create_layer(&mut self, name: &str) -> Result<(), String> {
        let layer = self.builder.create_group()?;
        layer.set_id(&format!("layer-{}", name))?;

        if let Some(ref root) = self.root_svg {
            root.append_child(&layer)?;
        }

        self.layers.insert(name.to_string(), layer);
        Ok(())
    }

    /// Get a layer by name
    pub fn get_layer(&self, name: &str) -> Option<&SvgElement> {
        self.layers.get(name)
    }

    /// Set camera position
    pub fn set_camera(&mut self, x: f32, y: f32) {
        self.camera_x = x;
        self.camera_y = y;
        self.update_camera_transform();
    }

    /// Set zoom level
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.max(0.1);
        self.update_camera_transform();
    }

    /// Update camera transform on the root SVG
    fn update_camera_transform(&self) {
        if let Some(ref root) = self.root_svg {
            let transform = format!(
                "translate({}, {}) scale({})",
                -self.camera_x, -self.camera_y, self.zoom
            );
            let _ = root.set_transform(&transform);
        }
    }

    /// World coordinates to screen coordinates
    pub fn world_to_screen(&self, coord: WorldCoord) -> (f32, f32) {
        let x = (coord.x - self.camera_x) * self.zoom;
        let y = (coord.y - self.camera_y) * self.zoom;
        (x, y)
    }

    /// Screen coordinates to world coordinates
    pub fn screen_to_world(&self, x: f32, y: f32) -> WorldCoord {
        WorldCoord::new(x / self.zoom + self.camera_x, y / self.zoom + self.camera_y)
    }

    /// Clear a layer
    pub fn clear_layer(&self, name: &str) -> Result<(), String> {
        if let Some(layer) = self.layers.get(name) {
            // Remove all children
            let element = layer.element();
            while let Some(child) = element.first_child() {
                element
                    .remove_child(&child)
                    .map_err(|_| "Failed to remove child")?;
            }
        }
        Ok(())
    }

    /// Get the SVG builder
    pub fn builder(&self) -> &SvgBuilder {
        &self.builder
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}
