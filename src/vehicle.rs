use crate::constants::*;
use rand::Rng;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::render::Texture;
use sdl2::video::Window;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
static NEXT_VEHICLE_ID: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    North, // Moving Up (from South)
    South, // Moving Down (from North)
    East,  // Moving Right (from West)
    West,  // Moving Left (from East)
}

impl Direction {
    fn turn(&self, route: Route) -> Direction {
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
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    direction: Direction,
}

impl Position {
    
    pub fn is_overlapping(&self, other: &Position, safety: i32) -> bool {
        // original method wondering if missing some cases?
        // self.x + self.w as i32 > other.x && self.x < other.x + other.w as i32 && self.y + self.h as i32 > other.y && self.y < other.y + other.h as i32
        //new way to check, define definitely clear and then ! in front of it
        //safe if fully to the left, fully to the right, fully below or fully above
        
       // 1. Get the standard bounds of the current car (self)
        let mut self_x1 = self.x;
        let mut self_y1 = self.y;
        let mut self_x2 = self.x + self.w as i32;
        let mut self_y2 = self.y + self.h as i32;

        // 2. Extend the bounds based on the direction and safety distance.
        match self.direction {
            Direction::North => {
                self_y1 -= safety;
            },
            Direction::South => {
                self_y2 += safety;
            },
            Direction::East => {
                self_x2 += safety;
            },
            Direction::West => {
                self_x1 -= safety;
            },
        }

        // 3. Get the standard bounds of the other car (other)
        let other_x1 = other.x;
        let other_y1 = other.y;
        let other_x2 = other.x + other.w as i32;
        let other_y2 = other.y + other.h as i32;
        
        // 4. Use the Separation Axis Theorem (SAT) non-overlapping check.
        // It's much clearer to check when they *don't* overlap, and then negate it.
        // They are NOT overlapping if one is fully left, right, above, or below the other.
        let is_not_overlapping = 
            // Is self (extended) fully to the LEFT of other?
            self_x2 <= other_x1 ||
            // Is self (extended) fully to the RIGHT of other?
            self_x1 >= other_x2 ||
            // Is self (extended) fully ABOVE other? (Y decreases going North)
            self_y2 <= other_y1 ||
            // Is self (extended) fully BELOW other? (Y increases going South)
            self_y1 >= other_y2;

        // If they are NOT overlapping, return false. Otherwise, return true.
        !is_not_overlapping
    }
    
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)] // Store as i32 for easy velocity
//have velocities be in pixels per second instead of per frame
//also makes it easy to do the multiply and divide by 7 stuff chris mentioned
pub enum VelocityTier {
    Slow = 200,
    Medium = 400,
    Fast = 600, // made this lower to make testing easier but ok to leave as 490 so 7 * medium
}

#[derive(Clone, Debug)]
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
    pub fn new(direction: Direction, route: Route, speed: i32) -> Self {
        // Determine starting position and dimensions (AVs are 20/40 wide/heigh)

        let (turn_x, turn_y) = Vehicle::calculate_turn_point(direction, route);
        let (x, y, w, h) = Vehicle::calculate_start_position(direction, route);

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

    pub fn get_position(&self) -> Position {
        Position {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
            direction: self.direction,
        }
    }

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
    pub fn update(&mut self, all_vehicles: Vec<Vehicle>, dt: Duration,close_call_counter: &mut u32) ->(Option<(u32,u32)>,Option<(u32,u32)>){
        // 1. Update time in system
        self.time_in_system += dt;
        let secs_to_pass_intersection =
            (INTERSECTION_END - INTERSECTION_START) as f32 / self.current_velocity as f32;
        let frames_to_pass_intersection =
            (secs_to_pass_intersection / dt.as_secs_f32()).ceil() as u32;
        let mut close_pair: Option<(u32, u32)> = None;

        // 3. Detect intersection entry (must run BEFORE movement and turning)
        // if !self.in_intersection && !self.past_intersection{
        if !self.in_intersection {
            // 1. Call is_safe_to_move and capture the results, passing the counter
            let (is_safe, crash_pair,close_pair_data) = 
                self.is_safe_to_move(all_vehicles.clone(), dt, frames_to_pass_intersection, close_call_counter); // <-- Pass the counter

            if close_pair_data.is_some() {
                close_pair = close_pair_data;
            };
        
            // 2. Check for unique CRASH (t=0) first
            if crash_pair.is_some(){
                // A CRASH (t=0) occurred, return the unique IDs to the main loop for logging
                self.waiting = true;
                return (crash_pair,close_pair);
            }

            // 3. Check for general safety issue (which includes close calls handled by the counter)
            if !is_safe {
                self.waiting = true;
                return (None,close_pair); // No unique crash, just a safety block
            }
            
            // If safe
            self.waiting = false;
            self.check_intersection_entry();
        }

        // should only enter intersection if it's safe, if this hits then something went wrong and can call it a close call/ crash.
       /* if self.in_intersection && !self.is_safe_to_move(all_vehicles.clone(), dt, 2, close_call_counter).0 { // <-- Pass the counter
        return (None,close_pair);
       } */
        if self.in_intersection {
            let (is_safe_to_proceed, _, close_pair_data) = 
                self.is_safe_to_move(all_vehicles.clone(), dt, 2, close_call_counter);
            
            // If crash/danger is detected, prioritize returning the data.
            if close_pair_data.is_some() {
               close_pair= close_pair_data;
            }
            if !is_safe_to_proceed {
                return (None,close_pair);
            }
        }
        
        self.update_position(self.calculate_new_position(self.current_velocity as f32, dt));

        if self.in_intersection && !self.past_intersection {
            self.check_intersection_exit()
        }
        
        // Default return: no crash detected this frame
       (None,close_pair)
    }
    
    /// Checks if the vehicle has crossed the intersection start boundary.
    fn check_intersection_entry(&mut self) {
        // let safety = self.h as i32;
        let safety = 0;
        let entry_detected = match self.direction {
            // bit of extra safety, consider in intersection if within one carlength from intersection
            Direction::North => self.y <= ROAD_END_Y + safety,
            Direction::South => self.y + self.h as i32 >= ROAD_START_Y - safety,
            Direction::East => self.x + self.w as i32 >= ROAD_START_X - safety,
            Direction::West => self.x <= ROAD_END_X + safety,
        };

        if entry_detected {
            // println!("entered intersection at: {:?}", self.get_position());
            self.waiting_at_intersection = false;
            self.in_intersection = true;
            // self.current_velocity = 500;
        }
    }

    // for some reason this causes crashes if i make this edit the waiting at intersection field instead of just return a bool
    fn check_at_intersection(&self) -> bool {
        let safety = (1.2 * self.h as f32) as i32;
        let at_intersection = match self.direction {
            Direction::North => self.y <= ROAD_END_Y + safety,
            Direction::South => self.y + self.h as i32 >= ROAD_START_Y - safety,
            Direction::East => self.x + self.w as i32 >= ROAD_START_X - safety,
            Direction::West => self.x <= ROAD_END_X + safety,
        };

        // if at_intersection{
        //     self.waiting_at_intersection = true;
        // }
        at_intersection
    }

    fn check_intersection_exit(&mut self) {
        let safety = (1.2 * self.h as f32) as i32;

        let past_intersection = match self.direction {
            Direction::North => self.y + self.h as i32 <= ROAD_START_Y - safety,
            Direction::South => self.y >= ROAD_END_Y + safety,
            Direction::East => self.x >= ROAD_END_X + safety,
            Direction::West => self.x + self.w as i32 <= ROAD_START_X - safety,
        };

        if past_intersection {
            self.current_velocity = VelocityTier::Fast as i32;
            self.in_intersection = false;
            self.past_intersection = true;
        }
    }

    /// Creates an SDL Rect from the vehicle's f32 position for rendering/collision
    pub fn get_rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }

    // return is bool for if it's an emergency (crash or close call) if both move and bool for if self can move if other stays still
    pub fn emergency_check(&self, other: &Vehicle, dt: Duration,close_call_counter: &mut u32,should_log: bool,suppress_logs:bool) -> (bool, bool,Option<(u32,u32)>,Option<(u32,u32)>) {
        // at least 1 to find current and next frame
        let emergency_frames = 1;
        let own_trajectory = self.get_trajectory(self.current_velocity, dt, emergency_frames);
        let other_trajectory = other.get_trajectory(other.current_velocity, dt, emergency_frames);
        let can_move = !own_trajectory[1]
            .0
            .is_overlapping(&other_trajectory[0].0, SAFE_DISTANCE);
        
        let mut crash_pair : Option<(u32, u32)> = None; 
        let mut close_pair : Option<(u32, u32)> = None; 

        for t in 0..=emergency_frames as usize {
            if self.id != other.id
                && own_trajectory[t]
                    .0
                    .is_overlapping(&other_trajectory[t].0, SAFE_DISTANCE)
            {
                // --- Log Close Call/Violation ---
                // becase we call the will_collide twice, so we only count in Loop 1 
               if !suppress_logs {
                    *close_call_counter += 1;
                    close_pair = Some((self.id, other.id));
                }
                
                if t == 0 {
                    crash_pair = Some((self.id, other.id));
                } 
                
                if should_log && !suppress_logs { 
                    if t == 0 {
                        println!(
                            "💥 crash! between \n{:?} and \n {:?} at \n {:?} and \n {:?}",
                            (
                                self.id,
                                self.route,
                                self.start_direction,
                                self.current_velocity
                            ),
                            (
                                other.id,
                                other.route,
                                other.start_direction,
                                other.current_velocity
                            ),
                            self.get_position(),
                            other.get_position()
                        );
                    } else {
                        println!(
                            "🛑 close call! between \n {:?} and \n {:?} at \n {:?} and \n {:?}",
                            (self.id, self.route, self.start_direction),
                            (other.id, other.route, other.start_direction),
                            self.get_position(),
                            other.get_position()
                        );
                    }
                }
                
                return (true, can_move, crash_pair,close_pair);
            }
        }
        (false, true, None,close_pair)
    }

    fn calculate_turn_point(direction: Direction, route: Route) -> (i32, i32) {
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

    fn calculate_start_position(direction: Direction, route: Route) -> (i32, i32, u32, u32) {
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

    /// Calculates the remaining distance and time required to clear the intersection.
    /// Needs to be called by the SIM manager when the vehicle enters the intersection.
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
        match self.direction {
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

    #[allow(dead_code)]
    pub fn gen_random_velocity(rng: &mut impl Rng) -> VelocityTier {
        match rng.random_range(0..=2) {
            0 => VelocityTier::Slow,
            1 => VelocityTier::Medium,
            2 => VelocityTier::Fast,
            _ => unreachable!(),
        }
    }

    pub fn get_potential_collision_vehicles(&self, all_vehicles: Vec<Vehicle>) -> Vec<Vehicle> {
        // get a vec of all the vehicles it might collide with based on direction and route
        match self.route {
            Route::Right => vec![],
            Route::Left => all_vehicles
                .into_iter()
                .filter(
                    |vehicle| vehicle.id != self.id, // vehicle.start_direction != self.start_direction &&
                                                     // vehicle.route != Route::Right
                )
                .collect::<Vec<Vehicle>>(),
            Route::Straight => all_vehicles
                .into_iter()
                .filter(|vehicle|
                // !(vehicle.start_direction == self.start_direction ||
                // !(vehicle.end_direction == self.start_direction ||
                // vehicle.route == Route::Straight &&
                // vehicle.start_direction == self.start_direction.opposite())
                vehicle.id != self.id)
                .collect::<Vec<Vehicle>>(),
        }
    }

    // considered using this to get cars to not stop until they're at the intersection but as is brings back collisions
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

    pub fn same_lane(&self, other: &Vehicle) -> bool {
        self.id != other.id
            && self.start_direction == other.start_direction
            && self.route == other.route
    }

    pub fn has_priority(&self, other: &Vehicle) -> bool {
        // thought i might need something more complicated but this seems to work
        self.time_in_system > other.time_in_system
    }

    pub fn will_collide(&self, other: &Vehicle, time_per_frame: Duration, frames: u32,close_call_counter: &mut u32,suppress_logs: bool) -> (bool,Option<(u32,u32)>,Option<(u32,u32)>) {
        let own_trajectory = self.get_trajectory(self.current_velocity, time_per_frame, frames);
        let other_trajectory = other.get_trajectory(other.current_velocity, time_per_frame, frames);
         let mut close_pair = None;
        
        // DETERMINE WHO IS RESPONSIBLE FOR LOGGING
        // TODO: the issue got print twice is the should log got set up true twice
        let should_log = self.id < other.id;
        let (is_emergency, can_move,crash_pair ,close_pair_data) = self.emergency_check(other, time_per_frame,close_call_counter,should_log,suppress_logs);
        
        if close_pair_data.is_some() {
           close_pair= close_pair_data;
        };
        
        if is_emergency {
            if should_log && !suppress_logs{
                println!("⚠️ emergency! should I move? {}", can_move);
            }
            return (!can_move,crash_pair,close_pair);
        }

        // don't check against self, and give priority to cars that spawned first to avoid gridlock
        if self.id == other.id || (self.has_priority(other)) {
            return (false,None,close_pair);
        }
        for t in 1..own_trajectory.len() {
            let own_position = own_trajectory[t].0;
            let other_position = other_trajectory[t].0;
            let other_position_prev = other_trajectory[t - 1].0;
            if own_position.is_overlapping(&other_position, SAFE_DISTANCE)
                || own_position.is_overlapping(&other_position_prev, SAFE_DISTANCE)
            {
                // if t < 3 && self.start_direction != other.start_direction{
                //     println!("got close! {} and {} in {} frames", self.id, other.id, t);
                //     println!("positions: {:#?} and {:#?}", own_position, other_position);
                // }
                return (true,None,close_pair); // Returns danger (true) but no crash ID (None)
            }
        }
        return (false,None,None);
    }

    // calculate where the car will be in future at a given speed, can decide how many steps to calculate
    // currently returning x and y coords from rect and the time in future that this position will be, last bit may be unnecessary
    pub fn get_trajectory(
        &self,
        velocity: i32,
        time_per_frame: Duration,
        frames: u32,
    ) -> Vec<(Position, i32)> {
        //can decide how many steps to calculate, or make it a parameter. possible can get all positions but then would break/ be infinite if car is ever not moving.
        (0..=frames)
            .map(|frame| {
                let new_position =
                    self.calculate_new_position(velocity as f32, frame * time_per_frame);
                (new_position, frame as i32)
            })
            .collect::<Vec<(Position, i32)>>()
    }

    // returns (new_x position, new_y position, new width, new height ). if turning width and height get swapped, if not turning they stay the same.
    fn calculate_new_position(&self, velocity: f32, time: Duration) -> Position {
        //not sure if i want this as a method on a vehicle that uses it's current position or to takes arbitrary start positions/ values.
        // initially made to be arbitrary with below variables but for now using self
        // still inputting velocity manually as point is to calculate potential positions for velocities before changing it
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

    pub fn is_safe_to_move(
    &self,
    all_vehicles: Vec<Vehicle>,
    time_per_frame: Duration,
    frames: u32,
    close_call_counter: &mut u32
    ) -> (bool, Option<(u32, u32)>,Option<(u32, u32)>) {
    
        // Safety check 1: Space before intersection (No crash/close call check needed)
        if self.space_before_intersection(all_vehicles.clone()){
            return (true, None,None);
        }
        
        // Flag to track if ANY collision was detected in the ID-filtered loop (Loop 1)
        let mut  is_unsafe  = false;
        let mut close_pair = None;
        
        let potential_collisions = self.get_potential_collision_vehicles(all_vehicles);
        // --- Loop 1: Counting and Unique Crash Check (Filtered by ID) ---
        // This loop ensures close_call_counter is incremented only once per pair, per frame.
        for vehicle in potential_collisions.iter() {
            
            // Only check and count if 'self' has the smaller ID.
            if self.id < vehicle.id { 
                
                // will_collide call: This is where the close_call_counter is incremented.
                let (is_collision, crash_pair,close_pair_data) = 
                    self.will_collide(vehicle, time_per_frame, frames, close_call_counter,false); 
                    
                if close_pair_data.is_some() {
                    close_pair = close_pair_data;
                };
                
                // Check for Unique CRASH (t=0) and return immediately
                if crash_pair.is_some() {
                    return (false, crash_pair,close_pair); // Found CRASH, exit!
                }
                
                // Record if ANY collision danger was found in this check (t >= 1 close calls)
                if is_collision {
                    is_unsafe = true; 
                }
            }
        } 

        // --- Loop 2: Final Safety Check (Unfiltered) ---
       // This check determines the vehicle's actual safety status against ALL threats.
        
        let is_unsafe_to_proceed = potential_collisions
        .iter()
        // We check safety against ALL vehicles, but use a dummy counter (&mut 0) 
        // to prevent double-counting the close_call_counter.
        .any(|vehicle| {
            // .0 returns the boolean safety status (true if there is a collision risk)
            // we parse suppress_logs to true, becase we dont want to print the close call report again in second loop
            self.will_collide(vehicle, time_per_frame, frames, &mut 0,true).0 
        });
        
        // --- Final Decision ---
        if is_unsafe || is_unsafe_to_proceed{
            return (false, None,close_pair); // Not safe, but no unique crash ID to return
        } else {
            return (true, None,close_pair); // Safe
        }
    }
}