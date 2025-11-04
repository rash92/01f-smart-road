use crate::core::GameState;
use crate::input::InputHandler;
use std::time::{Duration, Instant};

/// Coordinates the simulation game loop
pub struct SimulationCoordinator {
    pub max_spawn_queue: u32,
}

impl SimulationCoordinator {
    /// Create a new simulation coordinator
    pub fn new(max_spawn_queue: u32) -> Self {
        SimulationCoordinator { max_spawn_queue }
    }

    /// Process one simulation tick
    /// Returns false if simulation should exit
    pub fn tick(
        &self,
        game_state: &mut GameState,
        input_handler: &mut InputHandler,
        dt: Duration,
        current_instant: Instant,
    ) {
        // Handle auto-spawn
        game_state.handle_auto_spawn(current_instant, input_handler, self.max_spawn_queue);

        // Don't update if paused
        if game_state.paused {
            return;
        }

        // Process spawn queue
        game_state.process_spawn_queue(current_instant);

        // Update all vehicles
        game_state.update_vehicles(dt);

        // Cleanup off-screen vehicles
        game_state.cleanup_vehicles();

        // Increment frame counter
        game_state.increment_frame();
    }
}