use crate::vehicle_backup::{Route, Vehicle};
use std::time::Duration;

/// Check if it's safe for a vehicle to move into the intersection
/// Returns (is_safe, crash_pair)
pub fn is_safe_to_move(
    vehicle: &Vehicle,
    all_vehicles: Vec<Vehicle>,
    time_per_frame: Duration,
    frames: u32,
    close_call_counter: &mut u32,
) -> (bool, Option<(u32, u32)>) {
    // Safety check 1: Space before intersection (no collision check needed)
    if has_space_before_intersection(vehicle, &all_vehicles) {
        return (true, None);
    }

    let potential_collisions = get_potential_collision_vehicles(vehicle, all_vehicles);

    // Find the FIRST unique CRASH (t=0)
    let collision_result = potential_collisions
        .iter()
        .map(|other_vehicle| {
            super::collision::check_collision(
                vehicle,
                other_vehicle,
                time_per_frame,
                frames,
                close_call_counter,
            )
        })
        .find(|(_is_collision, crash_pair)| crash_pair.is_some());

    if let Some((_, crash_pair)) = collision_result {
        // A unique crash (t=0) was found
        return (false, crash_pair);
    }

    // Check general safety (close calls)
    let is_safe = !potential_collisions.iter().any(|other_vehicle| {
        super::collision::check_collision(
            vehicle,
            other_vehicle,
            time_per_frame,
            frames,
            close_call_counter,
        )
        .0
    });

    (is_safe, None)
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