// Phase 4: Incremental Vehicle Module Split
// This module will gradually take over from vehicle_backup

// For now, just re-export everything from vehicle_backup
// We'll move implementations here piece by piece

pub use crate::vehicle_backup::*;