use rand::Rng;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window; // FIX: Import Window type for Canvas drawing

use std::time::Duration;

// --- GEOMETRY CONSTANTS ---
const ROAD_START_X: i32 = 310;
const ROAD_END_X: i32 = 490;
const ROAD_WIDTH: i32 = ROAD_END_X - ROAD_START_X; // FIX: Defined ROAD_WIDTH (180)
const ROAD_START_Y: i32 = 310;
const ROAD_END_Y: i32 = 490;
const LANE_WIDTH: u32 = 30; // 180 / 6 = 30

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    North, // Moving Up (from South)
    South, // Moving Down (from North)
    East,  // Moving Right (from West)
    West,  // Moving Left (from East)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Right,    // r
    Straight, // s
    Left,     // l
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)] // Store as i32 for easy velocity math
pub enum VelocityTier {
    Slow = 3,
    Medium = 5,
    Fast = 7,
}

#[derive(Clone)]
pub struct Vehicle {
    pub rect: Rect,
    direction: Direction,
    pub current_velocity: VelocityTier,
    color: Color,
    route: Route,
    pub has_turned: bool,
    pub in_intersection: bool,

    // Physics & Stats
    pub time_in_system: Duration,
    pub time_to_clear: Duration, // Time needed to clear the intersection at current speed
    pub distance_to_clear: f32,  // Distance remaining to clear the intersection
}

impl Vehicle {
    pub fn new(direction: Direction) -> Self {
        let mut rng = rand::rng();

        let route = match rng.random_range(0..3) {
            0 => Route::Right,
            1 => Route::Straight,
            2 => Route::Left,
            _ => unreachable!(),
        };

        // Determine starting position and dimensions (AVs are 20/40 wide/heigh)
        let (x, y, w, h) = match (direction, route) {
            // NORTHBOUND (Moves UP) - Uses East Half (X=450 to X=600)
            // Lanes (from left to right): Southbound R (300-350), S (350-400), L (400-450)
            // Lanes (from left to right): Northbound L (450-500), S (500-550), R (550-600)
            (Direction::North, Route::Left) => (465, 900, 20, 40), // Left lane
            (Direction::North, Route::Straight) => (515, 800, 20, 40), // Straight lane
            (Direction::North, Route::Right) => (565, 800, 20, 40), // Right lane

            // SOUTHBOUND (Moves DOWN) - Uses West Half (X=300 to X=350)
            (Direction::South, Route::Left) => (415, -40, 20, 40), // Left lane
            (Direction::South, Route::Straight) => (365, -40, 20, 40), // Straight lane
            (Direction::South, Route::Right) => (315, -40, 20, 40), // Right lane

            // EASTBOUND (Moves RIGHT) - Uses Bottom Half (Y=350 to Y=600)
            (Direction::East, Route::Left) => (-40, 465, 40, 20), // Left lane
            (Direction::East, Route::Straight) => (-40, 515, 40, 20), // Straight lane
            (Direction::East, Route::Right) => (-40, 565, 40, 20), // Right lane

            // WESTBOUND (Moves LEFT) - Uses Top Half (Y=300 to Y=350)
            (Direction::West, Route::Left) => (800, 415, 40, 20), // Left lane
            (Direction::West, Route::Straight) => (800, 365, 40, 20), // Straight lane
            (Direction::West, Route::Right) => (800, 315, 40, 20), // Right lane
        };

        let color = match route {
            Route::Straight => Color::CYAN,
            Route::Right => Color::YELLOW,
            Route::Left => Color::BLUE,
        };

        // All AVs start at the FASTEST speed unless slowed by traffic ahead
        let initial_velocity = VelocityTier::Fast;

        Vehicle {
            rect: Rect::new(x, y, w, h),
            direction,
            current_velocity: initial_velocity,
            color,
            route,
            has_turned: false,
            in_intersection: false,
            time_in_system: Duration::ZERO,
            time_to_clear: Duration::ZERO,
            distance_to_clear: 0.0,
        }
    }

    /// Primary movement and logic update per frame.
    pub fn update(&mut self, dt: Duration) {
        // 1. Update time in system
        self.time_in_system += dt;

        // 2. Calculate movement distance (pixels = speed * time)
        // FIX: Cast VelocityTier (i32) to f32 for multiplication
        let speed_px_per_sec = self.current_velocity as i32 as f32 * 60.0;
        let distance_moved = speed_px_per_sec * dt.as_secs_f32();
        let distance_moved = distance_moved.round() as i32; // Round to nearest pixel for SDL

        // 3. Detect intersection entry (must run BEFORE movement and turning)
        if !self.in_intersection {
            self.check_intersection_entry();
        }

        // 4. Check for and apply turn logic
        if !self.has_turned {
            self.check_and_apply_turn();
        }

        // 5. Apply movement
        match self.direction {
            Direction::North => self.rect.offset(0, -distance_moved),
            Direction::South => self.rect.offset(0, distance_moved),
            Direction::East => self.rect.offset(distance_moved, 0),
            Direction::West => self.rect.offset(-distance_moved, 0),
        }
    }

    /// Checks if the vehicle has crossed the intersection start boundary.
    fn check_intersection_entry(&mut self) {
        let entry_detected = match self.direction {
            Direction::North => self.rect.y() <= ROAD_END_Y, // Top edge crosses Y=490
            Direction::South => self.rect.y() + self.rect.height() as i32 >= ROAD_START_Y, // Bottom edge crosses Y=310
            Direction::East => self.rect.x() + self.rect.width() as i32 >= ROAD_START_X, // Right edge crosses X=310
            Direction::West => self.rect.x() <= ROAD_END_X, // Left edge crosses X=490
        };

        if entry_detected {
            self.in_intersection = true;
        }
    }

    /// Checks if the vehicle has hit its pre-calculated turning coordinate.
    fn check_and_apply_turn(&mut self) {
        // Turn points are specific coordinates inside the intersection (310-490)
        let turn_point = match (self.direction, self.route) {
            // N -> W (Left)
            (Direction::North, Route::Left) => (
                ROAD_END_X - LANE_WIDTH as i32 / 2,
                ROAD_START_Y + LANE_WIDTH as i32 / 2,
            ), // (475, 325)
            // S -> E (Left)
            (Direction::South, Route::Left) => (
                ROAD_START_X + LANE_WIDTH as i32 / 2,
                ROAD_END_Y - LANE_WIDTH as i32 / 2,
            ), // (325, 475)
            // E -> N (Left)
            (Direction::East, Route::Left) => (
                ROAD_END_X - LANE_WIDTH as i32 / 2,
                ROAD_START_Y + LANE_WIDTH as i32 / 2,
            ), // (475, 325)
            // W -> S (Left)
            (Direction::West, Route::Left) => (
                ROAD_START_X + LANE_WIDTH as i32 / 2,
                ROAD_END_Y - LANE_WIDTH as i32 / 2,
            ), // (325, 475)

            // Right turns (Tightest turn, near the corner)
            (Direction::North, Route::Right) => (
                ROAD_END_X - LANE_WIDTH as i32 / 2,
                ROAD_END_Y + LANE_WIDTH as i32 / 2,
            ), // (475, 505) <-- Outside intersection bounds for visual turn
            (Direction::South, Route::Right) => (
                ROAD_START_X + LANE_WIDTH as i32 / 2,
                ROAD_START_Y - LANE_WIDTH as i32 / 2,
            ), // (325, 295) <-- Outside intersection bounds
            (Direction::East, Route::Right) => (
                ROAD_START_X - LANE_WIDTH as i32 / 2,
                ROAD_END_Y - LANE_WIDTH as i32 / 2,
            ), // (295, 475)
            (Direction::West, Route::Right) => (
                ROAD_END_X + LANE_WIDTH as i32 / 2,
                ROAD_START_Y + LANE_WIDTH as i32 / 2,
            ), // (505, 325)

            // Straight: Trigger at center of intersection to signal route completion
            (_, Route::Straight) => (
                ROAD_START_X + ROAD_WIDTH as i32 / 2,
                ROAD_START_Y + ROAD_WIDTH as i32 / 2,
            ), // (400, 400)
        };

        let point_rect = Rect::new(turn_point.0, turn_point.1, 1, 1);

        if self.rect.has_intersection(point_rect) {
            self.apply_turn();
            self.has_turned = true;
        }
    }

    /// Performs the rotation and updates the direction and dimensions.
    fn apply_turn(&mut self) {
        self.direction = match (self.direction, self.route) {
            (dir, Route::Straight) => dir, // No change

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

            // Should be unreachable if Route is correct
            _ => self.direction,
        };

        // Swap width/height if we flipped between vertical <-> horizontal movement
        let (w, h) = (self.rect.width(), self.rect.height());
        if (w > h && matches!(self.direction, Direction::North | Direction::South))
            || (h > w && matches!(self.direction, Direction::East | Direction::West))
        {
            let center = self.rect.center();
            let new_w = h;
            let new_h = w;
            self.rect = Rect::new(
                center.x - (new_w as i32) / 2,
                center.y - (new_h as i32) / 2,
                new_w,
                new_h,
            );
        }
    }

    /// Calculates the remaining distance and time required to clear the intersection.
    /// Needs to be called by the SIM manager when the vehicle enters the intersection.
    pub fn calculate_exit_metrics(&mut self) {
        // Distance is calculated from the current leading edge to the intersection exit line.
        let distance_to_exit: f32 = match self.direction {
            Direction::North => self.rect.y() as f32 - ROAD_START_Y as f32, // Distance from front (Y) to Y=310
            Direction::South => {
                ROAD_END_Y as f32 - (self.rect.y() + self.rect.height() as i32) as f32
            } // Distance from back (Y+H) to Y=490
            Direction::East => {
                ROAD_END_X as f32 - (self.rect.x() + self.rect.width() as i32) as f32
            } // Distance from back (X+W) to Y=490
            Direction::West => self.rect.x() as f32 - ROAD_START_X as f32, // Distance from front (X) to X=310
        }
        .abs(); // Always a positive distance remaining

        self.distance_to_clear = distance_to_exit;

        // Time = Distance / Velocity
        let velocity_fps = self.current_velocity as i32 as f32; // Velocity in pixels per frame
        if velocity_fps > 0.0 {
            let frames_needed = distance_to_exit / velocity_fps;
            // Assuming 60 FPS update rate for conversion
            self.time_to_clear = Duration::from_secs_f32(frames_needed / 60.0);
        } else {
            self.time_to_clear = Duration::MAX;
        }
    }

    /// Public getter for direction
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Public getter for route
    pub fn route(&self) -> Route {
        self.route
    }

    /// Get a reference to the vehicle's rectangle
    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) {
        canvas.set_draw_color(self.color);
        let _ = canvas.fill_rect(self.rect);
    }
}
