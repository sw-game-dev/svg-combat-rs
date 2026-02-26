//! Animation system for SVG elements

use std::collections::HashMap;

/// Animation keyframe
#[derive(Debug, Clone)]
pub struct Keyframe {
    pub time: f32, // 0.0 to 1.0
    pub properties: HashMap<String, String>,
}

impl Keyframe {
    pub fn new(time: f32) -> Self {
        Self {
            time: time.clamp(0.0, 1.0),
            properties: HashMap::new(),
        }
    }

    pub fn with_property(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.properties.insert(key.into(), value.into());
        self
    }
}

/// An animation definition
#[derive(Debug, Clone)]
pub struct Animation {
    pub name: String,
    pub duration: f32, // in seconds
    pub keyframes: Vec<Keyframe>,
    pub repeat: bool,
}

impl Animation {
    pub fn new(name: impl Into<String>, duration: f32) -> Self {
        Self {
            name: name.into(),
            duration,
            keyframes: Vec::new(),
            repeat: false,
        }
    }

    pub fn add_keyframe(mut self, keyframe: Keyframe) -> Self {
        self.keyframes.push(keyframe);
        // Sort keyframes by time
        self.keyframes.sort_by(|a, b| {
            a.time
                .partial_cmp(&b.time)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        self
    }

    pub fn with_repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// Interpolate properties at a given time (0.0 to 1.0)
    pub fn interpolate_at(&self, time: f32) -> HashMap<String, String> {
        let time = time.clamp(0.0, 1.0);

        // Find surrounding keyframes
        let mut before = None;
        let mut after = None;

        for (i, kf) in self.keyframes.iter().enumerate() {
            if kf.time <= time {
                before = Some(i);
            }
            if kf.time >= time && after.is_none() {
                after = Some(i);
            }
        }

        match (before, after) {
            (Some(b), Some(a)) if b == a => self.keyframes[b].properties.clone(),
            (Some(b), Some(a)) => {
                let kf_before = &self.keyframes[b];
                let kf_after = &self.keyframes[a];
                let _t = (time - kf_before.time) / (kf_after.time - kf_before.time);

                // For now, just return the "after" properties
                // In a real implementation, you'd interpolate numeric values using _t
                kf_after.properties.clone()
            }
            (Some(b), None) => self.keyframes[b].properties.clone(),
            (None, Some(a)) => self.keyframes[a].properties.clone(),
            (None, None) => HashMap::new(),
        }
    }
}

/// Controller for managing animations
pub struct AnimationController {
    animations: HashMap<String, Animation>,
    active_animations: HashMap<String, AnimationState>,
}

struct AnimationState {
    elapsed: f32,
    _element_id: String,
}

impl AnimationController {
    pub fn new() -> Self {
        Self {
            animations: HashMap::new(),
            active_animations: HashMap::new(),
        }
    }

    pub fn register_animation(&mut self, animation: Animation) {
        self.animations.insert(animation.name.clone(), animation);
    }

    pub fn start_animation(
        &mut self,
        animation_name: &str,
        element_id: &str,
    ) -> Result<(), String> {
        if !self.animations.contains_key(animation_name) {
            return Err(format!("Animation '{}' not found", animation_name));
        }

        self.active_animations.insert(
            animation_name.to_string(),
            AnimationState {
                elapsed: 0.0,
                _element_id: element_id.to_string(),
            },
        );

        Ok(())
    }

    pub fn stop_animation(&mut self, animation_name: &str) {
        self.active_animations.remove(animation_name);
    }

    pub fn update(&mut self, delta_time: f32) {
        let mut to_remove = Vec::new();

        for (name, state) in self.active_animations.iter_mut() {
            if let Some(animation) = self.animations.get(name) {
                state.elapsed += delta_time;
                let progress = state.elapsed / animation.duration;

                if progress >= 1.0 {
                    if animation.repeat {
                        state.elapsed = 0.0;
                    } else {
                        to_remove.push(name.clone());
                    }
                }

                // Apply animation properties to element
                // This would require access to the DOM
                // For now, this is a placeholder
            }
        }

        for name in to_remove {
            self.active_animations.remove(&name);
        }
    }

    pub fn is_playing(&self, animation_name: &str) -> bool {
        self.active_animations.contains_key(animation_name)
    }
}

impl Default for AnimationController {
    fn default() -> Self {
        Self::new()
    }
}
