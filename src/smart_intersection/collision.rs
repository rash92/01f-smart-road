use crate::constants::SAFE_DISTANCE;
use crate::vehicle_backup::Position;

/// Check if two positions overlap with a safety margin
pub fn positions_overlap(pos1: &Position, pos2: &Position, safety: i32) -> bool {
    // Get the standard bounds of pos1
    let mut pos1_x1 = pos1.x;
    let mut pos1_y1 = pos1.y;
    let mut pos1_x2 = pos1.x + pos1.w as i32;
    let mut pos1_y2 = pos1.y + pos1.h as i32;

    // Extend the bounds based on the direction and safety distance
    use crate::vehicle_backup::Direction;
    match pos1.direction {
        Direction::North => {
            pos1_y1 -= safety;
        }
        Direction::South => {
            pos1_y2 += safety;
        }
        Direction::East => {
            pos1_x2 += safety;
        }
        Direction::West => {
            pos1_x1 -= safety;
        }
    }

    // Get the standard bounds of pos2
    let pos2_x1 = pos2.x;
    let pos2_y1 = pos2.y;
    let pos2_x2 = pos2.x + pos2.w as i32;
    let pos2_y2 = pos2.y + pos2.h as i32;

    // Use the Separation Axis Theorem (SAT) non-overlapping check
    let is_not_overlapping = pos1_x2 <= pos2_x1
        || pos1_x1 >= pos2_x2
        || pos1_y2 <= pos2_y1
        || pos1_y1 >= pos2_y2;

    !is_not_overlapping
}

/// Check if a vehicle will collide with another vehicle
/// Returns (will_collide, crash_pair)
pub fn check_collision(
    vehicle: &crate::vehicle_backup::Vehicle,
    other: &crate::vehicle_backup::Vehicle,
    time_per_frame: std::time::Duration,
    frames: u32,
    close_call_counter: &mut u32,
) -> (bool, Option<(u32, u32)>) {
    use crate::smart_intersection::trajectory::calculate_trajectory;
    
    let own_trajectory = calculate_trajectory(vehicle, vehicle.current_velocity, time_per_frame, frames);
    let other_trajectory = calculate_trajectory(other, other.current_velocity, time_per_frame, frames);
    
    // Emergency check first (immediate collision at t=0 or t=1)
    let (is_emergency, can_move, crash_pair) = check_emergency(
        vehicle,
        other,
        time_per_frame,
        close_call_counter,
    );

    if is_emergency {
        return (!can_move, crash_pair);
    }

    // Don't check against self, and give priority to cars that spawned first
    if vehicle.id == other.id || vehicle.time_in_system > other.time_in_system {
        return (false, None);
    }

    // Check for collisions in the trajectory
    for t in 1..own_trajectory.len() {
        let own_position = own_trajectory[t].0;
        let other_position = other_trajectory[t].0;
        let other_position_prev = other_trajectory[t - 1].0;

        if positions_overlap(&own_position, &other_position, SAFE_DISTANCE)
            || positions_overlap(&own_position, &other_position_prev, SAFE_DISTANCE)
        {
            return (true, crash_pair);
        }
    }

    (false, None)
}

/// Emergency check - checks immediate collision (t=0 and t=1)
/// Returns (is_emergency, can_move, crash_pair)
fn check_emergency(
    vehicle: &crate::vehicle_backup::Vehicle,
    other: &crate::vehicle_backup::Vehicle,
    dt: std::time::Duration,
    close_call_counter: &mut u32,
) -> (bool, bool, Option<(u32, u32)>) {
    use crate::smart_intersection::trajectory::calculate_trajectory;
    
    // Check only 1 frame ahead for emergency
    let emergency_frames = 1;
    let own_trajectory = calculate_trajectory(vehicle, vehicle.current_velocity, dt, emergency_frames);
    let other_trajectory = calculate_trajectory(other, other.current_velocity, dt, emergency_frames);
    
    let can_move = !positions_overlap(&own_trajectory[1].0, &other_trajectory[0].0, SAFE_DISTANCE);

    let mut crash_pair: Option<(u32, u32)> = None;

    for t in 0..=emergency_frames as usize {
        if vehicle.id != other.id
            && positions_overlap(&own_trajectory[t].0, &other_trajectory[t].0, SAFE_DISTANCE)
        {
            // Increment close call counter
            *close_call_counter += 1;

            if t == 0 {
                crash_pair = Some((vehicle.id, other.id));
                // Crash detected at t=0
            }
            return (true, can_move, crash_pair);
        }
    }
    (false, true, None)
}