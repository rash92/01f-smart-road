use crate::constants::*;
use rand::Rng;
use rand::rand_core::le;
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
    fn opposite(&self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }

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

// TODO: not yet used
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)] // Store as i32 for easy velocity
//have velocities be in pixels per second instead of per frame
//also makes it easy to do the multiply and divide by 7 stuff chris mentioned
pub enum VelocityTier {
    Slow = 100,   // ~6px/frame at 60 FPS
    Medium = 400, // ~12px/frame
    Fast = 600,   // ~18px/frame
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
    pub route: Route,
    pub has_turned: bool,
    pub last_turn: Option<Instant>,
    pub in_intersection: bool,
    pub turn_x: i32,
    pub turn_y: i32,
    pub time_in_system: Duration,
    pub time_to_clear: Duration, // Time needed to clear the intersection at current speed, use both exit and to center of intersection
    pub distance_to_clear: i32,  // Distance remaining to clear the intersection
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
            last_turn: None,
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
        const MIN_SPAWN_INTERVAL: Duration = Duration::from_millis(500);

        // Time check
        if let Some(last) = last_spawn {
            if current_instant.duration_since(last) < MIN_SPAWN_INTERVAL {
                return false;
            }
        }

        // **Left turn specific check** Only one left turn per direction at a time
        if route == Route::Left {
            // Check if there's already a left-turning vehicle from same direction that hasn't turned yet
            for v in vehicles.iter() {
                if v.start_direction == direction
                    && v.route == Route::Left
                    && !v.in_intersection
                    && !v.has_turned
                {
                    return false;
                }
            }
        }

        // **Straight route specific check**  Prevent spawning too close to intersection
        if route == Route::Straight {
            // Check if there's already a straight vehicle from same direction that hasn't entered intersection yet
            for v in vehicles.iter() {
                if v.start_direction == direction && v.route == Route::Straight {
                    // Block spawning if vehicle is approaching intersection OR still in intersection
                    let is_before_enter_intersection =
                        v.in_intersection || v.distance_to_intersection() <= 300;
                    if is_before_enter_intersection {
                        return false;
                    }
                }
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

    fn move_the_car(&mut self, dt: Duration, can_move: bool) {
        let initial_x = self.x;
        let initial_y = self.y;

        // 1. Update time in system
        self.time_in_system += dt;

        // 2. Calculate movement distance (pixels = speed * time)
        // Cast VelocityTier (i32) to f32 for multiplication
        let speed_px_per_sec = self.current_velocity as f32;
        let distance_moved_f32 = speed_px_per_sec * dt.as_secs_f32();
        let distance_moved = distance_moved_f32.round() as i32;

        // TODO: maybe can remove soon
        /* println!("🔍 Vehicle {} movement calculation:", self.id);
        println!("   velocity: {}, dt: {:?}", self.current_velocity, dt);
        println!(
            "   speed_px_per_sec: {}, distance_moved_f32: {}, distance_moved: {}",
            speed_px_per_sec, distance_moved_f32, distance_moved
        );

        println!(
            "\n✅ Vehicle {} moving {} pixels in direction {:?}",
            self.id, distance_moved, self.direction
        ); */

        match self.direction {
            Direction::North => self.y -= distance_moved,
            Direction::South => self.y += distance_moved,
            Direction::East => self.x += distance_moved,
            Direction::West => self.x -= distance_moved,
        }

        // 7. Final check
        let actually_moved = self.x != initial_x || self.y != initial_y;
        /*  if !actually_moved && self.current_velocity > 0 && can_move && distance_moved > 0 {
            println!(
                "🚨 CRITICAL BUG: Vehicle {} should have moved but didn't!",
                self.id
            );
        } */
    }

    /// Primary movement and logic update per frame.
    // we return the command, and modify the speed in our manage_intersection
    pub fn update(&mut self, all_vehicles: &[Vehicle], dt: Duration)-> Option<(u32, i32)> {
        // --- 1. DETERMINE VELOCITY FOR THIS FRAME ---
        // TODO: still not fixed, need to improve should_wait function
        if self.has_turned {
            // if just turned, have some small pause
            if self.last_turn.unwrap().elapsed() < Duration::from_millis(300) {
                return None;
            }
        }
        //TODO: FIX: left/left can both stop becase collision brake, need to improve should_wait function
        //TODO: FIX: If the car got assign to the new Speed and allow to go, 
        // TODO: then should ignore the msut_brake cehck and just go, maybe need to add a toggle to check 
        // --- B-1. Collision Check ---
        let should_stop = self.must_brake(all_vehicles, dt);
        // --- B-2. Priority Check ---
        let priority_yield_required = self.should_wait(all_vehicles);
        
        let mut new_velocity = 0;
        let mut conflict_command: Option<(u32, i32)> = None; 
        
        if should_stop {
            // BRAKE/STOP
            new_velocity = MIN_VELOCITY;// Set speed to 0
          /*   println!(
                "🚥 Vehicle {} at ({}, {}): 🛑 BRAKE COMMAND ISSUED",
                self.id, self.x, self.y
            ); */
        } else if priority_yield_required {
            // Conditional Stop/Go 
            println!(
                "🚥 Vehicle {} at ({}, {}): ⚠️ Priority Yield",
                self.id, self.x, self.y
            );
           // This calculates the command, but we only apply MY speed for now.
           let (command, my_new_velocity) = self.resolve_priority_conflict(all_vehicles);

           new_velocity = my_new_velocity;
           conflict_command = command;
           
        } else{
            // B-3 DECISION: GO (Assign appropriate speed based on traffic density and route)
            let active_vehicle_count = all_vehicles.len();

            // 2. Density Check for (L/S only))
            if self.route != Route::Right {
                if active_vehicle_count > TRAFFIC_DENSITY_THRESHOLD {
                    new_velocity = VelocityTier::Medium as i32;
                } else {
                   new_velocity = VelocityTier::Fast as i32;
                }
            }
        }
        // B-4 APPLY FINAL SPEED
        self.current_velocity = new_velocity;

        // --- 2. EXECUTE MOVEMENT AND STATE CHANGES  ---
        // 2-A. entry/exit( must run before movement if not turned)
        if !self.has_turned && !self.in_intersection {
            self.check_intersection_entry();
        } else {
            self.check_intersection_exit(); // reset flag
        }
        // check intersection for straight again, need to check becase straight will never turn,
        // and once in intersection will never be set back to false
        if self.route == Route::Straight && self.in_intersection {
            self.check_intersection_exit(); // reset flag
        }

        // 2-B. Turn Check: Must run BEFORE movement. Updates self.direction if needed.
        if !self.has_turned {
            self.check_and_apply_turn();
        }

        // 2-c. Movement: Apply movement based on the velocity (0, 200, or 300) set above.
        // only move the car if no conflict 
        if conflict_command.is_none() || self.current_velocity > MIN_VELOCITY {
          self.move_the_car(dt, true);
        }
        
        // Return the command so the manager can execute it globally,
        conflict_command // <-- Returns None or Some((ID, Speed))

        // 5. Safety check
        //let can_move = self.is_safe_to_move(all_vehicles, dt, 20);
        //println!("   can_move: {}", can_move);

        // TODO: debug only, maybe delete later: print potential collisions for ALL vehicles **
        /*   let potential_collisions = self.get_potential_collision_vehicles(all_vehicles);
               println!(
                   "\n🔴 🔴 🔴 🔴 🚗 Potential collision vehicles for car Id: {}",
                   self.id
               );
               println!(
                   "   Position: ({}, {}), Route: {:?}, Direction: {:?} -> {:?}",
                   self.x, self.y, self.route, self.start_direction, self.direction
               );
               println!(
                   "   Total potential collision vehicles: {}",
                   potential_collisions.len()
               );

               if potential_collisions.is_empty() {
                   println!("   ✅ No potential collision vehicles");
               } else {
                   for (i, other) in potential_collisions.iter().enumerate() {
                       let distance = {
                           let dx = (self.x - other.x) as f32;
                           let dy = (self.y - other.y) as f32;
                           (dx * dx + dy * dy).sqrt()
                       };

                       println!(
                           "   {}. Vehicle {} at ({}, {}) - Route: {:?}, Dir: {:?} -> {:?}, In Int: {}, Distance: {:.1}px",
                           i + 1,
                           other.id,
                           other.x,
                           other.y,
                           other.route,
                           other.start_direction,
                           other.direction,
                           other.in_intersection,
                           distance
                       );
                   }
               }
        */
        /* if !can_move {
            println!("🔴 Vehicle {} BLOCKED by safety check:", self.id);
            let potential_collisions = self.get_potential_collision_vehicles(all_vehicles);
            println!(
                "   Potential collision vehicles: {}",
                potential_collisions.len()
            );

            // **Print details of all potential collision vehicles**
            println!("   📋 All potential collision vehicles:");
            for other in &potential_collisions {
                println!(
                    "     -> Vehicle {} at ({}, {}) - Route: {:?}, Direction: {:?} -> {:?}, In Intersection: {}",
                    other.id,
                    other.x,
                    other.y,
                    other.route,
                    other.start_direction,
                    other.direction,
                    other.in_intersection
                );
            }

            for other in &potential_collisions {
                if other.id != self.id && self.will_collide(other, dt, 20) {
                    println!(
                        "   -> Collision with vehicle {} at ({}, {})",
                        other.id, other.x, other.y
                    );
                }
            }
        } */
        // 6. Apply movement
        /*  self.move_the_car(dt, can_move); */
    }

    /// Checks if the vehicle has crossed the intersection start boundary.
    fn check_intersection_entry(&mut self) {
        /*  println!("\n=== Vehicle ID: {} Approaching Intersection ===", self.id);
        println!(
            "Route: {:?}, Start Dir: {:?}, Current Dir: {:?}, Pos: ({}, {}), Vel: {}, In Intersection : {}, Distance to Int: {}, , Has Turned : {}",
            self.route,
            self.start_direction,
            self.direction,
            self.x,
            self.y,
            self.current_velocity,
            self.in_intersection,
            self.distance_to_intersection(),
            self.has_turned
        );
        println!("==========================================\n"); */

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

    fn check_intersection_exit(&mut self) {
        if !self.in_intersection {
            return;
        }

        /*  println!("\n=== Vehicle ID: {} Checking Exit ===", self.id);
        println!(
            "Route: {:?}, Start Dir: {:?}, Current Dir: {:?}, Pos: ({}, {}), Vel: {}, In Intersection: {}, Has Turned : {}",
            self.route,
            self.start_direction,
            self.direction,
            self.x,
            self.y,
            self.current_velocity,
            self.in_intersection,
            self.has_turned
        ); */

        let exit_detected = match self.direction {
            Direction::North => self.y + self.h as i32 <= ROAD_START_Y, // Back edge clears
            Direction::South => self.y >= ROAD_END_Y,                   // Front edge clears
            Direction::East => self.x >= ROAD_END_X,                    // Front edge clears
            Direction::West => self.x + self.w as i32 <= ROAD_START_X,  // Back edge clears
        };

        if exit_detected {
            self.in_intersection = false;
        }
    }

    /// Creates an SDL Rect from the vehicle's f32 position for rendering/collision
    pub fn get_rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }

    // Gets the center point as i32, not sure why we want f32 when pixels have to be ints anyway?
    pub fn center_i32(&self) -> (i32, i32) {
        (self.x + self.w as i32 / 2, self.y + self.h as i32 / 2)
    }

    /// Checks if the vehicle has reached its pre-calculated turning coordinate
    /// and applies the turn when its center passes the turn point.
    fn check_and_apply_turn(&mut self) {
        // dont check again if already turned, straight no need to check
        if self.has_turned || self.route == Route::Straight {
            return; // Already turned, don't check again
        }

        if self.check_turn() {
            // Snap center to exact lane center

            self.x = self.turn_x - (self.w as i32) / 2;
            self.y = self.turn_y - (self.h as i32) / 2;
            // Apply the turn (updates direction and swaps width/height if needed)
            self.apply_turn();
        }
    }

    // Calculate distance from vehicle's front edge to intersection entry point
    fn distance_to_intersection(&self) -> i32 {
        // If already in intersection, return 0
        if self.in_intersection {
            return 0;
        }

        // **FIXED: Check exit using route + start_direction for correct boundary**
        let has_exited = match (self.start_direction, self.route) {
            // **STRAIGHT ROUTES: Exit same direction as entry**
            (Direction::North, Route::Straight) => self.y + self.h as i32 <= ROAD_START_Y,
            (Direction::South, Route::Straight) => self.y >= ROAD_END_Y,
            (Direction::East, Route::Straight) => self.x >= ROAD_END_X,
            (Direction::West, Route::Straight) => self.x + self.w as i32 <= ROAD_START_X,

            // **RIGHT TURNS: Exit 90° clockwise from entry**
            (Direction::North, Route::Right) => self.x >= ROAD_END_X, // North right → exit East
            (Direction::East, Route::Right) => self.y >= ROAD_END_Y,  // East right → exit South
            (Direction::South, Route::Right) => self.x + self.w as i32 <= ROAD_START_X, // South right → exit West
            (Direction::West, Route::Right) => self.y + self.h as i32 <= ROAD_START_Y, // West right → exit North

            // **LEFT TURNS: Exit 90° counter-clockwise from entry**
            (Direction::North, Route::Left) => self.x + self.w as i32 <= ROAD_START_X, // North left → exit West
            (Direction::West, Route::Left) => self.y >= ROAD_END_Y, // West left → exit South
            (Direction::South, Route::Left) => self.x >= ROAD_END_X, // South left → exit East
            (Direction::East, Route::Left) => self.y + self.h as i32 <= ROAD_START_Y, // East left → exit North
        };

        if has_exited {
            return -1; // Vehicle has exited intersection
        }

        // **Check if vehicle is currently IN intersection bounds**
        let center = self.center_i32();
        let in_intersection_bounds = center.0 >= ROAD_START_X
            && center.0 <= ROAD_END_X
            && center.1 >= ROAD_START_Y
            && center.1 <= ROAD_END_Y;

        if in_intersection_bounds {
            return 0; // Vehicle is in intersection
        }

        // **Calculate distance to intersection entry point (approaching)**
        // Use start_direction for entry detection
        match self.start_direction {
            Direction::North => {
                if self.y > ROAD_END_Y {
                    self.y - ROAD_END_Y
                } else {
                    0
                }
            }
            Direction::South => {
                let front_edge = self.y + self.h as i32;
                if front_edge < ROAD_START_Y {
                    ROAD_START_Y - front_edge
                } else {
                    0
                }
            }
            Direction::East => {
                let front_edge = self.x + self.w as i32;
                if front_edge < ROAD_START_X {
                    ROAD_START_X - front_edge
                } else {
                    0
                }
            }
            Direction::West => {
                if self.x > ROAD_END_X {
                    self.x - ROAD_END_X
                } else {
                    0
                }
            }
        }
    }

    fn check_turn(&self) -> bool {
        // Define small rectangle around turn point (10x10 region)
        let turn_region = Rect::new(self.turn_x - 5, self.turn_y - 5, 10, 10);

        // Check if car's center is in turn region
        let center = self.get_rect().center();

        turn_region.contains_point(center)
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

        // update state
        self.has_turned = true;
        self.last_turn = Some(Instant::now());
    }

    // Calculates the remaining distance and time required to clear the intersection.
    pub fn calculate_exit_intersection_metrics(&mut self) {
        let distance_to_exit: i32 = match self.direction {
            // North (Y-): Distance of TRAILING EDGE (y+h) to START_Y (300)
            Direction::North => (self.y + self.h as i32) - ROAD_START_Y,
            // South (Y+): Distance of TRAILING EDGE (y) to END_Y (600)
            Direction::South => ROAD_END_Y - self.y,
            // East (X+): Distance of TRAILING EDGE (x) to END_X (600)
            Direction::East => ROAD_END_X - self.x,
            // West (X-): Distance of TRAILING EDGE (x+w) to START_X (300)
            Direction::West => (self.x + self.w as i32) - ROAD_START_X,
        };

        // 1. Store distance
        self.distance_to_clear = distance_to_exit;

        // 2. Calculate Time-to-Clear
        if distance_to_exit > 0 {
            // If the car has NOT exited, its distance is POSITIVE. We must calculate the time.
            let velocity_px_per_sec = self.current_velocity as f32;

            if velocity_px_per_sec > 0.0 {
                let time_secs = distance_to_exit as f32 / velocity_px_per_sec;
                self.time_to_clear = Duration::from_secs_f32(time_secs);
                return;
            }
        }

        // If distance <= 0 (already exited) or velocity is 0, set time to MINIMUM (0)
        self.time_to_clear = Duration::ZERO;
    }

    
    // Calculates the remaining distance and time required to clear the intersection conflict zone
    pub fn calculate_cross_center_metrics(&mut self)  {
        // Calculate signed distance to the entry/conflict line
        let distance_to_eixt_conflict: i32 = match self.direction {
            // North (Y-):Distance of TRAILING EDGE (y+h) to CENTER_Y (450)
            Direction::North => (self.y + self.h as i32) - CENTER_Y,
            // South (Y+): Distance of TRAILING EDGE (y) to to CENTER_Y (450)
            Direction::South => CENTER_Y - self.y,
            // East (X+): Distance of TRAILING EDGE (x) to CENTER_X (450)
            Direction::East => CENTER_X - self.x,
            // West (X-):Distance of TRAILING EDGE (x+w) to  to CENTER_X (450)
            Direction::West => (self.x + self.w as i32) - CENTER_X,
        };

        // Time calculation
        if distance_to_eixt_conflict > 0 {
            // Car is BEFORE the conflict line (distance is positive)
            let velocity_px_per_sec = self.current_velocity as f32;

            if velocity_px_per_sec > 0.0 {
                let time_secs = distance_to_eixt_conflict as f32 / velocity_px_per_sec;
                self.time_to_clear = Duration::from_secs_f32(time_secs);
                return;
            }
        }

        // If distance <= 0 (already exit conflict zone) or stopped, return minimum time.
        self.time_to_clear = Duration::ZERO;
    }
    
// Assume get_lane_detection_zone is defined within this scope as a local function.

fn resolve_priority_conflict(&mut self, all_vehicles: &[Vehicle]) ->(Option<(u32, i32)>, i32){
    
    // Define the assumed speed for time calculation if the car is currently stopped.
    const CALC_VELOCITY: i32 = VelocityTier::Medium as i32; // 200 px/s
    // const TIME_SAFETY_MARGIN: Duration = Duration::from_millis(200);

    // --- 1. Calculate My Car's Exit Time (Time-to-Clear Intersection) ---
    // We must temporarily use a non-zero speed (200) for calculation if currently stopped (0), 
    // to avoid division by zero (gridlock).
    let original_velocity = self.current_velocity;
    if original_velocity == MIN_VELOCITY {
        self.current_velocity = CALC_VELOCITY;
    }

    // Calculate time for MY car to fully clear the intersection EXIT boundary.
    self.calculate_exit_intersection_metrics(); 
    let my_time_to_clear = self.time_to_clear;

    // Restore the vehicle's true stopped velocity state immediately after calculation.
    self.current_velocity = original_velocity; 

    // --- 2. Identify Conflicting Streams (Gather Targets) ---
    let yield_direction = match self.direction {
        Direction::North => Direction::West,
        Direction::South => Direction::East,
        Direction::East => Direction::North,
        Direction::West => Direction::South, 
    };
    let mut conflicting_vehicles: Vec<&Vehicle> = Vec::new();
    
   // Helper function to find cars in the 2-lane conflicting zone
    let find_conflicting_cars_2_lane = |target_dir: Direction| -> Vec<&Vehicle> {
        // Use the new 2-lane wide sensor
        let detection_zone = self.get_2_lane_detection_zone(target_dir); // Now self. is required if it's a Vehicle method
        
        // Find cars that are in the zone AND are moving (not already stopped/yielding)
        all_vehicles.iter()
            // A. Must not check self.
            .filter(|v| {
                if v.id == self.id {
                return false;
            }
            // B. Only check cars that are NOT traveling in my direction. 
            if v.start_direction == self.start_direction {
                return false;
            }
            
            // C. Must be actively moving (not already stopped/yielding) AND not committed to turn.
            if v.current_velocity <= MIN_VELOCITY || v.has_turned {
                return false;
            }
                v.get_rect().has_intersection(detection_zone)
            })
            .collect()
    };
    conflicting_vehicles.extend(find_conflicting_cars_2_lane(yield_direction));
    
    
   // --- 3. Measure Fastest Conflict Time ---
    let mut fastest_conflict_time = Duration::MAX;
    let mut conflict_id =0;
    
    for other_v in conflicting_vehicles {
        // NOTE: We only measure the time of cars that passed the 'moving' filter in get_conflicting_targets.
        let mut temp_other_v = other_v.clone(); 
        
        // Temporarily set the other car's speed to the STANDARD CALCULATION speed. 
        temp_other_v.current_velocity = CALC_VELOCITY;
        
        temp_other_v.calculate_cross_center_metrics(); 
        
        if temp_other_v.time_to_clear < fastest_conflict_time {
            fastest_conflict_time = temp_other_v.time_to_clear;
            conflict_id = temp_other_v.id;
        }
    }
    
    // If no conflicts were found (e.g., they were yielding/slow), assume clear.
    if fastest_conflict_time == Duration::MAX {
       let my_new_velocity = VelocityTier::Fast as i32;
        println!("  🚀 PRIORITY RESOLVED: GO! I {} am faster,Clears in {:?} vs Conflict clear in {:?}. my new Speed: {}", 
          self.id, my_time_to_clear, fastest_conflict_time,my_new_velocity);
        return (None, my_new_velocity);
    }

    // --- 4. Final Decision (Time Comparison) ---
    
    let my_new_velocity: i32;      
    let conflict_new_velocity: i32;
    
    // A. Tie-breaker check (my_time_to_clear == fastest_conflict_time)
   if my_time_to_clear == fastest_conflict_time {
        if self.id < conflict_id {
             // I'm older, I win 
            my_new_velocity = VelocityTier::Fast as i32;
            conflict_new_velocity = MIN_VELOCITY; 
            println!("  🚀 PRIORITY RESOLVED: GO! Only because I {} am older. Clears in {:?} vs Conflict clear in {:?}.  My new Speed: {}, Conflict ID {} New Speed: {}", 
          self.id, my_time_to_clear, fastest_conflict_time,my_new_velocity, conflict_id, conflict_new_velocity);
        } else {
             // I lose 
            my_new_velocity = MIN_VELOCITY;
            conflict_new_velocity = VelocityTier::Fast as i32;
            println!("  🛑 PRIORITY RESOLVED: WAIT. Only because I {} am younger. Clears in {:?} vs Conflict clear in {:?}. My new Speed: {}, Conflict ID {} New Speed: {}", self.id, my_time_to_clear, fastest_conflict_time,my_new_velocity, conflict_id, conflict_new_velocity); 
        }
    }
   // B. Standard Time Comparison (I am faster)
    else if my_time_to_clear < fastest_conflict_time {
        my_new_velocity = VelocityTier::Fast as i32;
        conflict_new_velocity = MIN_VELOCITY; 
          println!("  🚀 PRIORITY RESOLVED: GO! Clears in {:?} vs Conflict clear in {:?}. My new Speed: {}, Conflict ID {} New Speed: {}", 
            my_time_to_clear, fastest_conflict_time, my_new_velocity, conflict_id, conflict_new_velocity);
    }
    // C. Conflict Wins (I am slower)
     else { 
        // Conflict arrives too soon; must wait.
        my_new_velocity = MIN_VELOCITY;
        conflict_new_velocity = VelocityTier::Fast as i32;
        println!("  🛑 PRIORITY RESOLVED: WAIT. Too slow to clear. Clears in {:?} vs Conflict clear in {:?}.  My new Speed: {}, Conflict ID {} New Speed: {}", 
            my_time_to_clear, fastest_conflict_time,my_new_velocity, conflict_id, conflict_new_velocity);
    }
    // Final Output Construction
    // The conflict car is the threat, so we return the command to it.
    let conflict_command = Some((conflict_id, conflict_new_velocity));
    
   return (conflict_command, my_new_velocity);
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
        let w = self.w as i32; // vehicle width
        let h = self.h as i32; // vehicle height

        match self.direction {
            Direction::North => self.y + h > 0,
            Direction::South => self.y < SCREEN_HEIGHT as i32,
            Direction::East => self.x < SCREEN_WIDTH as i32,
            Direction::West => self.x + w > 0,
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

    pub fn get_potential_collision_vehicles<'a>(
        &self,
        all_vehicles: &'a [Vehicle],
    ) -> Vec<&'a Vehicle> {
        match self.route {
            // Right turns never collide - they take the outermost path
            Route::Right => vec![],

            // Left turns can collide with:
            // 1. Other left turns (all meet in center)
            // 2. Straight from perpendicular directions
            Route::Left => all_vehicles
                .iter()
                .filter(|v| {
                    if v.id == self.id {
                        return false;
                    }

                    // Don't collide with vehicles from same direction (different lanes)
                    if v.start_direction == self.start_direction {
                        return false;
                    }

                    // For left turns, check specific conflicting directions
                    match v.route {
                        Route::Left => {
                            if !self.has_turned {
                                // I haven't turned yet
                                if !v.has_turned && (v.in_intersection || self.in_intersection) {
                                    match self.start_direction {
                                        Direction::North => {
                                            v.start_direction == Direction::East
                                                || v.start_direction == Direction::West
                                        }
                                        Direction::South => {
                                            v.start_direction == Direction::West
                                                || v.start_direction == Direction::East
                                        }
                                        Direction::East => {
                                            v.start_direction == Direction::North
                                                || v.start_direction == Direction::South
                                        }
                                        Direction::West => {
                                            v.start_direction == Direction::South
                                                || v.start_direction == Direction::North
                                        }
                                    }
                                } else {
                                    false
                                }
                            } else {
                                // I turned
                                match self.start_direction {
                                    Direction::North => {
                                        v.start_direction == Direction::South
                                            && !v.has_turned
                                            && v.in_intersection
                                    }
                                    Direction::South => {
                                        v.start_direction == Direction::North
                                            && !v.has_turned
                                            && v.in_intersection
                                    }
                                    Direction::East => {
                                        v.start_direction == Direction::West
                                            && !v.has_turned
                                            && v.in_intersection
                                    }
                                    Direction::West => {
                                        v.start_direction == Direction::East
                                            && !v.has_turned
                                            && v.in_intersection
                                    }
                                }
                            }
                            // Left turns from different directions can collide in center, but only before they turned
                        }
                        Route::Straight => {
                            // Only consider vehicles that are in or approaching the intersection
                            if !v.in_intersection && !self.in_intersection {
                                return false; // too far to collide yet
                            }

                            // The rect is the current drawing position (x, y, w, h)
                            let rect = v.get_rect();
                            match self.start_direction {
                                Direction::North =>
                                // North left turn crosses East and South straight traffic, but be more precise
                                {
                                    if !self.has_turned {
                                        v.start_direction == Direction::East
                                            && (rect.x() + rect.width() as i32) < CENTER_X
                                    } else {
                                        v.start_direction == Direction::South
                                            && (rect.y() + rect.height() as i32) < CENTER_Y
                                    }
                                }

                                Direction::South =>
                                // South left turn crosses West and North straight traffic
                                {
                                    if !self.has_turned {
                                        v.start_direction == Direction::West && rect.x() > CENTER_X
                                    } else {
                                        v.start_direction == Direction::North && rect.y() > CENTER_Y
                                    }
                                }
                                Direction::East =>
                                // East left turn crosses South and West straight traffic
                                {
                                    if !self.has_turned {
                                        v.start_direction == Direction::South
                                            && (rect.y() + rect.height() as i32) < CENTER_Y
                                    } else {
                                        v.start_direction == Direction::West && rect.x() > CENTER_X
                                    }
                                }
                                Direction::West =>
                                // West left turn crosses North and East straight traffic
                                {
                                    if !self.has_turned {
                                        v.start_direction == Direction::North && rect.y() > CENTER_Y
                                    } else {
                                        v.start_direction == Direction::East
                                            && (rect.x() + rect.width() as i32) < CENTER_X
                                    }
                                }
                            }
                        }
                        Route::Right => false, // Right turns don't conflict with left turns
                    }
                })
                .collect(),

            // Straight can collide with:
            // 1. Other straight from perpendicular directions
            // 2. Left turns from perpendicular directions (but NOT same final direction)
            Route::Straight => all_vehicles
                .iter()
                .filter(|v| {
                    if v.id == self.id {
                        return false;
                    }

                    // Don't collide with cars from same direction (parallel lanes)
                    if v.start_direction == self.start_direction {
                        return false;
                    }

                    // Don't collide with cars going opposite direction (other side of road), only route left might collide
                    if v.start_direction == self.start_direction.opposite()
                        && v.route != Route::Left
                    {
                        return false;
                    }
                    // The rect is the current drawing position (x, y, w, h)
                    let rect = v.get_rect();
                    match v.route {
                        Route::Straight => match self.direction {
                            Direction::North => {
                                v.direction == Direction::West && rect.x() > ROAD_END_X
                            }
                            Direction::South => {
                                v.direction == Direction::East
                                    && (rect.x() + rect.width() as i32) < ROAD_START_X
                            }
                            Direction::East => {
                                v.direction == Direction::North && rect.y() > ROAD_END_Y
                            }
                            Direction::West => {
                                v.direction == Direction::South && rect.y() < ROAD_START_Y
                            }
                        }, // Straight from perpendicular direction can collide
                        Route::Left => {
                            // **LANE-AWARE COLLISION**: Left turns that end in same direction as straight should NOT collide
                            if !v.has_turned {
                                let rect = self.get_rect();
                                match self.direction {
                                    Direction::North => {
                                        v.start_direction == Direction::West
                                            && (rect.y() + rect.height() as i32) >= ROAD_START_Y
                                    }
                                    Direction::South => {
                                        v.start_direction == Direction::East
                                            && rect.y() <= ROAD_END_Y
                                    }
                                    Direction::East => {
                                        v.start_direction == Direction::North
                                            && rect.x() <= ROAD_END_X
                                    }
                                    Direction::West => {
                                        v.start_direction == Direction::South
                                            && (rect.x() + rect.width() as i32) >= ROAD_START_X
                                    }
                                }
                            } else {
                                false
                            }
                        }
                        Route::Right => false, // Right turns use outer path, no collision
                    }
                })
                .collect(),
        }
    }

    pub fn will_collide(&self, other: &Vehicle, time_per_frame: Duration, frames: u32) -> bool {
        if self.id == other.id || self.time_in_system > other.time_in_system {
            // TODO not sure use this correct
            return false;
        }

        for (x, y, t) in other.get_trajectory(other.current_velocity, time_per_frame, frames) {
            for (own_x, own_y, own_t) in
                self.get_trajectory(self.current_velocity, time_per_frame, frames)
            //  Use same 'frames', instead of always
            {
                // changed >= to > etc. as cars in adjacent lanes were considered colliding because they overlapped by 1 pixel.
                if own_x + self.w as i32 > x
                    && own_x < x + other.w as i32
                    && own_y + self.h as i32 > y
                    && own_y < y + other.h as i32
                    && own_t == t
                {
                    if t < 2 {
                        println!("got close! {} and {} in {} frames", self.id, other.id, t);
                    }
                    return true;
                }
            }
        }
        return false;
    }

    // calculate where the car will be in future at a given speed, can decide how many steps to calculate
    // currently returning x and y coords from rect and the time in future that this position will be, last bit may be unnecessary
    pub fn get_trajectory(
        &self,
        velocity: i32,
        time_per_frame: Duration,
        frames: u32,
    ) -> Vec<(i32, i32, i32)> {
        //can decide how many steps to calculate, or make it a parameter. possible can get all positions but then would break/ be infinite if car is ever not moving.
        (0..=frames)
            .map(|frame| {
                let (x, y) = self.calculate_new_position(velocity as f32, frame * time_per_frame);
                (x, y, frame as i32)
            })
            .collect::<Vec<(i32, i32, i32)>>()
    }

    fn calculate_new_position(&self, velocity: f32, time: Duration) -> (i32, i32) {
        // Handle zero velocity case
        if velocity <= 0.0 {
            return (self.x, self.y);
        }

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

        // For straight routes, no turning - just move in current direction
        if self.route == Route::Straight {
            return match direction {
                Direction::North => (start_x, start_y - (velocity * time.as_secs_f32()) as i32),
                Direction::South => (start_x, start_y + (velocity * time.as_secs_f32()) as i32),
                Direction::East => (start_x + (velocity * time.as_secs_f32()) as i32, start_y),
                Direction::West => (start_x - (velocity * time.as_secs_f32()) as i32, start_y),
            };
        }

        // For turning routes, calculate time to reach turn point
        let (x_to_turn_point, y_to_turn_point) = (turn_x - start_x, turn_y - start_y);

        let time_to_turn_point = match direction {
            Direction::North => {
                if y_to_turn_point >= 0 {
                    y_to_turn_point as f32 / velocity // Moving up (negative y), positive distance
                } else {
                    -y_to_turn_point as f32 / velocity
                }
            }
            Direction::South => y_to_turn_point as f32 / velocity,
            Direction::East => x_to_turn_point as f32 / velocity,
            Direction::West => {
                if x_to_turn_point <= 0 {
                    -x_to_turn_point as f32 / velocity // Moving left (negative x), positive distance
                } else {
                    x_to_turn_point as f32 / velocity
                }
            }
        };

        let time_after_turn = time.as_secs_f32() - time_to_turn_point;

        // Check if we've reached the turn point and started turning
        if time_after_turn > 0.0 && time_to_turn_point >= 0.0 {
            // Vehicle has turned, now moving in end_direction
            match end_direction {
                Direction::North => (turn_x, turn_y - (velocity * time_after_turn) as i32),
                Direction::South => (turn_x, turn_y + (velocity * time_after_turn) as i32),
                Direction::East => (turn_x + (velocity * time_after_turn) as i32, turn_y),
                Direction::West => (turn_x - (velocity * time_after_turn) as i32, turn_y),
            }
        } else {
            // Vehicle hasn't reached turn point yet, moving in original direction
            match direction {
                Direction::North => (start_x, start_y - (velocity * time.as_secs_f32()) as i32),
                Direction::South => (start_x, start_y + (velocity * time.as_secs_f32()) as i32),
                Direction::East => (start_x + (velocity * time.as_secs_f32()) as i32, start_y),
                Direction::West => (start_x - (velocity * time.as_secs_f32()) as i32, start_y),
            }
        }
    }

    pub fn is_safe_to_move(
        &self,
        all_vehicles: &[Vehicle], // Changed from Vec<Vehicle>
        time_per_frame: Duration,
        frames: u32,
    ) -> bool {
        !self
            .get_potential_collision_vehicles(all_vehicles)
            .iter()
            .any(|vehicle| self.will_collide(vehicle, time_per_frame, frames))
    }

    /// Checks if another vehicle is within unsafe distance
    pub fn is_close_call(&self, other: &Vehicle, safety_margin: i32) -> bool {
        if self.id == other.id {
            return false;
        }

        let rect1 = self.get_rect();
        let rect2 = other.get_rect();

        // Calculate the distance between closest edges
        let dx = (rect1.x() - rect2.x()).abs() - (rect1.width() + rect2.width()) as i32 / 2;
        let dy = (rect1.y() - rect2.y()).abs() - (rect1.height() + rect2.height()) as i32 / 2;

        let distance = (dx.max(0).pow(2) + dy.max(0).pow(2)) as f32;
        // debug
      /*   println!(
            "⚠️ 💥 distance between car {} and {} is:{}",
            self.id, other.id, distance
        ); */

        distance.sqrt() < safety_margin as f32 && distance.sqrt() > 0.0
    }

    fn is_standby_position(&self) -> bool {
        let standby_offset = 0;
        let h = self.h as i32;
        let w = self.w as i32;

        // L and S only
        match self.route {
            Route::Right => return false,
            Route::Left | Route::Straight => {}
        }

        let in_standby_postion = match self.start_direction {
            Direction::North => self.y <= (ROAD_END_Y - standby_offset),
            Direction::South => (self.y + h) >= (ROAD_START_Y + standby_offset),
            Direction::East => (self.x + w) >= (ROAD_START_X + standby_offset),
            Direction::West => self.x <= (ROAD_END_X - standby_offset),
        };

        if in_standby_postion {
            return true;
        }
        false
    }

    // create a sensor box in fornt of the car
    fn get_sensor_position(&self) -> (i32, i32) {
        let sensor_size = VEHICLE_MIN as i32;
        let mut x = self.x;
        let mut y = self.y;

        match self.direction {
            Direction::North => {
                // Place sensor one vehicle length ahead (Y position minus the sensor size)
                y -= sensor_size;
            }
            Direction::South => {
                // Place sensor after the car's bottom edge (self.y + self.h)
                y += self.h as i32;
            }
            Direction::East => {
                // Place sensor after the car's right edge (self.x + self.w)
                x += self.w as i32;
            }
            Direction::West => {
                // Place sensor one vehicle length ahead (X position minus the sensor size)
                x -= sensor_size;
            }
        }
        // Return the (X, Y) top-left corner of the sensor box
        (x, y)
    }

    fn is_collision_detected(&self, other: &Vehicle) -> bool {
        if self.id == other.id {
            return false;
        }
        if self.route == Route::Right {
            return false;
        }
        // define our sensor box
        let (sx, sy) = self.get_sensor_position();

        // The sensor box is a small square (50x50, based on the car size)
        let sensor_rect = Rect::new(sx, sy, VEHICLE_MIN, VEHICLE_MIN);

        // Define the Target Vehicle's Box (Rect2)
        let other_rect = other.get_rect();

        // If overlap, mean collide
        sensor_rect.has_intersection(other_rect)
    }
    
     // Helper function to get the detection zone for a specific lane.
    fn get_lane_detection_zone(&self,direction_to_check: Direction, lane_route: Route) -> Rect {
            // Queue length: Entire road approach (900 - 600 = 300)
            const DETECTION_LENGTH: i32 = (SCREEN_BOTTOM_Y - ROAD_END_Y) + (LANE_WIDTH as i32 * 2);
            const LANE_WIDTH_I32: i32 = LANE_WIDTH as i32;

            // This logic determines the top-left (X, Y) coordinate of the 50x200 sensor box
            let (x, y, w, h) = match (direction_to_check, lane_route) {
                // NORTHBOUND LANES (X-range: 450 to 550)
                (Direction::North, Route::Left) => (
                    CENTER_X,
                    CENTER_Y - LANE_WIDTH_I32,
                    LANE_WIDTH_I32,
                    DETECTION_LENGTH,
                ),
                (Direction::North, Route::Straight) => (
                    CENTER_X + LANE_WIDTH_I32,
                    CENTER_Y - LANE_WIDTH_I32,
                    LANE_WIDTH_I32,
                    DETECTION_LENGTH,
                ),

                // SOUTHBOUND LANES (X-range: 350 to 450)
                (Direction::South, Route::Left) => (
                    CENTER_X - LANE_WIDTH_I32,
                    CENTER_Y - LANE_WIDTH_I32 - DETECTION_LENGTH,
                    LANE_WIDTH_I32,
                    DETECTION_LENGTH,
                ),
                (Direction::South, Route::Straight) => (
                    CENTER_X - LANE_WIDTH_I32 * 2,
                    CENTER_Y - LANE_WIDTH_I32 - DETECTION_LENGTH,
                    LANE_WIDTH_I32,
                    DETECTION_LENGTH,
                ),

                // EASTBOUND LANES (Y-range: 450 to 550)
                (Direction::East, Route::Left) => (
                    CENTER_X - LANE_WIDTH_I32 - DETECTION_LENGTH,
                    CENTER_Y,
                    DETECTION_LENGTH,
                    LANE_WIDTH_I32,
                ),
                (Direction::East, Route::Straight) => (
                    CENTER_X - LANE_WIDTH_I32 - DETECTION_LENGTH,
                    CENTER_Y + LANE_WIDTH_I32,
                    DETECTION_LENGTH,
                    LANE_WIDTH_I32,
                ),

                // WESTBOUND LANES (Y-range: 350 to 450)
                (Direction::West, Route::Left) => (
                    CENTER_X + LANE_WIDTH_I32,
                    CENTER_Y,
                    DETECTION_LENGTH,
                    LANE_WIDTH_I32,
                ),
                (Direction::West, Route::Straight) => (
                    CENTER_X + LANE_WIDTH_I32,
                    CENTER_Y - LANE_WIDTH_I32,
                    DETECTION_LENGTH,
                    LANE_WIDTH_I32,
                ),

                // Right turns are not typically checked for priority yielding
                _ => panic!("Lane not defined for check!"),
            };

            Rect::new(x, y, w as u32, h as u32)
        }
        
        // This function should be defined inside the Vehicle impl block.
    fn get_2_lane_detection_zone(&self,direction_to_check: Direction) -> Rect {
        // Queue length: Entire road approach (900 - 600 = 300) + buffer (50*2=100)
        const DETECTION_LENGTH: i32 = (SCREEN_BOTTOM_Y - ROAD_END_Y) + (LANE_WIDTH as i32 * 2);
        const LANE_WIDTH_I32: i32 = LANE_WIDTH as i32;

        // This logic defines a zone that is 2 lanes wide (100 units)
        let (x, y, w, h) = match direction_to_check {
                Direction::North => (
                    CENTER_X,
                    CENTER_Y - LANE_WIDTH_I32,
                    LANE_WIDTH_I32 * 2,
                    DETECTION_LENGTH,
                ),
                Direction::South => (
                    CENTER_X - (LANE_WIDTH_I32 * 2),
                    CENTER_Y - LANE_WIDTH_I32 - DETECTION_LENGTH,
                    LANE_WIDTH_I32 * 2,
                    DETECTION_LENGTH,
                ),
                Direction::East => (
                    CENTER_X - LANE_WIDTH_I32 - DETECTION_LENGTH,
                    CENTER_Y + LANE_WIDTH_I32,
                    DETECTION_LENGTH,
                    LANE_WIDTH_I32 * 2,
                ),
                Direction::West => (
                    CENTER_X + LANE_WIDTH_I32,
                    CENTER_Y - (LANE_WIDTH_I32 * 2),
                    DETECTION_LENGTH,
                    LANE_WIDTH_I32 * 2,
                ),
            };
        Rect::new(x, y, w as u32, h as u32)
    }

    fn should_wait(&self, all_vehicles: &[Vehicle]) -> bool {
        // 1. precheck,
        // TODO: not sure about precheck has_turn, this is temerary fix self blocked becase the priority check
        // TODO: still have to improve that closure function, self.is_standby_position function seems totally unecessary...
        if self.has_turned || !self.is_standby_position() {
            return false;
        }

        // This closure calls the new specific geometry function
        let is_lane_occupied = |target_dir: Direction, target_route: Route| -> bool {
            let detection_zone = self.get_lane_detection_zone(target_dir, target_route);
            for v in all_vehicles.iter().filter(|v| v.id != self.id) {
                // If the car has already turned, IGNORE it.
                if v.has_turned {
                    continue;
                }

                if v.get_rect().has_intersection(detection_zone) {
                    return true;
                }
            }
            false
        };

        // 2. Specialized Westbound Check (more strict)
        if self.direction == Direction::West {
            if self.route == Route::Left {
                // Oncoming traffic (Southbound approach)
                // Left turn only check both L lanes
                let south_left_occupied = is_lane_occupied(Direction::South, Route::Left);

                // Side clearance check: STOP if (!Eastbound || !Northbound) is TRUE
                let east_left_is_present = is_lane_occupied(Direction::East, Route::Left);
                let east_straight_is_present = is_lane_occupied(Direction::East, Route::Straight);
                let north_left_is_present = is_lane_occupied(Direction::North, Route::Left);
                let north_straight_is_present = is_lane_occupied(Direction::North, Route::Straight);

                let side_clearance_condition = !east_left_is_present
                    || !east_straight_is_present
                    || !north_left_is_present
                    || !north_straight_is_present;

                if south_left_occupied && side_clearance_condition {
                    println!("  ⚖️  Westbound Triggered.");
                    return true; // Should wait
                }
            }

            if self.route == Route::Straight {
                // Oncoming traffic (Southbound approach)
                // Straight need to check both S and L lanes
                let south_straight_occupied = is_lane_occupied(Direction::South, Route::Straight);
                let south_left_occupied = is_lane_occupied(Direction::South, Route::Left);
                if south_straight_occupied || south_left_occupied {
                    return true; // Should wait
                }
            }
        }

        // 3. Standard Priority Check for North, South, East
        // Determine the direction we must yield to (the right-hand stream)
        let yield_direction = match self.direction {
            Direction::North => Direction::West,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
            Direction::West => return false, // Already checked above
        };

        // --- Lane-Specific Conflict Check ---
        // Check if the conflicting direction has ANY through-traffic (Straight OR Left).
        if self.route == Route::Straight {
            let conflict_straight = is_lane_occupied(yield_direction, Route::Straight);
            let conflict_left = is_lane_occupied(yield_direction, Route::Left);

            if conflict_straight || conflict_left {
                return true; // Stop: Standard right-of-way required.
            }
        }
        if self.route == Route::Left {
            let left_conflict = is_lane_occupied(yield_direction, Route::Left);
            if left_conflict {
                return true; // Stop: Standard right-of-way required.
            }
        }

        // Passed all checks: The car does not need to wait for priority.
        false
    }

    fn must_brake(&self, all_vehicles: &[Vehicle], dt: Duration) -> bool {
        if self.route == Route::Right {
            return false;
        }
        // Does the car need to stop due to an immediate physical obstruction?
        let collision_risk_imminent = all_vehicles.iter().any(|other_v| {
             // Apply Gridlock Tie-Breaker: Ignore slow/stopped cars if I am older (lower ID) or straight.
            //TODO: not sure about id check is correct...
            // Ignore if I am straight and the other car is a slow turner, not sure...
            if  other_v.route == Route::Left && other_v.current_velocity < MIN_VELOCITY {
                return false;
            }

            // Perform the physical sensor check
            self.is_collision_detected(other_v)
        });

        if collision_risk_imminent {
            // DECISION: Stop
            println!(
                "🚥 Vehicle {} at ({}, {}): 💥 Collision Risk",
                self.id, self.x, self.y
            );
            // If there is a collision risk, STOP regardless of any other rule.
            return true;
        }

        // Test use is_safe_to_mov
        // TODO: this not right now, above method is better
        // let collision_risk_imminent = !self.is_safe_to_move(all_vehicles, dt, 30);

        false // GO
    }
}
