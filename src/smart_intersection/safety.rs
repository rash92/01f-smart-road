use crate::vehicle::{Route, Vehicle};
use std::time::Duration;

/// Check if it's safe for a vehicle to move into the intersection
/// Returns (is_safe, crash_pair, close_pair)
pub fn is_safe_to_move(
    vehicle: &Vehicle,
    all_vehicles: Vec<Vehicle>,
    time_per_frame: Duration,
    frames: u32,
    close_call_counter: &mut u32,
) -> (bool, Option<(u32, u32)>, Option<(u32, u32)>) {
    // Safety check 1: Space before intersection (no collision check needed)
    if has_space_before_intersection(vehicle, &all_vehicles) {
        return (true, None, None);
    }

    let potential_collisions = get_potential_collision_vehicles(vehicle, all_vehicles);

    // Loop 1: filtered by ID to count close calls and find unique crashes
    let mut close_pair: Option<(u32, u32)> = None;
    let mut is_unsafe = false;

    for other in potential_collisions.iter() {
        if vehicle.id < other.id {
            let (is_collision, crash_pair, close_pair_data) = super::collision::check_collision(
                vehicle,
                other,
                time_per_frame,
                frames,
                close_call_counter,
                false, // allow logs/counter in this filtered pass
            );

            if close_pair_data.is_some() {
                close_pair = close_pair_data;
            }

            if crash_pair.is_some() {
                return (false, crash_pair, close_pair);
            }

            if is_collision {
                is_unsafe = true;
            }
        }
    }

    // Loop 2: comprehensive safety check (no logging/counting)
    let is_unsafe_to_proceed = potential_collisions.iter().any(|other| {
        super::collision::check_collision(
            vehicle,
            other,
            time_per_frame,
            frames,
            &mut 0,
            true, // suppress logs/counter in this comprehensive pass
        )
        .0
    });

    if is_unsafe || is_unsafe_to_proceed {
        (false, None, close_pair)
    } else {
        (true, None, close_pair)
    }
}

/// Check if there's space before the intersection
fn has_space_before_intersection(vehicle: &Vehicle, all_vehicles: &[Vehicle]) -> bool {
    !vehicle.check_at_intersection()
        && !vehicle.in_intersection
        && all_vehicles
            .iter()
            .filter(|other| {
                is_same_lane(vehicle, other)
                    && other.time_in_system > vehicle.time_in_system
                    && !other.in_intersection
            })
            .all(|other| !other.check_at_intersection())
}

/// Check if two vehicles are in the same lane
fn is_same_lane(vehicle: &Vehicle, other: &Vehicle) -> bool {
    vehicle.id != other.id
        && vehicle.start_direction == other.start_direction
        && vehicle.route == other.route
}

/// Get list of vehicles that could potentially collide with this vehicle
fn get_potential_collision_vehicles(vehicle: &Vehicle, all_vehicles: Vec<Vehicle>) -> Vec<Vehicle> {
    match vehicle.route {
        Route::Right => vec![], // Right turns have right-of-way
        Route::Left | Route::Straight => all_vehicles
            .into_iter()
            .filter(|other| other.id != vehicle.id)
            .collect(),
    }
}
