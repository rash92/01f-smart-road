use crate::constants::*;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::render::Texture;
use sdl2::video::Window;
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
        let (turn_x, turn_y) = super::movement::calculate_turn_point(direction, route);
        let (x, y, w, h) = super::movement::calculate_start_position(direction, route);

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

    /// Get vehicle's current position
    pub fn get_position(&self) -> Position {
        Position {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
            direction: self.direction,
        }
    }

    /// Update vehicle's position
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

    /// Check if vehicle is still on screen
    pub fn is_on_screen(&self) -> bool {
        // Allow vehicle to fully leave the screen
        match self.direction {
            Direction::North => self.y > -50,
            Direction::South => self.y < 850,
            Direction::East => self.x < 850,
            Direction::West => self.x > -50,
        }
    }

    /// Draw the vehicle
    pub fn draw(&self, canvas: &mut Canvas<Window>, texture: &Texture) {
        let sprite_rect = match self.direction {
            Direction::North => Rect::new(0, 0, 64, 64),
            Direction::South => Rect::new(128, 0, 64, 64),
            Direction::East => Rect::new(64, 0, 64, 64),
            Direction::West => Rect::new(192, 0, 64, 64),
        };
        let _ = canvas.copy(texture, Some(sprite_rect), Some(Rect::new(self.x, self.y, self.w, self.h)));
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