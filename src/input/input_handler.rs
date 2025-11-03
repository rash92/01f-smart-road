use crate::vehicle_backup::{Direction, Route, Vehicle};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use rand::Rng;

/// Represents the different actions a user can take via input
#[derive(Debug, Clone)]
pub enum InputAction {
    /// Request to spawn a vehicle with specific direction and route
    SpawnVehicle(Direction, Route),
    /// Toggle auto-spawn mode
    ToggleAutoSpawn,
    /// Toggle pause state
    TogglePause,
    /// Exit the simulation
    Exit,
    /// No action (for keys we don't handle)
    None,
}

/// Handles keyboard input and translates it to game actions
pub struct InputHandler {
    /// Random number generator for random route selection
    pub rng: rand::rngs::ThreadRng,
}

impl InputHandler {
    /// Create a new InputHandler
    pub fn new() -> Self {
        InputHandler {
            rng: rand::rng(),
        }
    }

    /// Generate a random direction (exposed for auto-spawn)
    pub fn gen_random_direction(&mut self) -> Direction {
        Vehicle::gen_random_direction(&mut self.rng)
    }

    /// Generate a random route (exposed for auto-spawn)
    pub fn gen_random_route(&mut self) -> Route {
        Vehicle::gen_random_route(&mut self.rng)
    }

    /// Process SDL events and return the corresponding action
    /// 
    /// Returns Some(InputAction) if an action should be taken, None if event should be ignored
    pub fn handle_event(&mut self, event: &Event) -> Option<InputAction> {
        match event {
            Event::Quit { .. } => Some(InputAction::Exit),
            
            Event::KeyDown {
                keycode: Some(keycode),
                ..
            } => self.handle_keypress(*keycode),
            
            _ => None,
        }
    }

    /// Map a keycode to the appropriate spawn request or control action
    fn handle_keypress(&mut self, keycode: Keycode) -> Option<InputAction> {
        match keycode {
            // Arrow keys - spawn with random route
            Keycode::Up => Some(InputAction::SpawnVehicle(
                Direction::North,
                Vehicle::gen_random_route(&mut self.rng),
            )),
            Keycode::Down => Some(InputAction::SpawnVehicle(
                Direction::South,
                Vehicle::gen_random_route(&mut self.rng),
            )),
            Keycode::Right => Some(InputAction::SpawnVehicle(
                Direction::East,
                Vehicle::gen_random_route(&mut self.rng),
            )),
            Keycode::Left => Some(InputAction::SpawnVehicle(
                Direction::West,
                Vehicle::gen_random_route(&mut self.rng),
            )),

            // Number keys 1-3: Northbound lanes
            Keycode::Num1 => Some(InputAction::SpawnVehicle(Direction::North, Route::Left)),
            Keycode::Num2 => Some(InputAction::SpawnVehicle(Direction::North, Route::Straight)),
            Keycode::Num3 => Some(InputAction::SpawnVehicle(Direction::North, Route::Right)),

            // Number keys 4-6: Southbound lanes
            Keycode::Num4 => Some(InputAction::SpawnVehicle(Direction::South, Route::Left)),
            Keycode::Num5 => Some(InputAction::SpawnVehicle(Direction::South, Route::Straight)),
            Keycode::Num6 => Some(InputAction::SpawnVehicle(Direction::South, Route::Right)),

            // Number keys 7-9: Eastbound lanes
            Keycode::Num7 => Some(InputAction::SpawnVehicle(Direction::East, Route::Left)),
            Keycode::Num8 => Some(InputAction::SpawnVehicle(Direction::East, Route::Straight)),
            Keycode::Num9 => Some(InputAction::SpawnVehicle(Direction::East, Route::Right)),

            // Number key 0, Minus, Equals: Westbound lanes
            Keycode::Num0 => Some(InputAction::SpawnVehicle(Direction::West, Route::Left)),
            Keycode::Minus => Some(InputAction::SpawnVehicle(Direction::West, Route::Straight)),
            Keycode::Equals => Some(InputAction::SpawnVehicle(Direction::West, Route::Right)),

            // Control keys
            Keycode::R => Some(InputAction::ToggleAutoSpawn),
            Keycode::Space => Some(InputAction::TogglePause),
            Keycode::Escape => Some(InputAction::Exit),

            // Unhandled keys
            _ => None,
        }
    }
}