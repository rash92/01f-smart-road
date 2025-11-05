// Phase 4: Incremental Vehicle Module Split
// Step 1: Spawning logic ✓
// Step 2: Rendering logic

pub mod rendering;
pub mod spawning;

// Re-export everything from vehicle_backup
pub use crate::vehicle_backup::*;
