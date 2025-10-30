use crate::constants::{INTERSECTION_START, LANE_WIDTH, SAFE_DISTANCE, VEHICLE_MAX};
use crate::vehicle::{Direction, Route, Vehicle, VelocityTier};
use sdl2::rect::Point;
use std::collections::HashSet;

// A tile coordinate (col, row) for the 6x6 grid
type Tile = (i32, i32);
// A reservation (tick_number, col, row)
type Reservation = (u64, i32, i32);

pub struct SmartIntersection {
    // Stores (tick_number, tile_x, tile_y)
    // A tile is "reserved" if it's in this set.
    reservations: HashSet<Reservation>,
    frame_counter: u64,
    current_tick: u64,
}

impl SmartIntersection {
    pub fn new() -> Self {
        SmartIntersection {
            reservations: HashSet::new(),
            frame_counter: 0,
            current_tick: 0,
        }
    }

    /// The main AI "thinking" function.
    /// This is called every frame, but the logic only runs on a 25-frame "tick".
    pub fn update_vehicle_speeds(&mut self, vehicles: &mut [Vehicle]) {
        self.frame_counter += 1;

        // --- Only think on the 25-frame tick ---
        if self.frame_counter % 25 != 0 {
            return; // Not a tick frame, cars continue at their committed speed
        }

        self.current_tick += 1;

        // 1. Clean up old reservations
        let current_tick = self.current_tick;
        self.reservations
            .retain(|(tick, _, _)| *tick >= current_tick);

        // 2. Plan and reserve paths
        let mut new_reservations = HashSet::new();

        // Sort vehicles by distance to intersection.
        let mut vehicle_indices: Vec<usize> = (0..vehicles.len()).collect();
        vehicle_indices
            .sort_by_key(|&i| vehicles[i].distance_to_enter_intersection() as u32);

        for i in vehicle_indices {
            // --- FIX FOR E0502: Perform read-only checks first ---
            
            // 1. Set a base planned speed
            let mut planned_speed = VelocityTier::Medium;

            // 2. Perform intra-lane safety check (rear-ending) using immutable borrows
            if let Some(ahead_v) = self.find_vehicle_ahead(&vehicles[i], &vehicles, i) {
                let min_safe_dist = SAFE_DISTANCE + VEHICLE_MAX as i32;
                let distance = vehicles[i].get_distance_to_vehicle(ahead_v);

                if distance < min_safe_dist {
                    // Adopt the speed of the vehicle ahead, or our current speed, whichever is slower.
                    planned_speed = ahead_v.current_velocity.min(planned_speed);
                }
            }
            
            // --- Now we can safely get the mutable borrow ---
            let vehicle = &mut vehicles[i];
            vehicle.current_velocity = planned_speed; // Apply the speed from the safety check

            // A. Handle simple cases (fast exit or safe right turn)
            if vehicle.has_cleared_intersection() {
                vehicle.current_velocity = VelocityTier::Fast;
                continue;
            }
            if vehicle.route() == Route::Right {
                vehicle.current_velocity = VelocityTier::Medium; // Always safe
                continue;
            }
            
            // B. If intra-lane check forced a stop, don't let intersection logic speed it up
            if vehicle.current_velocity == VelocityTier::Stop {
                continue;
            }

            // C. Get the vehicle's path for intersection planning
            let path = self.get_vehicle_path(vehicle.original_direction(), vehicle.route());

            let (planning_tile, next_tile) =
                match self.get_planning_tiles(vehicle, &path) {
                    Some(tiles) => tiles,
                    None => {
                        // Not near/in intersection.
                        // Intra-lane check has already set speed, so just continue.
                        continue;
                    }
                };

            // D. Plan the car's speed for the NEXT tick
            let (reserved_slot, new_speed) = self.plan_next_move(
                planning_tile,
                next_tile,
                &self.reservations,
                &new_reservations,
            );

            // Final speed is the MINIMUM of the (intra-lane) planned_speed and the (inter-lane) new_speed
            vehicle.current_velocity = vehicle.current_velocity.min(new_speed);
            new_reservations.insert(reserved_slot);
        }

        // 3. Commit all new reservations for this tick
        self.reservations.extend(new_reservations);
    }

    /// The "Brain". Decides a vehicle's speed and returns its (reservation_slot, new_speed)
    fn plan_next_move(
        &self,
        planning_tile: Tile,
        next_tile: Tile,
        all_reservations: &HashSet<Reservation>,
        new_reservations: &HashSet<Reservation>,
    ) -> (Reservation, VelocityTier) {
        
        let next_tick = self.current_tick + 1;
        let (plan_x, plan_y) = planning_tile;
        let (next_x, next_y) = next_tile;

        // --- Slot 1: Try to move at MEDIUM speed ---
        // This reserves the *next* tile for the next tick, as 2px/frame * 25 frames = 50px
        let medium_slot = (next_tick, next_x, next_y);
        if !all_reservations.contains(&medium_slot)
            && !new_reservations.contains(&medium_slot)
        {
            // Success! Path is clear for medium speed.
            return (medium_slot, VelocityTier::Medium);
        }

        // --- Slot 2: Try to move at SLOW speed ---
        // This reserves the *current* tile for the next tick, as 1px/frame * 25 frames = 25px
        // The car will still be mostly in its "planning_tile".
        let slow_slot = (next_tick, plan_x, plan_y);
        if !all_reservations.contains(&slow_slot) && !new_reservations.contains(&slow_slot)
        {
            // Success! Can "wait" in its current tile by moving slowly.
            return (slow_slot, VelocityTier::Slow);
        }

        // --- Slot 3: Must STOP (Last Resort) ---
        // Both Medium and Slow slots are taken. Stop and re-reserve the current tile.
        let stop_slot = (next_tick, plan_x, plan_y);
        return (stop_slot, VelocityTier::Stop);
    }

    /// Gets the current tile and next tile for planning.
    fn get_planning_tiles(
        &self,
        vehicle: &Vehicle,
        path: &Vec<Tile>,
    ) -> Option<(Tile, Tile)> {
        if path.is_empty() {
            return None;
        }

        if vehicle.in_intersection {
            let (current_col, current_row) = self.get_tile_from_pos(vehicle.rect.center());

            // Find current position in path
            if let Some(current_index) =
                path.iter().position(|&tile| tile == (current_col, current_row))
            {
                if current_index + 1 < path.len() {
                    // We are in the grid and have a next tile
                    return Some(((current_col, current_row), path[current_index + 1]));
                } else {
                    // We are on the *last* tile of the path, no next tile to plan for
                    // "Wait" on this last tile until we clear.
                    return Some(((current_col, current_row), (current_col, current_row)));
                }
            }
            // Fallback: Car is "in" but not centered on a tile (e.g., turning).
            // Find the *closest* tile on its path.
            if let Some(closest_tile) = path.iter().min_by_key(|(px, py)| {
                let tile_center_x = INTERSECTION_START + *px * 50 + 25;
                let tile_center_y = INTERSECTION_START + *py * 50 + 25;
                let vehicle_center = vehicle.rect.center();
                let dx = vehicle_center.x() - tile_center_x;
                let dy = vehicle_center.y() - tile_center_y;
                dx * dx + dy * dy // Use squared distance for comparison
            }) {
                // Re-run logic with the closest tile
                return self.get_planning_tiles_from_tile(*closest_tile, path);
            }
            
            // Absolute fallback
            return Some((path[0], path[1]));

        } else if vehicle.is_near_intersection() {
            // Car is approaching, plan for entry.
            // planning_tile = first tile, next_tile = second tile
            if path.len() > 1 {
                return Some((path[0], path[1]));
            } else {
                return Some((path[0], path[0])); // Should only happen for Right turns
            }
        }

        // Car is too far away to plan
        return None;
    }

    /// Helper for get_planning_tiles to avoid recursion
    fn get_planning_tiles_from_tile(&self, tile: Tile, path: &Vec<Tile>) -> Option<(Tile, Tile)> {
         if let Some(current_index) = path.iter().position(|&t| t == tile) {
             if current_index + 1 < path.len() {
                 return Some((tile, path[current_index + 1]));
             } else {
                 return Some((tile, tile)); // On last tile
             }
         }
         None
    }

    /// Helper to get tile (col, row) from pixel (x, y)
    fn get_tile_from_pos(&self, pos: Point) -> Tile {
        let lane_width = LANE_WIDTH as i32; // 50
        let col = (pos.x - INTERSECTION_START) / lane_width;
        let row = (pos.y - INTERSECTION_START) / lane_width;
        (col.max(0).min(5), row.max(0).min(5)) // Clamp to 6x6 grid
    }

    /// Returns the exact sequence of 6x6 grid tiles for a given path.
    /// (0,0) is Top-Left, (5,5) is Bottom-Right.
    fn get_vehicle_path(&self, direction: Direction, route: Route) -> Vec<Tile> {
        match (direction, route) {
            // --- NORTHBOUND (from South) ---
            // Enters Col 3, sharp turn at (3,3)
            (Direction::North, Route::Left) => {
                vec![(3, 5), (3, 4), (3, 3), (2, 3), (1, 3), (0, 3)]
            }
            // Enters Col 4, straight up
            (Direction::North, Route::Straight) => {
                vec![(4, 5), (4, 4), (4, 3), (4, 2), (4, 1), (4, 0)]
            }
            // Enters Col 5, (safe path)
            (Direction::North, Route::Right) => vec![(5, 5), (5, 4), (5, 3), (5, 2), (5, 1), (5, 0)], // Full path

            // --- SOUTHBOUND (from North) ---
            // Enters Col 2, sharp turn at (2,2)
            (Direction::South, Route::Left) => {
                vec![(2, 0), (2, 1), (2, 2), (3, 2), (4, 2), (5, 2)]
            }
            // Enters Col 1, straight down
            (Direction::South, Route::Straight) => {
                vec![(1, 0), (1, 1), (1, 2), (1, 3), (1, 4), (1, 5)]
            }
            // Enters Col 0, (safe path)
            (Direction::South, Route::Right) => vec![(0, 0), (0, 1), (0, 2), (0, 3), (0, 4), (0, 5)], // Full path

            // --- EASTBOUND (from West) ---
            // Enters Row 3, sharp turn at (2,3)
            (Direction::East, Route::Left) => {
                vec![(0, 3), (1, 3), (2, 3), (2, 2), (2, 1), (2, 0)]
            }
            // Enters Row 4, straight right
            (Direction::East, Route::Straight) => {
                vec![(0, 4), (1, 4), (2, 4), (3, 4), (4, 4), (5, 4)]
            }
            // Enters Row 5, (safe path)
            (Direction::East, Route::Right) => vec![(0, 5), (1, 5), (2, 5), (3, 5), (4, 5), (5, 5)], // Full path

            // --- WESTBOUND (from East) ---
            // Enters Row 2, sharp turn at (3,2)
            (Direction::West, Route::Left) => {
                vec![(5, 2), (4, 2), (3, 2), (3, 3), (3, 4), (3, 5)]
            }
            // Enters Row 1, straight left
            (Direction::West, Route::Straight) => {
                vec![(5, 1), (4, 1), (3, 1), (2, 1), (1, 1), (0, 1)]
            }
            // Enters Row 0, (safe path)
            (Direction::West, Route::Right) => vec![(5, 0), (4, 0), (3, 0), (2, 0), (1, 0), (0, 0)], // Full path
        }
    }

    /// Finds the vehicle (if any) directly in front of 'vehicle' in the same lane.
    fn find_vehicle_ahead<'a>(&self, vehicle: &Vehicle, all_vehicles: &'a [Vehicle], index: usize) -> Option<&'a Vehicle> {
        let mut closest_vehicle: Option<&Vehicle> = None;
        let mut min_distance = i32::MAX;

        for (i, other_v) in all_vehicles.iter().enumerate() {
            if i == index {
                continue;
            }

            // Must be same original direction and same route to be in the same lane
            if other_v.original_direction() == vehicle.original_direction() 
               && other_v.route() == vehicle.route() {
                
                let distance = vehicle.get_distance_to_vehicle(other_v);
                
                // distance > 0 means other_v is in front
                if distance > 0 && distance < min_distance {
                    min_distance = distance;
                    closest_vehicle = Some(other_v);
                }
            }
        }
        closest_vehicle
    }
}