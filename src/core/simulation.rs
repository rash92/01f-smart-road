use crate::config::SimulationConfig;
use crate::core::GameState;
use crate::input::InputHandler;
use std::time::{Duration, Instant};

/// Coordinates the simulation game loop
pub struct SimulationCoordinator {
    pub config: SimulationConfig,
}

impl SimulationCoordinator {
    /// Create a new simulation coordinator with config
    pub fn new(config: SimulationConfig) -> Self {
        SimulationCoordinator { config }
    }

    /// Process one simulation tick
    pub fn tick(
        &self,
        game_state: &mut GameState,
        input_handler: &mut InputHandler,
        dt: Duration,
        current_instant: Instant,
    ) {
        // Handle auto-spawn
        game_state.handle_auto_spawn(
            current_instant,
            input_handler,
            self.config.max_spawn_queue,
            Duration::from_millis(self.config.auto_spawn_interval_ms),
        );

        // Don't update if paused
        if game_state.paused {
            return;
        }

        // Process spawn queue
        game_state.process_spawn_queue(
            current_instant,
            Duration::from_millis(self.config.spawn_cooldown_ms),
        );

        // Update all vehicles
        game_state.update_vehicles(dt);

        // Cleanup off-screen vehicles
        game_state.cleanup_vehicles();

        // Increment frame counter
        game_state.increment_frame();
    }
}