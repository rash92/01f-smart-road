use crate::constants::*;
use crate::vehicle::{Direction, Position, Route, Vehicle};
use std::time::Duration;

impl Position {
    /// Check if two positions overlap with a safety margin
    pub fn is_overlapping(&self, other: &Position, safety: i32) -> bool {
        // Get the standard bounds of the current car (self)
        let mut self_x1 = self.x;
        let mut self_y1 = self.y;
        let mut self_x2 = self.x + self.w as i32;
        let mut self_y2 = self.y + self.h as i32;

        // Extend the bounds based on the direction and safety distance
        match self.direction {
            Direction::North => {
                self_y1 -= safety;
            }
            Direction::South => {
                self_y2 += safety;
            }
            Direction::East => {
                self_x2 += safety;
            }
            Direction::West => {
                self_x1 -= safety;
            }
        }

        // Get the standard bounds of the other car
        let other_x1 = other.x;
        let other_y1 = other.y;
        let other_x2 = other.x + other.w as i32;
        let other_y2 = other.y + other.h as i32;

        // Use the Separation Axis Theorem (SAT) non-overlapping check
        let is_not_overlapping = self_x2 <= other_x1
            || self_x1 >= other_x2
            || self_y2 <= other_y1
            || self_y1 >= other_y2;

        !is_not_overlapping
    }
}

impl Vehicle {
    /// Check if vehicle is in the same lane as another
    pub fn same_lane(&self, other: &Vehicle) -> bool {
        self.id != other.id
            && self.start_direction == other.start_direction
            && self.route == other.route
    }

    /// Check if vehicle has priority over another
    pub fn has_priority(&self, other: &Vehicle) -> bool {
        self.time_in_system > other.time_in_system
    }

    /// Check if there's space before the intersection
    pub fn space_before_intersection(&self, all_vehicles: Vec<Vehicle>) -> bool {
        !self.check_at_intersection()
            && !self.in_intersection
            && all_vehicles
                .into_iter()
                .filter(|vehicle| {
                    vehicle.same_lane(self)
                        && vehicle.time_in_system > self.time_in_system
                        && !vehicle.in_intersection
                })
                .all(|vehicle| !vehicle.check_at_intersection())
    }

    /// Get list of vehicles that could potentially collide
    pub fn get_potential_collision_vehicles(&self, all_vehicles: Vec<Vehicle>) -> Vec<Vehicle> {
        match self.route {
            Route::Right => vec![],
            Route::Left => all_vehicles
                .into_iter()
                .filter(|vehicle| vehicle.id != self.id)
                .collect::<Vec<Vehicle>>(),
            Route::Straight => all_vehicles
                .into_iter()
                .filter(|vehicle| vehicle.id != self.id)
                .collect::<Vec<Vehicle>>(),
        }
    }

    // return is bool for if it's an emergency (crash or close call) if both move and bool for if self can move if other stays still
    pub fn emergency_check(
        &self,
        other: &Vehicle,
        dt: std::time::Duration,
        close_call_counter: &mut u32,
        _should_log: bool,
        suppress_logs: bool,
    ) -> (bool, bool, Option<(u32, u32)>, Option<(u32, u32)>) {
        // at least 1 to find current and next frame
        let emergency_frames = 1;
        let own_trajectory =
            super::trajectory::get_trajectory(self, self.current_velocity, dt, emergency_frames);
        let other_trajectory =
            super::trajectory::get_trajectory(other, other.current_velocity, dt, emergency_frames);
        let can_move = !own_trajectory[1]
            .0
            .is_overlapping(&other_trajectory[0].0, SAFE_DISTANCE);

        let mut crash_pair: Option<(u32, u32)> = None;
        let mut close_pair: Option<(u32, u32)> = None;

        for t in 0..=emergency_frames as usize {
            if self.id != other.id
                && own_trajectory[t]
                    .0
                    .is_overlapping(&other_trajectory[t].0, SAFE_DISTANCE)
            {
                // --- Log Close Call/Violation ---
                if !suppress_logs {
                    *close_call_counter += 1;
                    close_pair = Some((self.id, other.id));
                }

                if t == 0 {
                    crash_pair = Some((self.id, other.id));
                }

                // Logging is handled centrally by GameState to avoid duplicate prints.
                // The emergency check still updates the close call counter and returns
                // crash/close pairs for the caller to decide how to report them.

                return (true, can_move, crash_pair, close_pair);
            }
        }
        (false, true, None, close_pair)
    }

    /// Check if vehicle will collide with another
    pub fn will_collide(&self, other: &Vehicle, time_per_frame: Duration, frames: u32) -> bool {
        let own_trajectory =
            super::trajectory::get_trajectory(self, self.current_velocity, time_per_frame, frames);
        let other_trajectory = super::trajectory::get_trajectory(
            other,
            other.current_velocity,
            time_per_frame,
            frames,
        );

        // Don't check against self, and give priority to cars that spawned first
        if self.id == other.id || self.has_priority(other) {
            return false;
        }

        for t in 1..own_trajectory.len() {
            let own_position = own_trajectory[t].0;
            let other_position = other_trajectory[t].0;
            let other_position_prev = other_trajectory[t - 1].0;

            if own_position.is_overlapping(&other_position, 0)
                || own_position.is_overlapping(&other_position_prev, 0)
            {
                return true;
            }
        }
        false
    }
}

/// Check if it's safe for a vehicle to move
pub fn is_safe_to_move(
    vehicle: &Vehicle,
    all_vehicles: Vec<Vehicle>,
    time_per_frame: Duration,
    frames: u32,
) -> bool {
    vehicle.space_before_intersection(all_vehicles.clone())
        || !vehicle
            .get_potential_collision_vehicles(all_vehicles)
            .iter()
            .any(|other| vehicle.will_collide(other, time_per_frame, frames))
}

/// Emergency collision check
pub fn emergency_check(
    vehicle: &Vehicle,
    all_vehicles: Vec<Vehicle>,
    time_per_frame: Duration,
    total_close_calls: &mut u32,
) -> Option<(u32, u32)> {
    let own_trajectory =
        super::trajectory::get_trajectory(vehicle, vehicle.current_velocity, time_per_frame, 2);

    for other in all_vehicles.iter() {
        if vehicle.id == other.id {
            continue;
        }

        let other_trajectory =
            super::trajectory::get_trajectory(other, other.current_velocity, time_per_frame, 2);

        for t in 1..own_trajectory.len().min(other_trajectory.len()) {
            let own_position = own_trajectory[t].0;
            let other_position = other_trajectory[t].0;

            if own_position.is_overlapping(&other_position, 0) {
                *total_close_calls += 1;
                return Some((vehicle.id, other.id));
            }
        }
    }

    None
}
