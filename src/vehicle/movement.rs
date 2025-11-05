use crate::constants::*;
use crate::vehicle::{Direction, Position, Vehicle, VelocityTier};
use std::time::Duration;

impl Vehicle {
    /// Get the current position of the vehicle
    pub fn get_position(&self) -> Position {
        Position {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
            direction: self.direction,
        }
    }

    /// Update the vehicle's position from a new Position struct
    pub fn update_position(&mut self, new_position: Position) {
        self.x = new_position.x;
        self.y = new_position.y;
        self.w = new_position.w;
        self.h = new_position.h;
        if self.direction != new_position.direction {
            self.direction = new_position.direction;
            self.has_turned = true;
        }
    }

    /// Primary movement and logic update per frame.
    pub fn update(
        &mut self,
        all_vehicles: Vec<Vehicle>,
        dt: Duration,
        close_call_counter: &mut u32,
    ) -> (Option<(u32, u32)>, Option<(u32, u32)>) {
        // 1. Update time in system
        self.time_in_system += dt;
        let secs_to_pass_intersection =
            (INTERSECTION_END - INTERSECTION_START) as f32 / self.current_velocity as f32;
        let frames_to_pass_intersection =
            (secs_to_pass_intersection / dt.as_secs_f32()).ceil() as u32;

        // 3. Detect intersection entry (must run BEFORE movement and turning)
        if !self.in_intersection {
            // 1. Call is_safe_to_move and capture the results, passing the counter
            let (is_safe, crash_pair, close_pair) = self.is_safe_to_move(
                all_vehicles.clone(),
                dt,
                frames_to_pass_intersection,
                close_call_counter,
            );

            // 2. Check for unique CRASH (t=0) first
            if crash_pair.is_some() {
                // A CRASH (t=0) occurred, return the unique IDs to the main loop for logging
                self.waiting = true;
                return (crash_pair, close_pair);
            }

            // 3. Check for general safety issue (which includes close calls handled by the counter)
            if !is_safe {
                self.waiting = true;
                return (None, close_pair); // No unique crash, just a safety block
            }

            // If safe
            self.waiting = false;
            self.check_intersection_entry();
        }

        // should only enter intersection if it's safe, if this hits then something went wrong and can call it a close call/ crash.
        if self.in_intersection {
            let (is_safe_to_proceed, _, close_pair_data) =
                self.is_safe_to_move(all_vehicles.clone(), dt, 2, close_call_counter);

            // Prioritize returning close_pair if detected
            if close_pair_data.is_some() {
                return (None, close_pair_data);
            }

            if !is_safe_to_proceed {
                return (None, close_pair_data);
            }
        }

        self.update_position(self.calculate_new_position(self.current_velocity as f32, dt));

        if self.in_intersection && !self.past_intersection {
            self.check_intersection_exit()
        }

        // Default return: no crash detected this frame
        (None, None)
    }

    // returns (new_x position, new_y position, new width, new height). if turning width and height get swapped, if not turning they stay the same.
    fn calculate_new_position(&self, velocity: f32, time: Duration) -> Position {
        let (start_x, start_y, turn_x, turn_y, direction, end_direction) = (
            self.x,
            self.y,
            self.turn_x,
            self.turn_y,
            self.direction,
            self.end_direction,
        );

        let (x_to_turn_point, y_to_turn_point) = (turn_x - start_x, turn_y - start_y);
        let time_to_turn_point = match direction {
            Direction::North => -y_to_turn_point as f32 / velocity,
            Direction::South => y_to_turn_point as f32 / velocity,
            Direction::East => x_to_turn_point as f32 / velocity,
            Direction::West => -x_to_turn_point as f32 / velocity,
        };
        let time_after_turn = time.as_secs_f32() - time_to_turn_point;

        // check if going to turn or already turned/ not turning
        if time_after_turn > 0.0 && time_to_turn_point > 0.0 {
            match end_direction {
                Direction::North => Position {
                    x: turn_x,
                    y: turn_y - (velocity * time_after_turn) as i32,
                    w: self.h,
                    h: self.w,
                    direction: end_direction,
                },
                Direction::South => Position {
                    x: turn_x,
                    y: turn_y + (velocity * time_after_turn) as i32,
                    w: self.h,
                    h: self.w,
                    direction: end_direction,
                },
                Direction::East => Position {
                    x: turn_x + (velocity * time_after_turn) as i32,
                    y: turn_y,
                    w: self.h,
                    h: self.w,
                    direction: end_direction,
                },
                Direction::West => Position {
                    x: turn_x - (velocity * time_after_turn) as i32,
                    y: turn_y,
                    w: self.h,
                    h: self.w,
                    direction: end_direction,
                },
            }
        } else {
            match direction {
                Direction::North => Position {
                    x: start_x,
                    y: start_y - (velocity * time.as_secs_f32()) as i32,
                    w: self.w,
                    h: self.h,
                    direction,
                },
                Direction::South => Position {
                    x: start_x,
                    y: start_y + (velocity * time.as_secs_f32()) as i32,
                    w: self.w,
                    h: self.h,
                    direction,
                },
                Direction::East => Position {
                    x: start_x + (velocity * time.as_secs_f32()) as i32,
                    y: start_y,
                    w: self.w,
                    h: self.h,
                    direction,
                },
                Direction::West => Position {
                    x: start_x - (velocity * time.as_secs_f32()) as i32,
                    y: start_y,
                    w: self.w,
                    h: self.h,
                    direction,
                },
            }
        }
    }

    /// Check if it's safe for the vehicle to move
    pub fn is_safe_to_move(
        &self,
        all_vehicles: Vec<Vehicle>,
        time_per_frame: Duration,
        frames: u32,
        close_call_counter: &mut u32,
    ) -> (bool, Option<(u32, u32)>, Option<(u32, u32)>) {
        crate::smart_intersection::is_safe_to_move(
            self,
            all_vehicles,
            time_per_frame,
            frames,
            close_call_counter,
        )
    }
}
