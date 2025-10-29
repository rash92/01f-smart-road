// src/smart_intersection.rs

use crate::vehicle::{Vehicle, Direction, Route, VelocityTier};
use crate::constants::{SAFE_DISTANCE, VEHICLE_MAX};
use std::time::Duration;

pub struct SmartIntersection {}

impl SmartIntersection {
    pub fn new() -> Self {
        SmartIntersection {}
    }

    /// Determines if two vehicles' paths will conflict in the intersection
    fn paths_conflict(
        dir1: Direction,
        route1: Route,
        dir2: Direction,
        route2: Route,
    ) -> bool {
        // Same direction vehicles never conflict (handled by intra-lane)
        if dir1 == dir2 {
            return false;
        }

        // Right turns never conflict with anything (they stay in outer lane)
        if route1 == Route::Right || route2 == Route::Right {
            return false;
        }

        // Check specific conflict patterns
        match (dir1, route1, dir2, route2) {
            // North-South conflicts
            (Direction::North, Route::Straight, Direction::South, Route::Straight) => true,
            (Direction::South, Route::Straight, Direction::North, Route::Straight) => true,
            
            (Direction::North, Route::Left, Direction::South, Route::Left) => true,
            (Direction::South, Route::Left, Direction::North, Route::Left) => true,
            
            (Direction::North, Route::Straight, Direction::South, Route::Left) => true,
            (Direction::South, Route::Straight, Direction::North, Route::Left) => true,
            (Direction::North, Route::Left, Direction::South, Route::Straight) => true,
            (Direction::South, Route::Left, Direction::North, Route::Straight) => true,

            // East-West conflicts
            (Direction::East, Route::Straight, Direction::West, Route::Straight) => true,
            (Direction::West, Route::Straight, Direction::East, Route::Straight) => true,
            
            (Direction::East, Route::Left, Direction::West, Route::Left) => true,
            (Direction::West, Route::Left, Direction::East, Route::Left) => true,
            
            (Direction::East, Route::Straight, Direction::West, Route::Left) => true,
            (Direction::West, Route::Straight, Direction::East, Route::Left) => true,
            (Direction::East, Route::Left, Direction::West, Route::Straight) => true,
            (Direction::West, Route::Left, Direction::East, Route::Straight) => true,

            // Perpendicular conflicts (North/South vs East/West)
            // North-Straight conflicts with East-Left, West-Straight
            (Direction::North, Route::Straight, Direction::East, Route::Left) => true,
            (Direction::East, Route::Left, Direction::North, Route::Straight) => true,
            (Direction::North, Route::Straight, Direction::West, Route::Straight) => true,
            (Direction::West, Route::Straight, Direction::North, Route::Straight) => true,
            
            // South-Straight conflicts with West-Left, East-Straight
            (Direction::South, Route::Straight, Direction::West, Route::Left) => true,
            (Direction::West, Route::Left, Direction::South, Route::Straight) => true,
            (Direction::South, Route::Straight, Direction::East, Route::Straight) => true,
            (Direction::East, Route::Straight, Direction::South, Route::Straight) => true,
            
            // East-Straight conflicts with North-Straight, South-Left
            (Direction::East, Route::Straight, Direction::North, Route::Straight) => true,
            (Direction::North, Route::Straight, Direction::East, Route::Straight) => true,
            (Direction::East, Route::Straight, Direction::South, Route::Left) => true,
            (Direction::South, Route::Left, Direction::East, Route::Straight) => true,
            
            // West-Straight conflicts with South-Straight, North-Left
            (Direction::West, Route::Straight, Direction::South, Route::Straight) => true,
            (Direction::South, Route::Straight, Direction::West, Route::Straight) => true,
            (Direction::West, Route::Straight, Direction::North, Route::Left) => true,
            (Direction::North, Route::Left, Direction::West, Route::Straight) => true,

            // Left turn conflicts with perpendicular straights
            (Direction::North, Route::Left, Direction::East, Route::Straight) => true,
            (Direction::East, Route::Straight, Direction::North, Route::Left) => true,
            (Direction::South, Route::Left, Direction::West, Route::Straight) => true,
            (Direction::West, Route::Straight, Direction::South, Route::Left) => true,
            (Direction::East, Route::Left, Direction::South, Route::Straight) => true,
            (Direction::South, Route::Straight, Direction::East, Route::Left) => true,
            (Direction::West, Route::Left, Direction::North, Route::Straight) => true,
            (Direction::North, Route::Straight, Direction::West, Route::Left) => true,

            // Left-Left conflicts across intersection
            (Direction::North, Route::Left, Direction::West, Route::Left) => true,
            (Direction::West, Route::Left, Direction::North, Route::Left) => true,
            (Direction::South, Route::Left, Direction::East, Route::Left) => true,
            (Direction::East, Route::Left, Direction::South, Route::Left) => true,

            // All other combinations are safe
            _ => false,
        }
    }

    pub fn update_vehicle_speeds(&self, vehicles: &mut [Vehicle]) {
        for i in 0..vehicles.len() {
            let mut current_vehicle = vehicles[i].clone();

            // Set the base speed to the new "default" of 2px/frame
            // The collision checker will try to upgrade this to Fast (5)
            // if the vehicle is in the intersection.
            current_vehicle.current_velocity = VelocityTier::Medium; // Was Fast
            current_vehicle.calculate_exit_metrics();

            // Intra-lane safety check (always active)
            // This can slow the vehicle from Medium -> Slow
            self.check_intra_lane_safety(&mut current_vehicle, &vehicles, i);

            // Inter-lane collision check (check when NEAR intersection, not just in it!)
            // Skip right-turners as they have no conflicts
            if current_vehicle.route() != Route::Right 
                && (current_vehicle.in_intersection || current_vehicle.is_near_intersection()) {
                // This function will test Fast (5), then Medium (2), then Slow (1)
                self.check_inter_lane_collision(&mut current_vehicle, &vehicles, i);
            }
            
            // Vehicles far from the intersection that passed the intra-lane check
            // will remain at VelocityTier::Medium (2 px/frame).

            vehicles[i].current_velocity = current_vehicle.current_velocity;
        }
    }

    fn check_intra_lane_safety(&self, vehicle: &mut Vehicle, all_vehicles: &[Vehicle], index: usize) {
        if let Some(ahead_v) = self.find_vehicle_ahead(vehicle, all_vehicles, index) {
            let min_safe_dist = SAFE_DISTANCE + VEHICLE_MAX as i32;
            let distance = vehicle.get_distance_to_vehicle(ahead_v);

            if distance < min_safe_dist {
                // Adopt the speed of the vehicle ahead, or our current speed, whichever is slower
                let new_speed = ahead_v.current_velocity.min(vehicle.current_velocity);
                vehicle.current_velocity = new_speed;
                vehicle.calculate_exit_metrics();
            }
        }
    }

    fn check_inter_lane_collision(&self, vehicle: &mut Vehicle, all_vehicles: &[Vehicle], index: usize) {
        // These speeds are now 5, 2, and 1 px/frame
        let speeds_to_test = [
            VelocityTier::Fast,
            VelocityTier::Medium,
            VelocityTier::Slow,
        ];

        // Safety margin - reduced since we fixed the time calculations
        let safety_time_margin = Duration::from_millis(100);

        'speed_loop: for &speed in speeds_to_test.iter() {
            vehicle.current_velocity = speed;
            vehicle.calculate_exit_metrics();

            let mut is_safe = true;
            
            // Calculate when THIS vehicle will enter and exit the intersection
            let my_speed = vehicle.velocity_in_px_per_sec();
            
            // Prevent division by zero if speed is 0 (though Slow is 1)
            if my_speed == 0.0 {
                is_safe = false; // Cannot proceed with 0 speed
                continue 'speed_loop;
            }

            let my_time_to_enter = vehicle.distance_to_enter_intersection() / my_speed;
            
            // Time to clear the intersection itself (300 pixels through)
            let intersection_crossing_distance = 300.0; // Fixed distance through intersection
            let my_time_to_exit = my_time_to_enter + (intersection_crossing_distance / my_speed);
            
            for (j, other_v) in all_vehicles.iter().enumerate() {
                if index == j {
                    continue;
                }
                
                // Check if paths actually conflict
                if !Self::paths_conflict(
                    vehicle.direction(),
                    vehicle.route(),
                    other_v.direction(),
                    other_v.route(),
                ) {
                    continue;
                }

                // Only check vehicles that could interfere
                if other_v.in_intersection || other_v.is_near_intersection() {
                    // Calculate when OTHER vehicle will enter and exit
                    let other_speed = other_v.velocity_in_px_per_sec();
                    
                    if other_speed == 0.0 {
                        // Other vehicle is stopped, but we need to check if it's
                        // already in our path *now*. This logic is complex and
                        // likely part of the rewrite you mentioned.
                        // For now, if it's stopped, assume it's a conflict.
                        is_safe = false;
                        break; // Check next speed
                    }

                    let other_time_to_enter = other_v.distance_to_enter_intersection() / other_speed;
                    let other_time_to_exit = other_time_to_enter + (intersection_crossing_distance / other_speed);
                    
                    // Check for time overlap with safety margin
                    // Conflict if our entry is before their exit (plus margin)
                    let margin_secs = safety_time_margin.as_secs_f32();
                    
                    // Simple overlap check: Do the time windows overlap?
                    let overlap = !(my_time_to_exit + margin_secs < other_time_to_enter 
                                 || other_time_to_exit + margin_secs < my_time_to_enter);
                    
                    if overlap {
                        // println!(
                        //     "!! CONFLICT: V{} ({:?}/{:?}) [{:.2}s-{:.2}s] vs V{} ({:?}/{:?}) [{:.2}s-{:.2}s] at speed {:?}",
                        //     index, vehicle.direction(), vehicle.route(),
                        //     my_time_to_enter, my_time_to_exit,
                        //     j, other_v.direction(), other_v.route(),
                        //     other_time_to_enter, other_time_to_exit,
                        //     speed
                        // );
                        is_safe = false;
                        break;
                    }
                }
            }
            
            if is_safe {
                // println!("✓ V{} ({:?}/{:?}) SAFE at {:?}",
                //     index, vehicle.direction(), vehicle.route(), speed);
                return; // Keep this speed
            }
        }

        // println!("⚠ V{} ({:?}/{:?}) forced to SLOWEST (no safe gap)",
        //     index, vehicle.direction(), vehicle.route());
        
        // If no speed (not even Slow) was safe, force Slow
        vehicle.current_velocity = VelocityTier::Slow;
        vehicle.calculate_exit_metrics();
    }

    fn find_vehicle_ahead<'a>(&self, vehicle: &Vehicle, all_vehicles: &'a [Vehicle], index: usize) -> Option<&'a Vehicle> {
        let mut closest_vehicle: Option<&Vehicle> = None;
        let mut min_distance = i32::MAX;

        for (i, other_v) in all_vehicles.iter().enumerate() {
            if i == index {
                continue;
            }

            if other_v.direction == vehicle.direction && other_v.route() == vehicle.route() {
                let distance = vehicle.get_distance_to_vehicle(other_v);
                
                if distance > 0 && distance < min_distance {
                    min_distance = distance;
                    closest_vehicle = Some(other_v);
                }
            }
        }
        closest_vehicle
    }
}
