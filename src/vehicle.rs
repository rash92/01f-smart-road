use crate::constants::*;
use rand::Rng;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::render::Texture;
use sdl2::video::Window;
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicU32, Ordering};
static NEXT_VEHICLE_ID: AtomicU32 = AtomicU32::new(0);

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)] // Store as i32 for easy velocity math
pub enum VelocityTier {
    Slow = 3,
    Medium = 5,
    Fast = 7,
}

#[derive(Clone)]
pub struct Vehicle {
    // pub rect: Rect,
    pub x: f32,
    pub y: f32,
    pub w: u32,
    pub h: u32,
    pub id: u32, // a unique ID for tracking

    pub direction: Direction,
    // pub current_velocity: VelocityTier,
    pub current_velocity: i32, // Use i32 for 1/7th logic
    pub cruising_speed: i32, // This is the speed set at spawn
    route: Route,
    pub has_turned: bool,
    pub in_intersection: bool,

    // Physics & Stats
    pub time_in_system: Duration,
    pub time_to_clear: Duration, // Time needed to clear the intersection at current speed
    pub distance_to_clear: f32,  // Distance remaining to clear the intersection
}

impl Vehicle {
    pub fn new(direction: Direction, route: Route, speed: i32) -> Self {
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

        // All AVs start at the FASTEST speed
        // let initial_velocity_tier = VelocityTier::Fast; // [src: 257]
        // let initial_velocity = initial_velocity_tier as i32; // e.g., 7

        Vehicle {
            x: x as f32,
            y: y as f32,
            w,
            h,
            id: NEXT_VEHICLE_ID.fetch_add(1, Ordering::SeqCst),
            direction,
            current_velocity: speed,
            cruising_speed: speed,
            route,
            has_turned: false,
            in_intersection: false,
            time_in_system: Duration::ZERO,
            time_to_clear: Duration::ZERO,
            distance_to_clear: 0.0,
        }
    }

    pub fn can_spawn(
        vehicles: &[Vehicle],
        direction: Direction,
        route: Route,
        current_instant: Instant,
        last_spawn: Option<Instant>,
    ) -> bool {
        const MIN_SPAWN_INTERVAL: Duration = Duration::from_millis(240);

        // Time check
        if let Some(last) = last_spawn {
            if current_instant.duration_since(last) < MIN_SPAWN_INTERVAL {
                return false;
            }
        }

        // Lane-aware distance check
        for v in vehicles
            .iter()
            .filter(|v| v.direction == direction && v.route == route)
        {
            let distance = match direction {
                Direction::North => SCREEN_BOTTOM_Y - v.y.round() as i32,
                Direction::South => v.y.round() as i32 - -(VEHICLE_MAX as i32),
                Direction::East => v.x.round() as i32 - -(VEHICLE_MAX as i32),
                Direction::West => SCREEN_RIGHT_X - v.x.round() as i32,
            };

            if distance < SAFE_DISTANCE + VEHICLE_MAX as i32 {
                return false;
            }
        }
        true
    }

    /// Primary movement and logic update per frame.
    pub fn update(&mut self, dt: Duration) {
        // 1. Update time in system
        self.time_in_system += dt;

        // 2. Calculate movement distance (pixels = speed * time)
        // Cast VelocityTier (i32) to f32 for multiplication
        let speed_px_per_sec = self.current_velocity as i32 as f32 * 60.0;
        let distance_moved = speed_px_per_sec * dt.as_secs_f32();
        // let distance_moved = distance_moved.round() as i32; // Round to nearest pixel for SDL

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
            Direction::North => self.y -= distance_moved,
            Direction::South => self.y += distance_moved,
            Direction::East => self.x += distance_moved,
            Direction::West => self.x -= distance_moved,
        }
    }

    /// Checks if the vehicle has crossed the intersection start boundary.
    fn check_intersection_entry(&mut self) {
        let entry_detected = match self.direction {
            Direction::North => self.y <= ROAD_END_Y as f32,
            Direction::South => self.y + self.h as f32 >= ROAD_START_Y as f32,
            Direction::East => self.x + self.w as f32 >= ROAD_START_X as f32,
            Direction::West => self.x <= ROAD_END_X as f32,
        };

        if entry_detected {
            self.in_intersection = true;
        }
    }

    /// Creates an SDL Rect from the vehicle's f32 position for rendering/collision
    pub fn get_rect(&self) -> Rect {
        Rect::new(self.x.round() as i32, self.y.round() as i32, self.w, self.h)
    }

    /// Gets the center point as f32
    pub fn center_f32(&self) -> (f32, f32) {
        (self.x + self.w as f32 / 2.0, self.y + self.h as f32 / 2.0)
    }

    //TODO: May want to check when it's exited the intersection as
    //after that it's safe and no longer need to check for potential collisions
    fn check_intersection_exit(&mut self){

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
        let center = self.get_rect().center();
        if turn_region.contains_point(center) {
            // Snap center to exact lane center
            // OLD: let (w, h) = (self.rect.width(), self.rect.height());
            // OLD: self.rect = Rect::new(turn_x - (w as i32) / 2, turn_y - (h as i32) / 2, w, h);

            // NEW:
            self.x = (turn_x - (self.w as i32) / 2) as f32;
            self.y = (turn_y - (self.h as i32) / 2) as f32;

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
        let (w, h) = (self.w, self.h); // Read from struct fields
        if (w > h && matches!(self.direction, Direction::North | Direction::South))
            || (h > w && matches!(self.direction, Direction::East | Direction::West))
        {
            // OLD: let center = self.rect.center();
            // OLD: self.rect = Rect::new(center.x - (h as i32) / 2, center.y - (w as i32) / 2, h, w);

            // NEW:
            let (center_x, center_y) = self.center_f32();
            self.x = center_x - (h as f32) / 2.0;
            self.y = center_y - (w as f32) / 2.0;

            // Swap w and h in the struct
            std::mem::swap(&mut self.w, &mut self.h);
        }
    }

    /// Calculates the remaining distance and time required to clear the intersection.
    /// Needs to be called by the SIM manager when the vehicle enters the intersection.
    // TODO: not yet used
    #[allow(dead_code)]
    pub fn calculate_exit_metrics(&mut self) {
        // Distance is calculated from the current leading edge to the intersection exit line.
        let distance_to_exit: f32 = match self.direction {
            Direction::North => self.y - ROAD_START_Y as f32, // Distance from front (Y) to Y=310
            Direction::South => {
                ROAD_END_Y as f32 - (self.y + self.h as f32)
            } // Distance from back (Y+H) to Y=490
            Direction::East => {
                ROAD_END_X as f32 - (self.x + self.w as f32)
            } // Distance from back (X+W) to Y=490
            Direction::West => self.x - ROAD_START_X as f32, // Distance from front (X) to X=310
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
    // TODO: not yet used
    #[allow(dead_code)]
    pub fn route(&self) -> Route {
        self.route
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>, texture: &Texture) {
        let sprite_rect = match self.direction {
            Direction::North => Rect::new(0, 0, 64, 64),
            Direction::South => Rect::new(128, 0, 64, 64),
            Direction::East => Rect::new(64, 0, 64, 64),
            Direction::West => Rect::new(192, 0, 64, 64),
        };
        let _ = canvas.copy(texture, sprite_rect, self.get_rect());
    }

    /// method to check if a vehicle is still on screen
    pub fn is_on_screen(&self) -> bool {
        let rect = self.get_rect();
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

    pub fn get_potential_collision_vehicles(&self, all_vehicles: Vec<Vehicle>) -> Vec<Vehicle>{
        // get a vec of all the vehicles it might collide with, those going right are at no rist, straight has some risk, left has most risk
        match self.route(){
            Route::Left => match self.direction(){
                Direction::East=>all_vehicles.into_iter().filter(|vehicle|
                    vehicle.id != self.id &&
                    vehicle.route() != Route::Right &&
                    vehicle.direction() != Direction::East
                ).collect::<Vec<Vehicle>>(),
                Direction::West=>all_vehicles.into_iter().filter(|vehicle|
                    vehicle.id != self.id &&
                    vehicle.route() != Route::Right &&
                    vehicle.direction() != Direction::West
                ).collect::<Vec<Vehicle>>(),
                Direction::North=>all_vehicles.into_iter().filter(|vehicle|
                    vehicle.id != self.id &&
                    vehicle.route() != Route::Right &&
                    vehicle.direction() != Direction::North
                ).collect::<Vec<Vehicle>>(),
                Direction::South=>all_vehicles.into_iter().filter(|vehicle|
                    vehicle.id != self.id &&
                    vehicle.route() != Route::Right &&
                    vehicle.direction() != Direction::South
                ).collect::<Vec<Vehicle>>(),
            },
            Route::Straight => match self.direction(){
                Direction::East=> all_vehicles.into_iter().filter(|vehicle| vehicle.id != self.id && (
                    vehicle.route() == Route::Left &&
                    (vehicle.direction() == Direction::North || vehicle.direction() ==  Direction::West) ||
                    vehicle.route() == Route::Straight &&
                    (vehicle.direction() == Direction::North || vehicle.direction() == Direction::South)
                )).collect::<Vec<Vehicle>>(),
                Direction::West=>all_vehicles.into_iter().filter(|vehicle| vehicle.id != self.id && (
                    vehicle.route() == Route::Left &&
                    (vehicle.direction() == Direction::South || vehicle.direction() ==  Direction::East) ||
                    vehicle.route() == Route::Straight &&
                    (vehicle.direction() == Direction::North || vehicle.direction() == Direction::South)
                )).collect::<Vec<Vehicle>>(),
                Direction::North => all_vehicles.into_iter().filter(|vehicle| vehicle.id != self.id && (
                    vehicle.route() == Route::Left &&
                    (vehicle.direction() == Direction::West || vehicle.direction() ==  Direction::South) ||
                    vehicle.route() == Route::Straight &&
                    (vehicle.direction() == Direction::East || vehicle.direction() == Direction::West)
                )).collect::<Vec<Vehicle>>(),
                Direction::South=>all_vehicles.into_iter().filter(|vehicle| vehicle.id != self.id && (
                    vehicle.route() == Route::Left &&
                    (vehicle.direction() == Direction::East || vehicle.direction() ==  Direction::North) ||
                    vehicle.route() == Route::Straight &&
                    (vehicle.direction() == Direction::East || vehicle.direction() == Direction::West)
                )).collect::<Vec<Vehicle>>(),
            },
            Route::Right => vec![],
        }

    }

    pub fn will_collide(&self, other: &Vehicle, dt: Duration) -> bool {
        // println!("checking {:?} against {:?}, are they the same? {}", self.rect, other.rect, self.rect == other.rect);
        if self.id == other.id{
            return false
        }
        for (x,y,t) in other.get_trajectory(other.current_velocity, dt) {
            for (own_x, own_y, own_t) in self.get_trajectory(self.current_velocity, dt){
                // this won't work as it is, need to have leeway for size of car and safe distance,
                // currently only checks of overlap at exactly same time
                // and only checks for cars going straight (doesn't take into account turning)
                if own_x + self.w as i32 >= x && own_x <= x + other.w as i32 && own_y + self.h as i32 >= y && own_y <= y + other.h as i32  && own_t == t {
                return true
                }
            }
        };
        return false
    }

    // calculate where the car will be in future at a given speed, can decide how many steps to calculate
    // currently returning x and y coords from rect and the time in future that this position will be, last bit may be unnecessary
    pub fn get_trajectory(&self, velocity: i32, dt:Duration) -> Vec<(i32,i32,i32)>{
        //can decide how many steps to calculate, or make it a parameter. possible can get all positions but then would break/ be infinite if car is ever not moving.
        let frames = 3;

        //currently not taking into account turning. Cars should assume everyone is going straight,
        //and those turning should make sure it's safe to do so before turning.
        let distance_per_frame = (velocity as i32 as f32 * 60.0 * dt.as_secs_f32()).round() as i32;
        match self.direction(){
            Direction::East => (1..frames).map(|frame| (self.x.round() as i32 + distance_per_frame*frame, self.y.round() as i32, frame )).collect::<Vec<(i32,i32,i32)>>(),
            Direction::West => (1..frames).map(|frame| (self.x.round() as i32 - distance_per_frame*frames, self.y.round() as i32, frame)).collect::<Vec<(i32,i32,i32)>>(),
            Direction::North => (1..frames).map(|frame| (self.x.round() as i32, self.y.round() as i32 - distance_per_frame*frames, frame)).collect::<Vec<(i32,i32,i32)>>(),
            Direction::South => (1..frames).map(|frame| (self.x.round() as i32, self.y.round() as i32 + distance_per_frame*frames, frame)).collect::<Vec<(i32,i32,i32)>>(),
        }
    }

    pub fn is_safe_to_move(&self, all_vehicles: Vec<Vehicle>, dt: Duration) -> bool {
        !self.get_potential_collision_vehicles(all_vehicles).iter().any(|vehicle| self.will_collide(vehicle, dt))
    }
}
