use crate::constants::*;
use rand::Rng;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::render::Texture;
use sdl2::video::Window;
use std::time::{Duration, Instant};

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

// TODO: not yet used
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)] // Store as i32 for easy velocity math
pub enum VelocityTier {
    Stop = 0,   // Stop the vehicle
    Slow = 1,   // 1 px/frame
    Medium = 2, // 2 px/frame (default)
    Fast = 5,   // 5 px/frame (exiting)
}

#[derive(Clone)]
pub struct Vehicle {
    pub rect: Rect,
    pub direction: Direction,
    pub original_direction: Direction,
    pub current_velocity: VelocityTier,
    route: Route,
    pub has_turned: bool,
    pub in_intersection: bool,

    // Physics & Stats
    pub time_in_system: Duration,
    pub time_to_clear: Duration, // Time needed to clear the intersection at current speed
    pub distance_to_clear: f32,  // Distance remaining to clear the intersection
}

impl Vehicle {
    pub fn new(direction: Direction, route: Route) -> Self {
        // Determine starting position and dimensions (AVs are 20/40 wide/heigh)
        let off_screen: i32 = -(VEHICLE_MAX as i32);
        let lane = LANE_WIDTH as i32;
        let gap = ((LANE_WIDTH - VEHICLE_MIN) / 2) as i32; // space between lane and vehicle

        let (x, y, w, h) = match (direction, route) {
            // NORTHBOUND (Moves UP) - Uses East Half (X=450 to X=600)
            // Lanes (from left to right): Southbound R (300-350), S (350-400), L (400-450)
            // Lanes (from left to right): Northbound L (450-500), S (500-550), R (550-600)
            (Direction::North, Route::Left) => {
                (CENTER_X + gap, SCREEN_BOTTOM_Y, VEHICLE_MIN, VEHICLE_MAX)
            } // Left lane (465,900,20,40)
            (Direction::North, Route::Straight) => (
                CENTER_X + lane + gap,
                SCREEN_BOTTOM_Y,
                VEHICLE_MIN,
                VEHICLE_MAX,
            ), // Straight lane (515, 900, 20, 40)
            (Direction::North, Route::Right) => (
                CENTER_X + lane * 2 + gap,
                SCREEN_BOTTOM_Y,
                VEHICLE_MIN,
                VEHICLE_MAX,
            ), // Right lane  (565, 900, 20, 40)

            // SOUTHBOUND (Moves DOWN) - Uses West Half (X=300 to X=350)
            (Direction::South, Route::Left) => {
                (CENTER_X - lane + gap, off_screen, VEHICLE_MIN, VEHICLE_MAX)
            } // Left lane (415, -40, 20, 40)
            (Direction::South, Route::Straight) => (
                CENTER_X - lane * 2 + gap,
                off_screen,
                VEHICLE_MIN,
                VEHICLE_MAX,
            ), // Straight lane (365, -40, 20, 40)
            (Direction::South, Route::Right) => (
                CENTER_X - lane * 3 + gap,
                off_screen,
                VEHICLE_MIN,
                VEHICLE_MAX,
            ), // Right lane (315, -40, 20, 40)

            // EASTBOUND (Moves RIGHT) - Uses Bottom Half (Y=350 to Y=600)
            (Direction::East, Route::Left) => {
                (off_screen, CENTER_Y + gap, VEHICLE_MAX, VEHICLE_MIN)
            } // Left lane (-40, 465, 40, 20)
            (Direction::East, Route::Straight) => {
                (off_screen, CENTER_Y + lane + gap, VEHICLE_MAX, VEHICLE_MIN)
            } // Straight lane (-40, 515, 40, 20)
            (Direction::East, Route::Right) => (
                off_screen,
                CENTER_Y + lane * 2 + gap,
                VEHICLE_MAX,
                VEHICLE_MIN,
            ), // Right lane (-40, 565, 40, 20)

            // WESTBOUND (Moves LEFT) - Uses Top Half (Y=300 to Y=350)
            (Direction::West, Route::Left) => (
                SCREEN_RIGHT_X,
                CENTER_Y - lane + gap,
                VEHICLE_MAX,
                VEHICLE_MIN,
            ), // Left lane
            (Direction::West, Route::Straight) => (
                SCREEN_RIGHT_X,
                CENTER_Y - lane * 2 + gap,
                VEHICLE_MAX,
                VEHICLE_MIN,
            ), // Straight lane
            (Direction::West, Route::Right) => (
                SCREEN_RIGHT_X,
                CENTER_Y - lane * 3 + gap,
                VEHICLE_MAX,
                VEHICLE_MIN,
            ), // Right lane
        };

        // All AVs start at the MEDIUM (default) speed unless slowed by traffic ahead
        let initial_velocity = VelocityTier::Medium; // Was Slow

        Vehicle {
            rect: Rect::new(x, y, w, h),
            direction,
            original_direction: direction,
            current_velocity: initial_velocity,
            route,
            has_turned: false,
            in_intersection: false,
            time_in_system: Duration::ZERO,
            time_to_clear: Duration::ZERO,
            distance_to_clear: 0.0,
        }
    }

    /// Public getter for original_direction
    pub fn original_direction(&self) -> Direction { // <-- ADD THIS FUNCTION
        self.original_direction
    }

    pub fn can_spawn(
        vehicles: &[Vehicle],
        direction: Direction,
        route: Route,
        _current_instant: Instant, // Parameter no longer needed for time check
        _last_spawn: Option<Instant>, // Parameter no longer needed for time check
    ) -> bool {
        // REMOVED Time check:
        // const MIN_SPAWN_INTERVAL: Duration = Duration::from_millis(120); // roughly 7 frames between each vehicle spawn
        // if let Some(last) = last_spawn {
        //     if current_instant.duration_since(last) < MIN_SPAWN_INTERVAL {
        //         return false;
        //     }
        // }

        // Lane-aware distance check (KEEP THIS)
        for v in vehicles
            .iter()
            .filter(|v| v.direction == direction && v.route == route)
        {
            let distance = match direction {
                Direction::North => SCREEN_BOTTOM_Y - v.rect.y(),
                Direction::South => v.rect.y() - -(VEHICLE_MAX as i32),
                Direction::East => v.rect.x() - -(VEHICLE_MAX as i32),
                Direction::West => SCREEN_RIGHT_X - v.rect.x(),
            };

            if distance < SAFE_DISTANCE + VEHICLE_MAX as i32 {
                return false;
            }
        }
        true // Only distance prevents spawning now
    }

    /// Primary movement and logic update per frame.
        pub fn update(&mut self, dt: Duration) {
        // 1. Update time in system (still useful for stats)
        self.time_in_system += dt;

        // 2. Calculate movement distance (pixels = speed_px_per_frame)
        let distance_moved = self.current_velocity as i32;

        // 3. Detect intersection entry (must run BEFORE movement and turning)
        if !self.in_intersection {
            self.check_intersection_entry();
        }

        // 4. Check for and apply turn logic
        if !self.has_turned {
            self.check_and_apply_turn();
        }

        // 5. Apply movement
        
        // --- ADDED CHECK FOR STOP ---
        // If told to Stop, we only apply movement if we are *already*
        // inside the intersection (to avoid blocking entry).
        // If we are *approaching* the intersection, this will
        // effectively freeze the car just before the line.
        if self.current_velocity == VelocityTier::Stop && !self.in_intersection {
            // Do not move
            return;
        }
        // --- END ADDED CHECK ---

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

    /// Checks if the vehicle has reached its pre-calculated turning coordinate
    /// and applies the turn when its center passes the turn point.
    fn check_and_apply_turn(&mut self) {
        let lane = LANE_WIDTH as i32;

        // Determine turn point based on **original direction** and route
        let (turn_x, turn_y) = match (self.direction, self.route) {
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
                CENTER_X + lane - CENTER_LANE_OFFSET,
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
        };

        // Define small rectangle around turn point (10x10 region)
        let turn_region = Rect::new(turn_x - 5, turn_y - 5, 10, 10);

        // Check if car's center is in turn region
        let center = self.rect.center();
        if turn_region.contains_point(center) {
            // Snap center to exact lane center
            let (w, h) = (self.rect.width(), self.rect.height());
            self.rect = Rect::new(turn_x - (w as i32) / 2, turn_y - (h as i32) / 2, w, h);

            // Apply the turn (updates direction and swaps width/height if needed)
            self.apply_turn();
            self.has_turned = true;
        }
    }

    // TODO:Optional change to Use a Rotation Queue, dont swapping the dimentions, simply update the movement direction.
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
        };

        // Swap width/height if we flipped between vertical <-> horizontal
        let (w, h) = (self.rect.width(), self.rect.height());
        if (w > h && matches!(self.direction, Direction::North | Direction::South))
            || (h > w && matches!(self.direction, Direction::East | Direction::West))
        {
            let center = self.rect.center();
            self.rect = Rect::new(center.x - (h as i32) / 2, center.y - (w as i32) / 2, h, w);
        }
    }

    /// Calculates the remaining distance and time required to clear the intersection.
    /// Needs to be called by the SIM manager when the vehicle enters the intersection.
    // TODO: not yet used
    // #[allow(dead_code)]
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
        // let velocity_fps = self.current_velocity as i32 as f32; // Velocity in pixels per frame
        let velocity_sec = self.velocity_in_px_per_sec(); // Use helper (pixels/sec)

        if velocity_sec > 0.0 {
            let seconds_needed = distance_to_exit / velocity_sec;
            // Assuming 60 FPS update rate for conversion // <--- Comment no longer relevant
            self.time_to_clear = Duration::from_secs_f32(seconds_needed); // <-- FIXED
        } else {
            self.time_to_clear = Duration::MAX;
        }
    }

    /// Calculates the distance (in pixels) from the leading edge of 'self'
    /// to the leading edge of 'other_v'. Used for intra-lane safety.
    pub fn get_distance_to_vehicle(&self, other_v: &Vehicle) -> i32 {
        match self.direction {
            // Self (Northbound, moving up) is behind other_v.
            // Distance = other_v's bottom edge (ahead) - self's top edge (behind)
            Direction::North => other_v.rect.y() + other_v.rect.height() as i32 - self.rect.y(),
            
            // Self (Southbound, moving down) is behind other_v.
            // Distance = self's bottom edge (behind) - other_v's top edge (ahead)
            Direction::South => self.rect.y() + self.rect.height() as i32 - other_v.rect.y(),
            
            // Self (Eastbound, moving right) is behind other_v.
            // Distance = other_v's left edge (ahead) - self's right edge (behind)
            Direction::East => other_v.rect.x() - (self.rect.x() + self.rect.width() as i32),
            
            // Self (Westbound, moving left) is behind other_v.
            // Distance = self's left edge (behind) - other_v's right edge (ahead)
            Direction::West => self.rect.x() - (other_v.rect.x() + other_v.rect.width() as i32),
        }
    }

    // Needed for the inter-lane check
    pub fn distance_to_enter_intersection(&self) -> f32 {
        let leading_edge = match self.direction {
            Direction::North => self.rect.y(),
            Direction::South => self.rect.y() + self.rect.height() as i32,
            Direction::East => self.rect.x() + self.rect.width() as i32,
            Direction::West => self.rect.x(),
        };
        
        // Intersection start is 300, end is 600 [cite: 156]
        let intersection_start_line = match self.direction {
            Direction::North => 600, // For Northbound, intersection starts at Y=600
            Direction::South => 300, // For Southbound, intersection starts at Y=300
            Direction::East => 300,  // For Eastbound, intersection starts at X=300
            Direction::West => 600,  // For Westbound, intersection starts at X=600
        };
        
        (leading_edge - intersection_start_line).abs() as f32
    }

    pub fn velocity_in_px_per_sec(&self) -> f32 {
        // Current velocity (px/frame) * 60 frames/sec = px/sec [cite: 271]
        // This calculation remains correct as long as the game is capped at 60fps
        self.current_velocity as i32 as f32 * 60.0
    }

    // Simple check for vehicles that are close to the intersection but not yet committed
    pub fn is_near_intersection(&self) -> bool {
        // Arbitrary threshold: 50 pixels from the intersection line.
        self.distance_to_enter_intersection() < 50.0
    }

    /// Public getter for direction
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Public getter for route
    // TODO: not yet used
    #[allow(dead_code)]
    pub fn route(&self) -> Route {
        self.route
    }

    /// Get a reference to the vehicle's rectangle
    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>, texture: &Texture) {
        let sprite_rect = match self.direction {
            Direction::North => Rect::new(0, 0, 64, 64),
            Direction::South => Rect::new(128, 0, 64, 64),
            Direction::East => Rect::new(64, 0, 64, 64),
            Direction::West => Rect::new(192, 0, 64, 64),
        };
        let _ = canvas.copy(texture, sprite_rect, self.rect);
    }

    /// method to check if a vehicle is still on screen
    pub fn is_on_screen(&self) -> bool {
        let rect = self.rect();
        // Allow vehicle to fully leave the screen
        match self.direction() {
            Direction::North => rect.y() > -50,
            Direction::South => rect.y() < 850,
            Direction::East => rect.x() < 850,
            Direction::West => rect.x() > -50,
        }
    }

    pub fn gen_random_route(rng: &mut impl Rng) -> Route {
        let random_route = match rng.random_range(0..3) {
            0 => Route::Right,
            1 => Route::Straight,
            2 => Route::Left,
            _ => unreachable!(),
        };
        random_route
    }

    pub fn gen_random_direction(rng: &mut impl Rng) -> Direction {
        let random_dir = match rng.random_range(0..4) {
            0 => Direction::North,
            1 => Direction::South,
            2 => Direction::East,
            3 => Direction::West,
            _ => unreachable!(),
        };
        random_dir
    }

    pub fn has_cleared_intersection(&self) -> bool {
        // Can't have cleared if it never entered
        if !self.in_intersection {
            return false;
        }

        match self.direction {
            // Back of car (y + height) is above exit line (300)
            Direction::North => self.rect.y() + self.rect.height() as i32 <= INTERSECTION_START,
            
            // Back of car (y) is below exit line (600)
            Direction::South => self.rect.y() >= INTERSECTION_END,
            
            // Back of car (x) is past exit line (600)
            Direction::East => self.rect.x() >= INTERSECTION_END,
            
            // Back of car (x + width) is before exit line (300)
            Direction::West => self.rect.x() + self.rect.width() as i32 <= INTERSECTION_START,
        }
    }
}
