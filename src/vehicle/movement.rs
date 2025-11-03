use crate::constants::*;
use crate::vehicle::{Direction, Position, Route, Vehicle};
use std::time::Duration;

/// Calculate starting position for a new vehicle
pub fn calculate_start_position(direction: Direction, route: Route) -> (i32, i32, u32, u32) {
    let lane_offset = match route {
        Route::Left => 0,
        Route::Straight => LANE_WIDTH as i32,
        Route::Right => 2 * LANE_WIDTH as i32,
    };

    match direction {
        Direction::North => (
            ROAD_START_X + lane_offset,
            SCREEN_BOTTOM_Y,
            VEHICLE_MIN,
            VEHICLE_MAX,
        ),
        Direction::South => (
            ROAD_END_X - lane_offset - VEHICLE_MIN as i32,
            -(VEHICLE_MAX as i32),
            VEHICLE_MIN,
            VEHICLE_MAX,
        ),
        Direction::East => (
            -(VEHICLE_MAX as i32),
            ROAD_START_Y + lane_offset,
            VEHICLE_MAX,
            VEHICLE_MIN,
        ),
        Direction::West => (
            SCREEN_RIGHT_X,
            ROAD_END_Y - lane_offset - VEHICLE_MIN as i32,
            VEHICLE_MAX,
            VEHICLE_MIN,
        ),
    }
}

/// Calculate turn point for a vehicle based on direction and route
pub fn calculate_turn_point(direction: Direction, route: Route) -> (i32, i32) {
    match (direction, route) {
        (Direction::North, Route::Left) => (CENTER_X - CENTER_LANE_OFFSET, CENTER_Y),
        (Direction::North, Route::Straight) => (0, 0),
        (Direction::North, Route::Right) => (CENTER_X + CENTER_LANE_OFFSET, CENTER_Y),

        (Direction::South, Route::Left) => (CENTER_X + CENTER_LANE_OFFSET, CENTER_Y),
        (Direction::South, Route::Straight) => (0, 0),
        (Direction::South, Route::Right) => (CENTER_X - CENTER_LANE_OFFSET, CENTER_Y),

        (Direction::East, Route::Left) => (CENTER_X, CENTER_Y - CENTER_LANE_OFFSET),
        (Direction::East, Route::Straight) => (0, 0),
        (Direction::East, Route::Right) => (CENTER_X, CENTER_Y + CENTER_LANE_OFFSET),

        (Direction::West, Route::Left) => (CENTER_X, CENTER_Y + CENTER_LANE_OFFSET),
        (Direction::West, Route::Straight) => (0, 0),
        (Direction::West, Route::Right) => (CENTER_X, CENTER_Y - CENTER_LANE_OFFSET),
    }
}

impl Vehicle {
    /// Main update method - handles movement and logic
    pub fn update(
        &mut self,
        all_vehicles: Vec<Vehicle>,
        dt: Duration,
        total_close_calls: &mut u32,
    ) -> Option<(u32, u32)> {
        self.time_in_system += dt;
        let secs_to_pass_intersection =
            (INTERSECTION_END - INTERSECTION_START) as f32 / self.current_velocity as f32;
        let frames_to_pass_intersection =
            (secs_to_pass_intersection / dt.as_secs_f32()).ceil() as u32;

        if !self.in_intersection {
            if !super::collision::is_safe_to_move(
                self,
                all_vehicles.clone(),
                dt,
                frames_to_pass_intersection,
            ) {
                self.waiting = true;
                return None;
            }
            self.waiting = false;
            self.check_intersection_entry();
        }

        if self.in_intersection
            && !super::collision::is_safe_to_move(self, all_vehicles.clone(), dt, 2)
        {
            return None;
        }

        self.move_vehicle(dt);
        self.apply_turn();
        self.check_intersection_exit();

        super::collision::emergency_check(self, all_vehicles, dt, total_close_calls)
    }

    /// Move the vehicle based on its velocity
    fn move_vehicle(&mut self, dt: Duration) {
        let distance = self.current_velocity as f32 * dt.as_secs_f32();

        match self.direction {
            Direction::North => self.y -= distance as i32,
            Direction::South => self.y += distance as i32,
            Direction::East => self.x += distance as i32,
            Direction::West => self.x -= distance as i32,
        }
    }

    /// Apply turn if at turn point
    fn apply_turn(&mut self) {
        if self.has_turned || self.route == Route::Straight {
            return;
        }

        let should_turn = match self.direction {
            Direction::North => self.y <= self.turn_y,
            Direction::South => self.y >= self.turn_y,
            Direction::East => self.x >= self.turn_x,
            Direction::West => self.x <= self.turn_x,
        };

        if should_turn {
            self.x = self.turn_x;
            self.y = self.turn_y;
            self.direction = self.end_direction;
            self.has_turned = true;
            std::mem::swap(&mut self.w, &mut self.h);
        }
    }
}