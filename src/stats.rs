use crate::vehicle::VelocityTier;
use std::time::Duration;

pub fn display_statistics(
    max_vehicles: usize,
    max_vel: i32,
    min_vel: i32,
    max_time: Duration,
    min_time: Duration,
    close_calls: i32,
) -> String {
    format!(
        "--- Simulation Statistics ---\n\
        Max number of vehicles cleared: {}\n\
        Max velocity achieved: {} px/frame\n\
        Min velocity achieved: {} px/frame\n\
        Max time to clear intersection: {:.2}s\n\
        Min time to clear intersection: {:.2}s\n\
        Close calls (Safety distance violation): {}\n\
        -----------------------------",
        max_vehicles,
        max_vel,
        if min_vel > VelocityTier::Fast as i32 {
            0
        } else {
            min_vel
        },
        max_time.as_secs_f32(),
        if min_time.as_secs() == 999 {
            0.0
        } else {
            min_time.as_secs_f32()
        },
        close_calls
    )
}
