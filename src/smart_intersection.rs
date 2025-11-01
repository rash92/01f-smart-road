use crate::constants::*;
use crate::stats::{display_statistics, display_stats_overlay};
use crate::vehicle::Vehicle;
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
                    /*  println!(
                        "Close call detected between vehicles {} and {}",
                        vehicles[i].id, vehicles[j].id
                    ); */
                }
            }
        }

        /*  if close_calls_this_frame > 0 {
            println!(
                "Frame close calls: {}, Total close calls detected this frame: {}",
                close_calls_this_frame, close_calls_this_frame
            );
        } */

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
}
