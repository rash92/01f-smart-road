// Phase 4: Incremental Vehicle Module Split
// Step 1: Extract spawning logic

pub mod spawning;

// Re-export everything from vehicle_backup
pub use crate::vehicle_backup::*;