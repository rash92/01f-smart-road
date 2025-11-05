// Phase 4: Incremental Vehicle Module Split
// Step 1: Spawning logic ✓
// Step 2: Rendering logic ✓
// Step 3: Core struct and basic methods

pub mod rendering;
pub mod spawning;
pub mod vehicle;

// Re-export main types for convenience
pub use vehicle::{Direction, Position, Route, Vehicle, VelocityTier};
pub use vehicle::{calculate_start_position, calculate_turn_point};
