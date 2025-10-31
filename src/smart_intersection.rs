use crate::constants::*;
use crate::stats::{display_statistics, display_stats_overlay};
use crate::vehicle::{Direction, Vehicle};
use std::time::Duration;

pub struct SmartIntersectionManager {
    // Add fields to track global statistics
    pub max_velocity_achieved: u32,
    pub min_velocity_achieved: u32,
    pub close_calls_count: u32,
    pub vehicles_cleared_count: usize,
    pub max_clearance_time: Duration,
    pub min_clearance_time: Duration,
}

impl SmartIntersectionManager {
    pub fn new() -> Self {
        SmartIntersectionManager {
            max_velocity_achieved: 0,
            min_velocity_achieved: u32::MAX,
            close_calls_count: 0,
            vehicles_cleared_count: 0,
            max_clearance_time: Duration::ZERO,
            min_clearance_time: Duration::from_secs(999),
        }
    }

    // new manager, to control all traffic flow
    pub fn manage_intersection(&mut self, vehicles: &mut Vec<Vehicle>, dt: Duration) {
        // Return statistics: (max_velocity, min_velocity, close_calls_this_frame)
        let mut frame_max_velocity = 0;
        let mut frame_min_velocity = u32::MAX;
        let mut close_calls_this_frame = 0;

        // STEP 1: Update all vehicles with their assigned speeds
        let all_vehicles_snapshot = vehicles.clone(); // Clone once for all vehicles

        for vehicle in vehicles.iter_mut() {
            // Update vehicle position and state
            vehicle.update(&all_vehicles_snapshot, dt);

            // Track velocity statistics
            frame_max_velocity = frame_max_velocity.max(vehicle.current_velocity as u32);
            frame_min_velocity = frame_min_velocity.min(vehicle.current_velocity as u32);
        }

        // STEP 2: Detect close calls (safety distance violations)
        for i in 0..vehicles.len() {
            for j in (i + 1)..vehicles.len() {
                if vehicles[i].is_close_call(&vehicles[j], CLOSE_CALL_THRESHOLD) {
                    close_calls_this_frame += 1;
                    println!(
                        "Close call detected between vehicles {} and {}",
                        vehicles[i].id, vehicles[j].id
                    );
                }
            }
        }

        if close_calls_this_frame > 0 {
            println!(
                "Frame close calls: {}, Total close calls detected this frame: {}",
                close_calls_this_frame, close_calls_this_frame
            );
        }

        // STEP 3: Update global statistics
        self.max_velocity_achieved = self.max_velocity_achieved.max(frame_max_velocity);
        if frame_min_velocity != u32::MAX {
            self.min_velocity_achieved = self.min_velocity_achieved.min(frame_min_velocity);
        }
        self.close_calls_count += close_calls_this_frame;

        // STEP 4: Cleanup vehicles and collect exit statistics
        let (cleared_count, min_time, max_time) = self.cleanup_vehicles(vehicles);

        self.vehicles_cleared_count += cleared_count as usize;
        if min_time.as_secs() != 999 {
            if self.min_clearance_time.as_secs() == 999 {
                self.min_clearance_time = min_time;
            } else {
                self.min_clearance_time = self.min_clearance_time.min(min_time);
            }
        }
        self.max_clearance_time = self.max_clearance_time.max(max_time);

        // STEP 5: Debug - Print all vehicle details
        if !vehicles.is_empty() {
            println!(
                "\n=== Current Vehicles on Screen Total:{} ===",
                vehicles.len()
            );
            for vehicle in vehicles {
                println!(
                    "ID: {}, Route: {:?}, Start Direction: {:?}, Current Direction now: {:?}, Position: ({}, {}), Velocity: {}, In Intersection: {}, Has Turned: {}",
                    vehicle.id,
                    vehicle.route,
                    vehicle.start_direction,
                    vehicle.direction,
                    vehicle.x,
                    vehicle.y,
                    vehicle.current_velocity,
                    vehicle.in_intersection,
                    vehicle.has_turned
                );
            }
            println!("==========================================\n");
        }
    }

    pub fn cleanup_vehicles(
        &self,
        vehicles: &mut Vec<Vehicle>,
    ) -> (u32, std::time::Duration, std::time::Duration) {
        let mut vehicles_cleared_count = 0;
        let mut min_clearance_time = std::time::Duration::from_secs(999);
        let mut max_clearance_time = std::time::Duration::ZERO;

        vehicles.retain(|v| {
            let keep_vehicle = v.is_on_screen();
            if !keep_vehicle {
                //println!("🗑️ REMOVING vehicle {} at ({}, {})", v.id, v.x, v.y);
                // Collect exit statistics before removal
                vehicles_cleared_count += 1;
                let clearance_time = v.time_in_system;

                if min_clearance_time.as_secs() == 999 {
                    min_clearance_time = clearance_time;
                } else {
                    min_clearance_time = min_clearance_time.min(clearance_time);
                }
                max_clearance_time = max_clearance_time.max(clearance_time);

                false
            } else {
                true
            }
        });

        (
            vehicles_cleared_count,
            min_clearance_time,
            max_clearance_time,
        )
    }

    // for main to get the value
    pub fn get_vehicles_cleared_count(&self) -> usize {
        self.vehicles_cleared_count
    }

    // Display final statistics when simulation ends
    pub fn display_final_statistics(
        &self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        texture_creator: &sdl2::render::TextureCreator<sdl2::video::WindowContext>,
        event_pump: &mut sdl2::EventPump,
    ) -> Result<(), String> {
        // Display overlay
        display_stats_overlay(
            canvas,
            texture_creator,
            event_pump,
            self.vehicles_cleared_count,
            self.max_velocity_achieved,
            self.min_velocity_achieved,
            self.max_clearance_time,
            self.min_clearance_time,
            self.close_calls_count,
        )?;

        // Also print to console
        let stats_window = display_statistics(
            self.vehicles_cleared_count,
            self.max_velocity_achieved,
            self.min_velocity_achieved,
            self.max_clearance_time,
            self.min_clearance_time,
            self.close_calls_count,
        );
        println!("{}", stats_window);

        Ok(())
    }

    /// Central decision maker - adjusts speeds to prevent collisions
    /* pub fn manage_intersection(&self, vehicles: &mut Vec<Vehicle>, dt: Duration) {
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
    } */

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
