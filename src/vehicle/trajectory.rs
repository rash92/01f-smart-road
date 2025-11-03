use crate::vehicle::{Direction, Position, Vehicle};
use std::time::Duration;

/// Calculate trajectory for a vehicle over a number of frames
pub fn get_trajectory(
    vehicle: &Vehicle,
    velocity: i32,
    time_per_frame: Duration,
    frames: u32,
) -> Vec<(Position, i32)> {
    (0..=frames)
        .map(|frame| {
            let new_position = calculate_new_position(vehicle, velocity as f32, frame * time_per_frame);
            (new_position, frame as i32)
        })
        .collect::<Vec<(Position, i32)>>()
}

/// Calculate future position of vehicle at a given time
fn calculate_new_position(vehicle: &Vehicle, velocity: f32, time: Duration) -> Position {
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

    // Check if going to turn or already turned/not turning
    if time_after_turn > 0.0 && time_to_turn_point > 0.0 {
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