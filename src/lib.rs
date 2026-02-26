//! Web-based game example using WASM and SVG rendering
//!
//! This example demonstrates:
//! - SVG rendering of game entities
//! - Interactive animated SVG elements
//! - Mouse input handling
//! - Camera controls
//!
//! Build with: cd examples/web_game && wasm-pack build --target web

use game_lib_core::coords::WorldCoord;
use game_lib_web_ui::{
    animation::{Animation, AnimationController, Keyframe},
    input::InputHandler,
    renderer::Renderer,
};
use wasm_bindgen::prelude::*;
use web_sys::{KeyboardEvent, MouseEvent, console};

/// A simple game entity (not using ECS for WASM compatibility)
struct Entity {
    name: String,
    position: WorldCoord,
    health: f32,
    max_health: f32,
    is_player: bool,
    selected: bool,
    attack_power: f32,
    move_speed: f32,
}

impl Entity {
    fn new(name: &str, x: f32, y: f32, health: f32, is_player: bool) -> Self {
        Self {
            name: name.to_string(),
            position: WorldCoord::new(x, y),
            health,
            max_health: health,
            is_player,
            selected: false,
            attack_power: if is_player { 25.0 } else { 15.0 },
            move_speed: if is_player { 10.0 } else { 5.0 },
        }
    }

    fn is_alive(&self) -> bool {
        self.health > 0.0
    }

    fn take_damage(&mut self, damage: f32) {
        self.health = (self.health - damage).max(0.0);
    }
}

#[wasm_bindgen]
pub struct Game {
    entities: Vec<Entity>,
    renderer: Renderer,
    animation_controller: AnimationController,
    input_handler: InputHandler,
    game_time: f32,
    kills: u32,
    message: String,
}

#[wasm_bindgen]
impl Game {
    /// Create a new game instance
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Game, JsValue> {
        // Set up panic hook for better error messages
        #[cfg(feature = "console_log")]
        console_error_panic_hook::set_once();

        console::log_1(&"Initializing game...".into());

        let entities = Vec::new();
        let renderer = Renderer::new();
        let animation_controller = AnimationController::new();
        let input_handler = InputHandler::new();

        Ok(Game {
            entities,
            renderer,
            animation_controller,
            input_handler,
            game_time: 0.0,
            kills: 0,
            message: String::from("Click enemies to attack! Use WASD/arrows to move."),
        })
    }

    /// Initialize the game with a container element
    pub fn init(&mut self, container_id: &str) -> Result<(), JsValue> {
        console::log_1(&"Setting up renderer...".into());

        // Initialize renderer
        self.renderer.init(800, 600, container_id)?;

        // Create layers for rendering
        self.renderer.create_layer("background")?;
        self.renderer.create_layer("entities")?;
        self.renderer.create_layer("ui")?;

        console::log_1(&"Creating game entities...".into());

        // Create some game entities
        self.entities
            .push(Entity::new("Player", 400.0, 300.0, 100.0, true));
        self.entities
            .push(Entity::new("Enemy Scout", 200.0, 150.0, 80.0, false));
        self.entities
            .push(Entity::new("Enemy Warrior", 600.0, 450.0, 120.0, false));

        console::log_1(&"Setting up animations...".into());

        // Set up pulse animation
        let pulse_animation = Animation::new("pulse", 2.0)
            .add_keyframe(Keyframe::new(0.0).with_property("opacity", "1.0"))
            .add_keyframe(Keyframe::new(0.5).with_property("opacity", "0.5"))
            .add_keyframe(Keyframe::new(1.0).with_property("opacity", "1.0"))
            .with_repeat(true);

        self.animation_controller
            .register_animation(pulse_animation);

        console::log_1(&"Rendering initial state...".into());

        // Initial render
        self.render()?;

        console::log_1(&"Game initialized successfully!".into());

        Ok(())
    }

    /// Render the game
    pub fn render(&mut self) -> Result<(), JsValue> {
        // Clear layers
        self.renderer.clear_layer("background")?;
        self.renderer.clear_layer("entities")?;
        self.renderer.clear_layer("ui")?;

        let builder = self.renderer.builder();

        // Render background grid
        if let Some(bg_layer) = self.renderer.get_layer("background") {
            // Draw a checkerboard pattern
            for i in 0..8 {
                for j in 0..6 {
                    let x = i as f32 * 100.0;
                    let y = j as f32 * 100.0;

                    let tile = builder.create_rect(x, y, 100.0, 100.0)?;
                    tile.set_fill(if (i + j) % 2 == 0 {
                        "#f0f0f0"
                    } else {
                        "#e0e0e0"
                    })?;
                    tile.set_stroke("#ccc")?;
                    tile.set_stroke_width(1.0)?;

                    bg_layer.append_child(&tile)?;
                }
            }
        }

        // Render entities
        if let Some(entity_layer) = self.renderer.get_layer("entities") {
            for entity in &self.entities {
                // Determine color and size based on entity type
                let (color, size) = if entity.is_player {
                    ("#4CAF50", 30.0) // Green for player
                } else {
                    ("#F44336", 25.0) // Red for enemies
                };

                // Create entity group
                let group = builder.create_group()?;
                group.set_id(&format!("entity-{}", entity.name.replace(' ', "-")))?;

                // Selection highlight (if selected)
                if entity.selected {
                    let selection_ring =
                        builder.create_circle(entity.position.x, entity.position.y, size + 10.0)?;
                    selection_ring.set_fill("none")?;
                    selection_ring.set_stroke("#FFD700")?;
                    selection_ring.set_stroke_width(3.0)?;
                    group.append_child(&selection_ring)?;
                }

                // Entity circle
                let circle = builder.create_circle(entity.position.x, entity.position.y, size)?;
                circle.set_fill(color)?;
                circle.set_stroke(if entity.selected { "#FFD700" } else { "#333" })?;
                circle.set_stroke_width(if entity.selected { 4.0 } else { 2.0 })?;
                group.append_child(&circle)?;

                // Health bar background
                let health_bg = builder.create_rect(
                    entity.position.x - 25.0,
                    entity.position.y - size - 15.0,
                    50.0,
                    5.0,
                )?;
                health_bg.set_fill("#333")?;
                group.append_child(&health_bg)?;

                // Health bar foreground
                let health_percent = entity.health / entity.max_health;
                let health_fg = builder.create_rect(
                    entity.position.x - 25.0,
                    entity.position.y - size - 15.0,
                    50.0 * health_percent,
                    5.0,
                )?;
                health_fg.set_fill(if health_percent > 0.5 {
                    "#4CAF50"
                } else if health_percent > 0.25 {
                    "#FFC107"
                } else {
                    "#F44336"
                })?;
                group.append_child(&health_fg)?;

                // Entity name
                let text = builder.create_text(
                    entity.position.x,
                    entity.position.y + size + 20.0,
                    &entity.name,
                )?;
                text.set_fill("#333")?;
                text.element().set_attribute("text-anchor", "middle")?;
                text.element().set_attribute("font-size", "14")?;
                text.element()
                    .set_attribute("font-family", "Arial, sans-serif")?;
                group.append_child(&text)?;

                entity_layer.append_child(&group)?;
            }
        }

        // Render UI
        if let Some(ui_layer) = self.renderer.get_layer("ui") {
            let mouse_pos = self.input_handler.mouse_position();

            // Title
            let title = builder.create_text(400.0, 30.0, "Game-Lib WASM + SVG Demo")?;
            title.set_fill("#333")?;
            title.element().set_attribute("text-anchor", "middle")?;
            title.element().set_attribute("font-size", "24")?;
            title.element().set_attribute("font-weight", "bold")?;
            title
                .element()
                .set_attribute("font-family", "Arial, sans-serif")?;
            ui_layer.append_child(&title)?;

            // Game stats
            let alive_enemies = self
                .entities
                .iter()
                .filter(|e| !e.is_player && e.is_alive())
                .count();
            let stats = builder.create_text(
                10.0,
                560.0,
                &format!(
                    "Kills: {} | Enemies: {} | {}",
                    self.kills, alive_enemies, self.message
                ),
            )?;
            stats.set_fill("#333")?;
            stats.element().set_attribute("font-size", "14")?;
            stats.element().set_attribute("font-weight", "bold")?;
            stats
                .element()
                .set_attribute("font-family", "Arial, sans-serif")?;
            ui_layer.append_child(&stats)?;

            // Instructions
            let instructions = builder.create_text(
                10.0,
                580.0,
                &format!(
                    "Mouse: ({:.0}, {:.0}) | WASD/Arrows: Move | Click Enemy: Attack | Time: {:.1}s",
                    mouse_pos.x, mouse_pos.y, self.game_time
                ),
            )?;
            instructions.set_fill("#666")?;
            instructions.element().set_attribute("font-size", "12")?;
            instructions
                .element()
                .set_attribute("font-family", "Arial, sans-serif")?;
            ui_layer.append_child(&instructions)?;
        }

        Ok(())
    }

    /// Handle mouse move event
    pub fn on_mouse_move(&mut self, event: MouseEvent) -> Result<(), JsValue> {
        self.input_handler.on_mouse_move(&event);
        self.render()?;
        Ok(())
    }

    /// Handle mouse click event
    pub fn on_mouse_click(&mut self, event: MouseEvent) -> Result<(), JsValue> {
        console::log_1(&"=== RUST: on_mouse_click called ===".into());
        console::log_1(
            &format!(
                "Event clientX: {}, clientY: {}",
                event.client_x(),
                event.client_y()
            )
            .into(),
        );

        // Update mouse position from click event
        self.input_handler.on_mouse_move(&event);
        self.input_handler.on_mouse_down(&event);

        let mouse_pos = self.input_handler.mouse_position();
        let click_coord = WorldCoord::new(mouse_pos.x, mouse_pos.y);

        console::log_1(
            &format!("Click coord: ({:.1}, {:.1})", click_coord.x, click_coord.y).into(),
        );

        // Find player
        let player_attack = self
            .entities
            .iter()
            .find(|e| e.is_player)
            .map(|p| p.attack_power)
            .unwrap_or(0.0);

        console::log_1(&format!("Player attack power: {}", player_attack).into());

        // Check if we clicked on an entity
        let mut clicked_enemy = None;
        console::log_1(&format!("Checking {} entities...", self.entities.len()).into());

        for (i, entity) in self.entities.iter_mut().enumerate() {
            let distance = entity.position.distance(&click_coord);
            // Increased enemy hit radius from 25 to 50 to account for AI movement
            let hit_radius = if entity.is_player { 30.0 } else { 50.0 };

            console::log_1(
                &format!(
                    "Entity {}: '{}' at ({:.1}, {:.1}), distance={:.1}, radius={}, alive={}",
                    i,
                    entity.name,
                    entity.position.x,
                    entity.position.y,
                    distance,
                    hit_radius,
                    entity.is_alive()
                )
                .into(),
            );

            if distance < hit_radius {
                // Deselect all first
                entity.selected = false;

                if entity.is_player {
                    // Select player
                    entity.selected = true;
                    self.message = format!(
                        "Player selected (HP: {}/{}, ATK: {})",
                        entity.health as i32, entity.max_health as i32, entity.attack_power as i32
                    );
                    console::log_1(&"Player selected".to_string().into());
                } else if entity.is_alive() {
                    // Attack enemy!
                    entity.take_damage(player_attack);
                    clicked_enemy = Some(i);

                    if entity.is_alive() {
                        entity.selected = true;
                        self.message = format!(
                            "Attacked {}! ({} HP remaining)",
                            entity.name, entity.health as i32
                        );
                        console::log_1(
                            &format!("⚔️ Attacked {} for {} damage!", entity.name, player_attack)
                                .into(),
                        );
                    } else {
                        self.kills += 1;
                        self.message =
                            format!("💀 {} defeated! Total kills: {}", entity.name, self.kills);
                        console::log_1(&format!("💀 {} defeated!", entity.name).into());
                    }
                }
                break;
            }
        }

        // Deselect all others
        if clicked_enemy.is_some() {
            for (i, entity) in self.entities.iter_mut().enumerate() {
                if Some(i) != clicked_enemy && entity.is_player {
                    entity.selected = false;
                }
            }
        }

        if clicked_enemy.is_none() {
            console::log_1(&"No entity was clicked".into());
        } else {
            console::log_1(&format!("Clicked enemy index: {:?}", clicked_enemy).into());
        }

        self.render()?;
        console::log_1(&"=== RUST: on_mouse_click finished ===".into());
        Ok(())
    }

    /// Handle keyboard event
    pub fn on_key_down(&mut self, event: KeyboardEvent) -> Result<(), JsValue> {
        self.input_handler.on_key_down(&event);

        let key = event.key();
        console::log_1(&format!("Key pressed: {}", key).into());

        // Move player with arrow keys
        if let Some(player) = self.entities.iter_mut().find(|e| e.is_player) {
            match key.as_str() {
                "ArrowUp" | "w" => {
                    player.position.y -= 10.0;
                    console::log_1(&"Player moved up".into());
                }
                "ArrowDown" | "s" => {
                    player.position.y += 10.0;
                    console::log_1(&"Player moved down".into());
                }
                "ArrowLeft" | "a" => {
                    player.position.x -= 10.0;
                    console::log_1(&"Player moved left".into());
                }
                "ArrowRight" | "d" => {
                    player.position.x += 10.0;
                    console::log_1(&"Player moved right".into());
                }
                _ => {}
            }

            // Clamp position to bounds
            player.position.x = player.position.x.clamp(30.0, 770.0);
            player.position.y = player.position.y.clamp(30.0, 570.0);

            self.render()?;
        }

        Ok(())
    }

    /// Update game state (called each frame)
    pub fn update(&mut self, delta_time: f32) -> Result<(), JsValue> {
        self.game_time += delta_time;

        // Update animations
        self.animation_controller.update(delta_time);

        // Find player position
        let player_pos = self
            .entities
            .iter()
            .find(|e| e.is_player)
            .map(|p| p.position)
            .unwrap_or(WorldCoord::new(400.0, 300.0));

        // Move AI enemies toward player and track attacks
        let mut needs_render = false;
        let mut player_damage = 0.0;
        let mut attacker_name = String::new();

        for entity in self.entities.iter_mut() {
            if !entity.is_player && entity.is_alive() {
                // Calculate direction to player
                let dx = player_pos.x - entity.position.x;
                let dy = player_pos.y - entity.position.y;
                let distance = (dx * dx + dy * dy).sqrt();

                // Move toward player if far enough away
                if distance > 50.0 {
                    let move_distance = entity.move_speed * delta_time;
                    entity.position.x += (dx / distance) * move_distance;
                    entity.position.y += (dy / distance) * move_distance;
                    needs_render = true;
                } else if distance < 30.0 && distance > 0.0 {
                    // Schedule attack on player
                    if (self.game_time * 10.0) as i32 % 10 == 0 {
                        player_damage = entity.attack_power * delta_time;
                        attacker_name = entity.name.clone();
                    }
                }

                // Keep enemies in bounds
                entity.position.x = entity.position.x.clamp(25.0, 775.0);
                entity.position.y = entity.position.y.clamp(25.0, 575.0);
            }
        }

        // Apply damage to player if any
        if player_damage > 0.0
            && let Some(player) = self.entities.iter_mut().find(|e| e.is_player)
        {
            player.take_damage(player_damage);
            self.message = format!(
                "{} attacking! Player HP: {}/{}",
                attacker_name, player.health as i32, player.max_health as i32
            );
            needs_render = true;
        }

        // Check for game over
        if let Some(player) = self.entities.iter().find(|e| e.is_player)
            && !player.is_alive()
        {
            self.message = String::from("💀 GAME OVER! Refresh to restart.");
            needs_render = true;
        }

        // Re-render if something changed
        if needs_render {
            self.render()?;
        }

        Ok(())
    }
}
