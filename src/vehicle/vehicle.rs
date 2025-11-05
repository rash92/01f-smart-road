use crate::constants::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

static NEXT_VEHICLE_ID: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    North, // Moving Up (from South)
    South, // Moving Down (from North)
    East,  // Moving Right (from West)
    West,  // Moving Left (from East)
}

impl Direction {
    pub fn turn(&self, route: Route) -> Direction {
        match (self, route) {
            (dir, Route::Straight) => *dir, // No change

            // Right turns
            (Direction::North, Route::Right) => Direction::East,
            (Direction::East, Route::Right) => Direction::South,
            (Direction::South, Route::Right) => Direction::West,
            (Direction::West, Route::Right) => Direction::North,

            // Left turns
            (Direction::North, Route::Left) => Direction::West,
            (Direction::West, Route::Left) => Direction::South,
            (Direction::South, Route::Left) => Direction::East,
            (Direction::East, Route::Left) => Direction::North,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Right,    // r
    Straight, // s
    Left,     // l
}

#[derive(Debug, Copy, Clone)]
pub struct Position {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub direction: Direction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VelocityTier {
    Slow = 200,
    Medium = 400,
    Fast = 600,
}

#[derive(Clone, Debug)]
pub struct Vehicle {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub id: u32,

    pub start_direction: Direction,
    pub direction: Direction,
    pub end_direction: Direction,
    pub current_velocity: i32,
    pub route: Route,
    pub has_turned: bool,
    pub waiting_at_intersection: bool,
    pub in_intersection: bool,
    pub past_intersection: bool,
    pub turn_x: i32,
    pub turn_y: i32,
    pub time_in_system: Duration,
    pub waiting: bool,
}

impl Vehicle {
    /// Create a new vehicle
    pub fn new(direction: Direction, route: Route, speed: i32) -> Self {
        let (turn_x, turn_y) = calculate_turn_point(direction, route);
        let (x, y, w, h) = calculate_start_position(direction, route);

        Vehicle {
            x,
            y,
            w,
            h,
            id: NEXT_VEHICLE_ID.fetch_add(1, Ordering::SeqCst),
            start_direction: direction,
            direction,
            end_direction: direction.turn(route),
            current_velocity: speed,
            route,
            has_turned: false,
            waiting_at_intersection: false,
            in_intersection: false,
            past_intersection: false,
            turn_x: turn_x - w as i32 / 2,
            turn_y: turn_y - h as i32 / 2,
            time_in_system: Duration::ZERO,
            waiting: false,
        }
    }

    /// Check if vehicle is still on screen
    pub fn is_on_screen(&self) -> bool {
        match self.direction {
            Direction::North => self.y > -50,
            Direction::South => self.y < 850,
            Direction::East => self.x < 850,
            Direction::West => self.x > -50,
        }
    }

    /// Check if at intersection
    pub fn check_at_intersection(&self) -> bool {
        match self.direction {
            Direction::North => {
                self.y <= INTERSECTION_END && self.y + self.h as i32 >= INTERSECTION_END
            }
            Direction::South => self.y <= INTERSECTION_START,
            Direction::East => self.x <= INTERSECTION_START,
            Direction::West => {
                self.x <= INTERSECTION_END && self.x + self.w as i32 >= INTERSECTION_END
            }
        }
    }

    /// Check intersection entry
    pub fn check_intersection_entry(&mut self) {
        let center_y = self.y + (self.h as i32 / 2);
        let center_x = self.x + (self.w as i32 / 2);

        let entered = match self.direction {
            Direction::North => center_y <= INTERSECTION_END && center_y >= INTERSECTION_START,
            Direction::South => center_y >= INTERSECTION_START && center_y <= INTERSECTION_END,
            Direction::East => center_x >= INTERSECTION_START && center_x <= INTERSECTION_END,
            Direction::West => center_x <= INTERSECTION_END && center_x >= INTERSECTION_START,
        };

        if entered && !self.in_intersection {
            self.in_intersection = true;
            self.waiting_at_intersection = false;
        }
    }

    /// Check intersection exit
    pub fn check_intersection_exit(&mut self) {
        if !self.in_intersection {
            return;
        }

        let center_y = self.y + (self.h as i32 / 2);
        let center_x = self.x + (self.w as i32 / 2);

        let exited = match self.direction {
            Direction::North => center_y < INTERSECTION_START,
            Direction::South => center_y > INTERSECTION_END,
            Direction::East => center_x > INTERSECTION_END,
            Direction::West => center_x < INTERSECTION_START,
        };

        if exited {
            self.in_intersection = false;
            self.past_intersection = true;
        }
    }
}

/// Calculate starting position for a new vehicle
pub fn calculate_start_position(direction: Direction, route: Route) -> (i32, i32, u32, u32) {
    let off_screen: i32 = -(VEHICLE_MAX as i32);
    let lane = LANE_WIDTH as i32;
    let lanes_from_edge = match route {
        Route::Left => 0,
        Route::Straight => 1,
        Route::Right => 2,
    };
    let gap = ((LANE_WIDTH - VEHICLE_MIN) / 2) as i32; // space between lane and vehicle

    match direction {
        Direction::North => (
            CENTER_X + lanes_from_edge * lane + gap,
            SCREEN_BOTTOM_Y,
            VEHICLE_MIN,
            VEHICLE_MAX,
        ),
        Direction::South => (
            CENTER_X - (1 + lanes_from_edge) * lane + gap,
            off_screen,
            VEHICLE_MIN,
            VEHICLE_MAX,
        ),
        Direction::East => (
            off_screen,
            CENTER_Y + lanes_from_edge * lane + gap,
            VEHICLE_MAX,
            VEHICLE_MIN,
        ),
        Direction::West => (
            SCREEN_RIGHT_X,
            CENTER_Y - (1 + lanes_from_edge) * lane + gap,
            VEHICLE_MAX,
            VEHICLE_MIN,
        ),
    }
}

/// Calculate turn point for a vehicle based on direction and route
pub fn calculate_turn_point(direction: Direction, route: Route) -> (i32, i32) {
    let lane = LANE_WIDTH as i32;

    match (direction, route) {
        // NORTHBOUND
        (Direction::North, Route::Left) => {
            (CENTER_X + CENTER_LANE_OFFSET, CENTER_Y - CENTER_LANE_OFFSET)
        } // North -> West (left lane) (475,425)
        (Direction::North, Route::Right) => (
            CENTER_X + lane * 2 + CENTER_LANE_OFFSET,
            CENTER_Y + lane * 2 + CENTER_LANE_OFFSET,
        ), // North -> East (right lane)  (575, 575)
        (Direction::North, Route::Straight) => (
            CENTER_X + lane + CENTER_LANE_OFFSET,
            CENTER_Y + lane + CENTER_LANE_OFFSET,
        ), // Straight lane center (525,525 )

        // SOUTHBOUND
        (Direction::South, Route::Left) => {
            (CENTER_X - CENTER_LANE_OFFSET, CENTER_Y + CENTER_LANE_OFFSET)
        } // South -> East (left lane) (425,475)
        (Direction::South, Route::Right) => (
            CENTER_X - lane * 2 - CENTER_LANE_OFFSET,
            CENTER_Y - lane * 2 - CENTER_LANE_OFFSET,
        ), // South -> West (right lane) (325,325)
        (Direction::South, Route::Straight) => (
            CENTER_X - lane - CENTER_LANE_OFFSET,
            CENTER_Y + lane - CENTER_LANE_OFFSET,
        ), // Straight lane center (475,475)

        // EASTBOUND
        (Direction::East, Route::Left) => {
            (CENTER_X + CENTER_LANE_OFFSET, CENTER_Y + CENTER_LANE_OFFSET)
        } // East -> North (left lane) (475, 475)
        (Direction::East, Route::Right) => (
            CENTER_X - lane * 2 - CENTER_LANE_OFFSET,
            CENTER_Y + lane * 2 + CENTER_LANE_OFFSET,
        ), // East -> South (right lane) (325, 575)
        (Direction::East, Route::Straight) => (
            CENTER_X + lane + CENTER_LANE_OFFSET,
            CENTER_Y + lane + CENTER_LANE_OFFSET,
        ), // Straight lane center (525,525)

        // WESTBOUND
        (Direction::West, Route::Left) => {
            (CENTER_X - CENTER_LANE_OFFSET, CENTER_Y - CENTER_LANE_OFFSET)
        } // West -> South (left lane) (425, 425)
        (Direction::West, Route::Right) => (
            CENTER_X + lane * 2 + CENTER_LANE_OFFSET,
            CENTER_Y - lane * 2 - CENTER_LANE_OFFSET,
        ), // West -> North (right lane) (575, 325)
        (Direction::West, Route::Straight) => (
            CENTER_X - lane - CENTER_LANE_OFFSET,
            CENTER_Y - lane - CENTER_LANE_OFFSET,
        ), // Straight lane center (325,325)
    }
}
