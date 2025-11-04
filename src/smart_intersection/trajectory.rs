use crate::vehicle_backup::{Direction, Position, Vehicle};
use std::time::Duration;

/// Calculate the trajectory of a vehicle for a given number of frames
/// Returns a vector of (Position, Duration) tuples representing future positions
pub fn calculate_trajectory(
    vehicle: &Vehicle,
    velocity: i32,
    time_per_frame: Duration,
    frames: u32,
) -> Vec<(Position, Duration)> {
    let mut trajectory = Vec::new();

    // Current position at t=0
    trajectory.push((
        Position {
            x: vehicle.x,
            y: vehicle.y,
            w: vehicle.w,
            h: vehicle.h,
            direction: vehicle.direction,
        },
        Duration::ZERO,
    ));

    // Calculate future positions
    for frame in 1..=frames {
        let time = time_per_frame * frame;
        let position = calculate_future_position(vehicle, velocity as f32, time);
        trajectory.push((position, time));
    }

    trajectory
}

/// Calculate where a vehicle will be at a specific time in the future
fn calculate_future_position(vehicle: &Vehicle, velocity: f32, time: Duration) -> Position {
    let (start_x, start_y, turn_x, turn_y, direction, end_direction) = (
        vehicle.x,
        vehicle.y,
        vehicle.turn_x,
        vehicle.turn_y,
        vehicle.direction,
        vehicle.end_direction,
    );

    let (x_to_turn_point, y_to_turn_point) = (turn_x - start_x, turn_y - start_y);
    let time_to_turn_point = match direction {
        Direction::North => -y_to_turn_point as f32 / velocity,
        Direction::South => y_to_turn_point as f32 / velocity,
        Direction::East => x_to_turn_point as f32 / velocity,
        Direction::West => -x_to_turn_point as f32 / velocity,
    };
    let time_after_turn = time.as_secs_f32() - time_to_turn_point;

    // Check if vehicle will turn or already turned/not turning
    if time_after_turn > 0.0 && time_to_turn_point > 0.0 {
        // Vehicle has turned
        match end_direction {
            Direction::North => Position {
                x: turn_x,
                y: turn_y - (velocity * time_after_turn) as i32,
                w: vehicle.h,
                h: vehicle.w,
                direction: end_direction,
            },
            Direction::South => Position {
                x: turn_x,
                y: turn_y + (velocity * time_after_turn) as i32,
                w: vehicle.h,
                h: vehicle.w,
                direction: end_direction,
            },
            Direction::East => Position {
                x: turn_x + (velocity * time_after_turn) as i32,
                y: turn_y,
                w: vehicle.h,
                h: vehicle.w,
                direction: end_direction,
            },
            Direction::West => Position {
                x: turn_x - (velocity * time_after_turn) as i32,
                y: turn_y,
                w: vehicle.h,
                h: vehicle.w,
                direction: end_direction,
            },
        }
    } else {
        // Vehicle has not turned yet
        match direction {
            Direction::North => Position {
                x: start_x,
                y: start_y - (velocity * time.as_secs_f32()) as i32,
                w: vehicle.w,
                h: vehicle.h,
                direction,
            },
            Direction::South => Position {
                x: start_x,
                y: start_y + (velocity * time.as_secs_f32()) as i32,
                w: vehicle.w,
                h: vehicle.h,
                direction,
            },
            Direction::East => Position {
                x: start_x + (velocity * time.as_secs_f32()) as i32,
                y: start_y,
                w: vehicle.w,
                h: vehicle.h,
                direction,
            },
            Direction::West => Position {
                x: start_x - (velocity * time.as_secs_f32()) as i32,
                y: start_y,
                w: vehicle.w,
                h: vehicle.h,
                direction,
            },
        }
    }
}