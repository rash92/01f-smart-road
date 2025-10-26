use crate::constants::*;
use crate::vehicle;
use rand::Rng;
use sdl2::rect::Point;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::render::Texture;
use sdl2::video::Window;
use std::rc::Weak;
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

impl Direction {
    fn opposite(&self) -> Direction{
        match self{
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }

    fn turn(&self, route: Route) -> Direction{
        match (self, route){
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
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub id: u32, // a unique ID for tracking

    pub start_direction: Direction,
    pub direction: Direction,
    pub end_direction: Direction,
    // pub current_velocity: VelocityTier,
    pub current_velocity: i32, // Use i32 for 1/7th logic
    pub cruising_speed: i32, // This is the speed set at spawn
    pub route: Route,
    pub has_turned: bool,
    pub in_intersection: bool,
    pub turn_x: i32,
    pub turn_y: i32,
    pub time_in_system: Duration,
    pub time_to_clear: Duration, // Time needed to clear the intersection at current speed
    pub distance_to_clear: i32,  // Distance remaining to clear the intersection
}

impl Vehicle {
    pub fn new(direction: Direction, route: Route, speed: i32) -> Self {
        // Determine starting position and dimensions (AVs are 20/40 wide/heigh)
        let off_screen: i32 = -(VEHICLE_MAX as i32);
        let lane = LANE_WIDTH as i32;
        let gap = ((LANE_WIDTH - VEHICLE_MIN) / 2) as i32; // space between lane and vehicle
        let (turn_x, turn_y) = Vehicle::calculate_turn_point(direction, route);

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
            x: x,
            y: y,
            w,
            h,
            id: NEXT_VEHICLE_ID.fetch_add(1, Ordering::SeqCst),
            start_direction: direction,
            direction,
            end_direction: direction.turn(route),
            current_velocity: speed,
            cruising_speed: speed,
            route,
            has_turned: false,
            in_intersection: false,
            turn_x,
            turn_y,
            time_in_system: Duration::ZERO,
            time_to_clear: Duration::ZERO,
            distance_to_clear: 0,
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
                Direction::North => SCREEN_BOTTOM_Y - v.y,
                Direction::South => v.y + (VEHICLE_MAX as i32),
                Direction::East => v.x + (VEHICLE_MAX as i32),
                Direction::West => SCREEN_RIGHT_X - v.x,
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
        let distance_moved = (speed_px_per_sec * dt.as_secs_f32()).round() as i32;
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
            Direction::North => self.y <= ROAD_END_Y,
            Direction::South => self.y + self.h as i32 >= ROAD_START_Y,
            Direction::East => self.x + self.w as i32 >= ROAD_START_X,
            Direction::West => self.x <= ROAD_END_X,
        };

        if entry_detected {
            self.in_intersection = true;
        }
    }

    /// Creates an SDL Rect from the vehicle's f32 position for rendering/collision
    pub fn get_rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }

    /// Gets the center point as f32
    pub fn center_f32(&self) -> (f32, f32) {
        (self.x as f32 + self.w as f32 / 2.0, self.y as f32 + self.h as f32 / 2.0)
    }

    // Gets the center point as i32, not sure why we want f32 when pixels have to be ints anyway?
    pub fn center_i32(&self) -> (i32,i32) {
        (self.x + self.w as i32/2, self.y + self.h as i32/2)
    }

    //TODO: May want to check when it's exited the intersection as
    //after that it's safe and no longer need to check for potential collisions
    fn check_intersection_exit(&mut self){

    }

    /// Checks if the vehicle has reached its pre-calculated turning coordinate
    /// and applies the turn when its center passes the turn point.
    fn check_and_apply_turn(&mut self) {
        if self.check_turn() {
            // Snap center to exact lane center

            self.x = self.turn_x - (self.w as i32)/2;
            self.y = self.turn_y - (self.h as i32)/2;
            // Apply the turn (updates direction and swaps width/height if needed)
            self.apply_turn();
        }
    }

    fn check_turn(&self) -> bool{

        // Define small rectangle around turn point (10x10 region)
        let turn_region = Rect::new(self.turn_x - 5, self.turn_y - 5, 10, 10);

        // Check if car's center is in turn region
        let center = self.get_rect().center();

        turn_region.contains_point(center)
    }

    fn calculate_turn_point(direction: Direction, route: Route) -> (i32, i32){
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
        }
    }

    // TODO:Optional change to Use a Rotation Queue, dont swapping the dimentions, simply update the movement direction.
    /// Performs the rotation and updates the direction and dimensions.
    fn apply_turn(&mut self) {
        self.direction = self.end_direction;

        // Swap width/height if we flipped between vertical <-> horizontal
        let (w, h) = (self.w, self.h); // Read from struct fields
        if (w > h && matches!(self.direction, Direction::North | Direction::South))
            || (h > w && matches!(self.direction, Direction::East | Direction::West))
        {

            let (center_x, center_y) = self.center_i32();
            self.x = center_x - (h as i32) / 2;
            self.y = center_y - (w as i32) / 2;

            // Swap w and h in the struct
            std::mem::swap(&mut self.w, &mut self.h);
        }
        self.has_turned = true;
    }

    /// Calculates the remaining distance and time required to clear the intersection.
    /// Needs to be called by the SIM manager when the vehicle enters the intersection.
    // TODO: not yet used
    #[allow(dead_code)]
    pub fn calculate_exit_metrics(&mut self, fps: f32) {
        // Distance is calculated from the current leading edge to the intersection exit line.
        let distance_to_exit: i32 = match self.direction {
            Direction::North => self.y - ROAD_START_Y, // Distance from front (Y) to Y=310
            Direction::South => {
                ROAD_END_Y - (self.y + self.h as i32)
            } // Distance from back (Y+H) to Y=490
            Direction::East => {
                ROAD_END_X - (self.x + self.w as i32)
            } // Distance from back (X+W) to Y=490
            Direction::West => self.x - ROAD_START_X as i32, // Distance from front (X) to X=310
        }
        .abs(); // Always a positive distance remaining

        self.distance_to_clear = distance_to_exit;

        // Time = Distance / Velocity
        let velocity_fps = self.current_velocity as f32; // Velocity in pixels per frame
        if velocity_fps > 0.0 {
            let frames_needed = distance_to_exit as f32 / velocity_fps;
            // Assuming 60 FPS update rate for conversion
            self.time_to_clear = Duration::from_secs_f32(frames_needed / fps);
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
        // get a vec of all the vehicles it might collide with based on direction and route
        match self.route(){
            Route::Right => vec![],
            Route::Left => all_vehicles.into_iter().filter(|vehicle|
                vehicle.id != self.id &&
                vehicle.start_direction != self.start_direction &&
                vehicle.route != Route::Right
            ).collect::<Vec<Vehicle>>(),
            Route::Straight => all_vehicles.into_iter().filter(|vehicle|
                vehicle.start_direction != self.start_direction ||
                vehicle.end_direction != self.start_direction ||
                vehicle.route == Route::Straight &&
                vehicle.start_direction == self.start_direction.opposite()
            ).collect::<Vec<Vehicle>>(),
        }

    }

    pub fn will_collide(&self, other: &Vehicle, dt: Duration) -> bool {
        // println!("checking {:?} against {:?}, are they the same? {}", self.rect, other.rect, self.rect == other.rect);
        if self.id == other.id{
            return false
        }
        println!("checking collision potential for {} going {:?} and {} going {:?}", self.id, self.direction, other.id, other.direction);
        for (x,y,t) in other.get_trajectory(other.current_velocity, dt) {
            for (own_x, own_y, own_t) in self.get_trajectory(self.current_velocity, dt){
                // this won't work as it is, need to have leeway for size of car and safe distance,
                // currently only checks of overlap at exactly same time
                // and only checks for cars going straight (doesn't take into account turning)
                if own_x + self.w as i32 >= x && own_x <= x + other.w as i32 && own_y + self.h as i32 >= y && own_y <= y + other.h as i32  && own_t == t {
                    // println!("detected potential collision, in {} timesteps for vehicles {} (me) going {:?} and {}(other) going {:?} at position {},{}.", t, self.id, self.direction, other.id, other.direction, x,y);
                    // println!("Trajectories are: {:?} and {:?}", self.get_trajectory(self.current_velocity, dt), other.get_trajectory(self.current_velocity, dt));
                    // println!("i will be at {}-{} in x, {}-{} in y", own_x, own_x + self.w as i32, own_y, own_y+self.h as i32);
                    // println!("other will be at {}-{} in x, {}-{} in y", x, x + other.w as i32, y, y+other.h as i32);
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
        let frames = 4;

        //currently not taking into account turning. Cars should assume everyone is going straight,
        //and those turning should make sure it's safe to do so before turning.
        let distance_per_frame = (velocity as i32 as f32 * 60.0 * dt.as_secs_f32()).round() as i32;
        fn straight_trajectory(start_x: f32, start_y: f32, dt: Duration, frames: i32) -> Vec<(i32,i32,i32)>{
            vec![]
        }
        match self.direction(){
            Direction::East => (1..frames).map(|frame| (self.x + distance_per_frame*frame, self.y, frame )).collect::<Vec<(i32,i32,i32)>>(),
            Direction::West => (1..frames).map(|frame| (self.x - distance_per_frame*frame, self.y, frame)).collect::<Vec<(i32,i32,i32)>>(),
            Direction::North => (1..frames).map(|frame| (self.x, self.y - distance_per_frame*frame, frame)).collect::<Vec<(i32,i32,i32)>>(),
            Direction::South => (1..frames).map(|frame| (self.x, self.y + distance_per_frame*frame, frame)).collect::<Vec<(i32,i32,i32)>>(),
        }
    }

    pub fn is_safe_to_move(&self, all_vehicles: Vec<Vehicle>, dt: Duration) -> bool {
        !self.get_potential_collision_vehicles(all_vehicles).iter().any(|vehicle| self.will_collide(vehicle, dt))
    }
}
