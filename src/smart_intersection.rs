// TODO: Collision Avoidance,
// TODO: This is the central intelligence deciding global traffic flow.
// TODO: No single car should control the intersection. It needs access to all other vehicles' states simultaneously to schedule passage.

// ideas: Need to limit how quickly you can spawn cars, need to have some gaps for cars in other directions to fit through.

// maybe allow cars to speed up/ slow down so cars always enter intersection on a specific beat.

// more realistic: Cars stop before the intersection until there's a clear path
// made edits to vehicle.rs to add methods that will be useful. Probably want a struct here that contains all vehicles with methods to do various checks. e.g. slow down all vehicles in a lane simultaneously if car in front has to slow down.

// think i want some extra fields in vehicle struct, instead of just direction and how it's turning, want starting direction, ending direction and/or current direction maybe?

// TODO: add id to vehicle, check and apply turn -> split so i can use check turn in calculating trajectory.
// direction is being used as both starting and current direction, separate them out?

use crate::constants::*;
use crate::vehicle::{Direction, Vehicle};
use std::collections::HashMap;
use std::time::Duration;

pub struct SmartIntersectionManager {}

impl SmartIntersectionManager {
    pub fn new() -> Self {
        SmartIntersectionManager {}
    }

    /// Central decision maker - adjusts speeds to prevent collisions
    pub fn manage_intersection(&self, vehicles: &mut Vec<Vehicle>, dt: Duration) {
        let mut speed_adjustments: HashMap<u32, i32> = HashMap::new();

        // **DEBUG: Print what SIM is doing**
        if vehicles.len() > 0 {
            println!("\n=== SIM Managing {} vehicles ===", vehicles.len());
        }

        // --- PRIORITY RULES - Only check vehicles that are actually close ---
        for i in 0..vehicles.len() {
            for j in (i + 1)..vehicles.len() {
                let v1 = &vehicles[i];
                let v2 = &vehicles[j];

                // **FIX 1: Pre-filter by distance - don't check distant vehicles**
                let dx = (v1.x - v2.x) as f32;
                let dy = (v1.y - v2.y) as f32;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance > 200.0 {
                    continue; // Skip vehicles that are too far apart
                }

                // **FIX 2: Only check vehicles that could actually conflict**
                if !self.vehicles_could_conflict(v1, v2) {
                    continue;
                }

                // **FIX 3: Use much fewer frames for collision detection**
                if v1.will_collide(v2, dt, 8) {
                    // ✅ Reduced from 15 to 8 frames
                    let slower_id = self.determine_slower(v1, v2);

                    // **DEBUG: Show collision detection**
                    println!(
                        "🔴 SIM detected collision between vehicles {} and {} (distance: {:.1})",
                        v1.id, v2.id, distance
                    );
                    println!("   Stopping vehicle {}", slower_id);

                    // **FIX 4: Only stop if really necessary**
                    speed_adjustments.insert(slower_id, 0);
                }
            }
        }

        // --- FIX 5: Much more conservative tailgating logic ---
        for vehicle in vehicles.iter() {
            let tailgate_speed = self.update_vehicle_speed(vehicle, vehicles);
            if tailgate_speed < vehicle.current_velocity {
                println!(
                    "🟡 SIM slowing vehicle {} for close following: {} → {}",
                    vehicle.id, vehicle.current_velocity, tailgate_speed
                );
                speed_adjustments.insert(vehicle.id, tailgate_speed);
            }
        }

        // --- Apply speed adjustments ---
        for vehicle in vehicles.iter_mut() {
            if let Some(&new_speed) = speed_adjustments.get(&vehicle.id) {
                if vehicle.current_velocity != new_speed {
                    println!(
                        "🔵 SIM changing vehicle {} velocity: {} → {}",
                        vehicle.id, vehicle.current_velocity, new_speed
                    );
                }
                vehicle.current_velocity = new_speed;
            } else {
                // Not slowed down → return to cruising speed
                if vehicle.current_velocity != vehicle.cruising_speed {
                    println!(
                        "🟢 SIM restoring vehicle {} to cruising speed: {} → {}",
                        vehicle.id, vehicle.current_velocity, vehicle.cruising_speed
                    );
                }
                vehicle.current_velocity = vehicle.cruising_speed;
            }
        }

        //println!("=== SIM Done ===\n");
    }

    /// Determine which vehicle should slow down based on intersection priority
    fn determine_slower(&self, v1: &Vehicle, v2: &Vehicle) -> u32 {
        if v1.in_intersection && !v2.in_intersection {
            v2.id
        } else if !v1.in_intersection && v2.in_intersection {
            v1.id
        } else if v1.in_intersection && v2.in_intersection {
            if v1.time_in_system < v2.time_in_system {
                v2.id
            } else {
                v1.id
            }
        } else {
            // Both approaching
            if self.distance_to_intersection(v1) < self.distance_to_intersection(v2) {
                v2.id
            } else {
                v1.id
            }
        }
    }

    /// Calculate distance to intersection entry
    fn distance_to_intersection(&self, vehicle: &Vehicle) -> i32 {
        // **FIXED: Use start_direction instead of current direction**
        match vehicle.start_direction {
            Direction::North => vehicle.y - ROAD_END_Y,
            Direction::South => ROAD_START_Y - (vehicle.y + vehicle.h as i32),
            Direction::East => ROAD_START_X - (vehicle.x + vehicle.w as i32),
            Direction::West => vehicle.x - ROAD_END_X,
        }
    }

    /// **NEW: Check if two vehicles could potentially conflict**
    fn vehicles_could_conflict(&self, v1: &Vehicle, v2: &Vehicle) -> bool {
        // Don't check vehicles from same direction (different lanes)
        if v1.start_direction == v2.start_direction {
            return false;
        }

        // Don't check vehicles going opposite directions (other side of road)
        let opposite_direction = match v2.start_direction {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        };
        if v1.start_direction == opposite_direction {
            return false;
        }

        // Only check vehicles that are approaching or in intersection
        let v1_dist = self.distance_to_intersection(v1);
        let v2_dist = self.distance_to_intersection(v2);

        // Only check if at least one vehicle is close to intersection
        if v1_dist > 300 && v2_dist > 300 {
            return false;
        }

        // Use the existing collision detection from Vehicle
        let vehicles_slice = vec![v2.clone()];
        let potential_collisions_v1 = v1.get_potential_collision_vehicles(&vehicles_slice);
        !potential_collisions_v1.is_empty()
    }

    /// Helper to get grid coordinates from pixel coordinates
    // TODO: if not use, delete
    /*  fn get_grid_coords(x: f32, y: f32) -> (i32, i32) {
        (
            (x / GRID_SIZE as f32).floor() as i32,
            (y / GRID_SIZE as f32).floor() as i32,
        )
    } */

    /// Helper to check if a vehicle's center is in the core collision zone
    // TODO: if not use, delete, issue vehicle.center_f32()
    /*   fn is_in_collision_zone(vehicle: &Vehicle) -> bool {
           let (cx, cy) = vehicle.center_f32();
           let (grid_x, grid_y) = Self::get_grid_coords(cx, cy);

           grid_x >= COLLISION_ZONE_START_GRID && grid_x <= COLLISION_ZONE_END_GRID &&
           grid_y >= COLLISION_ZONE_START_GRID && grid_y <= COLLISION_ZONE_END_GRID
       }
    */

    /// This is the NEW "brain" function.
    /// It's called ONCE at spawn to find a safe "cruising speed".
    // pub fn find_safe_spawn_speed(
    //     &self,
    //     new_vehicle: &Vehicle, // A "ghost" vehicle to test paths
    //     all_vehicles: &[Vehicle],
    // ) -> Option<i32> {

    //     // Define the speeds to test, from fastest to slowest
    //     let speeds_to_test = [
    //         VelocityTier::Fast as i32,
    //         VelocityTier::Medium as i32,
    //         VelocityTier::Slow as i32,
    //     ];

    //     for speed in speeds_to_test.iter() {
    //         let mut ghost = new_vehicle.clone();
    //         ghost.current_velocity = *speed; // Set test speed

    //         let predicted_path = self.predict_path_in_collision_zone(&ghost, ghost.current_velocity);
    //         let mut collision_found = false;

    //         for other in all_vehicles.iter() {
    //             // Get the *other* car's reserved path (based on its cruising_speed)
    //             let other_path = self.predict_path_in_collision_zone(other, other.cruising_speed);

    //             if self.paths_collide_in_time(&predicted_path, &other_path) {
    //                 collision_found = true;
    //                 break; // This speed is unsafe, try the next slowest
    //             }
    //         }

    //         if !collision_found {
    //             return Some(*speed); // Found a safe speed!
    //         }
    //     }

    //     // No speed was safe
    //     None
    // }

    // basic letter of the audit spawn speed

    /// This function is now ONLY for same-lane following (Rule 'e').
    /// It returns the speed the vehicle should be at *this frame*.
    pub fn update_vehicle_speed(&self, vehicle: &Vehicle, all_vehicles: &[Vehicle]) -> i32 {
        let mut min_dist = i32::MAX;
        let mut front_vehicle_speed = None;

        for other in all_vehicles.iter().filter(|v| {
            v.id != vehicle.id
                && v.start_direction == vehicle.start_direction
                && v.route == vehicle.route
        }) {
            let distance = match vehicle.direction {
                Direction::North => vehicle.y - (other.y + other.h as i32),
                Direction::South => (other.y + other.h as i32) - vehicle.y,
                Direction::East => (other.x + other.w as i32) - vehicle.x,
                Direction::West => vehicle.x - (other.x + other.w as i32),
            };

            if distance > 0 && distance < min_dist {
                min_dist = distance;
                front_vehicle_speed = Some(other.current_velocity);
            }
        }

        // **MORE CONSERVATIVE: Use larger safety margin**
        let safety_margin = SAFE_DISTANCE + (vehicle.h as i32 * 2);
        if min_dist < safety_margin {
            return front_vehicle_speed.unwrap_or(0).max(50); // Minimum 50 instead of MIN_VEHICLE_SPEED
        }

        // Otherwise, return to your assigned cruising speed
        vehicle.cruising_speed
    }

    // Predicts the (grid_x, grid_y, frame_count) path *within the collision zone*
    // TODO: if not use, delete, issue vehicle.center_f32()
    /* fn predict_path_in_collision_zone(
        &self,
        vehicle: &Vehicle,
        speed: i32,
    ) -> Vec<(i32, i32, u32)> {
        // ... (This function remains the same as our last version, with the center_f32() fix)
        // ... (Make sure to use the 8-frame buffer in paths_collide_in_time)

        let mut path = Vec::new();
        let mut sim_vehicle = vehicle.clone(); // Simulate on a copy

        // Fix: Use speed, not current_velocity
        let speed_px_per_frame = speed as f32;

        for frame in 1..120 {
            let (sim_center_x, sim_center_y) = sim_vehicle.center_f32();
            let (grid_x, grid_y) = Self::get_grid_coords(sim_center_x, sim_center_y);

            // ... (rest of the function is the same)
        }
        path
    } */

    // Checks if two predicted paths have any overlapping (cell, frame) tuples
    //  TODO: if not use, delete
    /*  fn paths_collide_in_time(
        &self,
        path_a: &[(i32, i32, u32)],
        path_b: &[(i32, i32, u32)],
    ) -> bool {
        for (ax, ay, at) in path_a {
            for (bx, by, bt) in path_b {
                // Use the 8-frame buffer we discussed
                if ax == bx && ay == by && at.abs_diff(*bt) < 8 {
                    return true; // Collision!
                }
            }
        }
        false // No collision
    } */
}
