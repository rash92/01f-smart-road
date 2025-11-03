use crate::constants::{INTERSECTION_START, LANE_WIDTH, SAFE_DISTANCE, VEHICLE_MAX};
use crate::vehicle::{Direction, Route, Vehicle, VelocityTier};
use sdl2::rect::Point;
use std::collections::{HashMap, HashSet};

// A tile coordinate (col, row) for the 6x6 grid 
type Tile = (i32, i32);
// A reservation (tick_number, col, row) 
// We will store reservations by Tile for faster lookup
type ReservationMap = HashMap<Tile, HashSet<u64>>;

// This plan is stored in the Vehicle struct once calculated
#[derive(Clone, Debug, Copy)]
pub struct VehiclePlan {
    pub entry_tick: u64, // The tick number this vehicle will enter its first tile
    pub approach_speed: VelocityTier, // The speed to use while approaching
}

// Internal helper struct to describe a path's collision points
struct PathInfo {
    // (Tile, Ticks from entry)
    collision_points: Vec<(Tile, u64)>,
}

pub struct SmartIntersection {
    // Stores which tick a tile is reserved for 
    reservations: ReservationMap,
    frame_counter: u64,
    current_tick: u64,
}

impl SmartIntersection {
    pub fn new() -> Self {
        SmartIntersection {
            reservations: HashMap::new(),
            frame_counter: 0,
            current_tick: 0,
        }
    }

    /// The main AI "thinking" function.
    pub fn update_vehicle_speeds(&mut self, vehicles: &mut [Vehicle]) {
        self.frame_counter += 1;
        // --- Only think on the 25-frame tick --- 
        if self.frame_counter % 25 != 0 {
            // Not a tick frame, just apply intra-lane safety
            self.apply_intra_lane_safety(vehicles);
            return;
        }

        self.current_tick += 1;
        let current_tick = self.current_tick;

        // 1. Clean up old reservations
        for reserved_ticks in self.reservations.values_mut() {
            reserved_ticks.retain(|&tick| tick >= current_tick);
        }

        // 2. Plan paths for new, approaching vehicles
        let mut new_reservations_this_tick: ReservationMap = HashMap::new();

        // We must sort vehicles by distance so the one in front plans first.
        let mut vehicle_indices: Vec<usize> = (0..vehicles.len()).collect();
        vehicle_indices.sort_by_key(|&i| {
            // We only care about sorting vehicles that are *about to plan*.
            if vehicles[i].plan.is_none() && vehicles[i].is_near_intersection() {
                vehicles[i].distance_to_enter_intersection() as u32
            } else {
                u32::MAX // Put already-planned vehicles at the back
            }
        });
        
        for i in vehicle_indices {
            let vehicle = &mut vehicles[i];
            // Plan path only ONCE when vehicle is near and has no plan
            if vehicle.plan.is_none() && vehicle.is_near_intersection() {
                let (plan, reservations) = self.find_clear_path(
                    vehicle,
                    current_tick,
                    &self.reservations, // Check old reservations
                    &new_reservations_this_tick, // Check reservations from this tick
                );

                vehicle.plan = Some(plan);
                
                // Add these new reservations to our temporary map
                // so the *next* car in this loop can see them.
                for (tile, tick) in reservations {
                    new_reservations_this_tick
                        .entry(tile)
                        .or_default()
                        .insert(tick);
                }
            }
        }

        // 3. Commit all new reservations for this tick to the permanent map
        for (tile, ticks) in new_reservations_this_tick {
            self.reservations
                .entry(tile)
                .or_default()
                .extend(ticks);
        }

        // 4. Apply all logic (Intra-lane + Inter-lane)
        self.apply_intra_lane_safety(vehicles);
    }

    /// Finds the *earliest* tick a vehicle can pass the intersection
    /// by checking a "fast" (Medium) and "slow" path.
    fn find_clear_path(
        &self,
        vehicle: &Vehicle,
        current_tick: u64,
        all_reservations: &ReservationMap,
        new_reservations: &ReservationMap, // <-- ADD THIS
    ) -> (VehiclePlan, Vec<(Tile, u64)>) {
        let path_info =
            self.get_path_info(vehicle.original_direction(), vehicle.route());

        // A car at Medium (2px/f) takes 50 frames (2 ticks) to cross 100px.
        const TICKS_TO_ENTRY_AT_MEDIUM: u64 = 2;
        // A car at Slow (1px/f) takes 100 frames (4 ticks) to cross 100px.
        const TICKS_TO_ENTRY_AT_SLOW: u64 = 4;

        let mut delay_ticks = 0;
        
        loop {
            // This loop now checks distinct paths:
            // 1. delay_ticks = 0: Try Medium speed (arrives in 2 ticks)
            // 2. delay_ticks = 1: Try Slow speed (arrives in 4 ticks)
            // 3. delay_ticks = 2: Try Slow speed + 1 tick delay (arrives in 5 ticks)
            // etc.
            let (proposed_entry_tick, proposed_speed) = if delay_ticks == 0 {
                // 1. First, try the Medium speed path
                (current_tick + TICKS_TO_ENTRY_AT_MEDIUM, VelocityTier::Medium)
            } else {
                // 2. If that failed, try the Slow speed path, adding extra delay
                (current_tick + TICKS_TO_ENTRY_AT_SLOW + (delay_ticks - 1), VelocityTier::Slow)
            };

            let mut has_collision = false;
            let mut proposed_reservations = Vec::new();

            // Check this path's collision points against the global reservation list
            for (tile, ticks_from_entry) in &path_info.collision_points {
                let arrival_tick = proposed_entry_tick + *ticks_from_entry;

                // Check if this (tile, tick) combo is already taken
                let is_in_all = all_reservations
                    .get(tile)
                    .map_or(false, |ticks| ticks.contains(&arrival_tick));
                
                let is_in_new = new_reservations
                    .get(tile)
                    .map_or(false, |ticks| ticks.contains(&arrival_tick));

                if is_in_all || is_in_new {
                    has_collision = true;
                    break; // This path is blocked, try again
                }
                
                // We return a Vec, as the caller will merge it.
                proposed_reservations.push((*tile, arrival_tick));
            }

            if !has_collision {
                // Success! Found a clear path.
                let plan = VehiclePlan {
                    entry_tick: proposed_entry_tick,
                    approach_speed: proposed_speed,
                };
                return (plan, proposed_reservations);
            }

            // Collision detected, try again
            delay_ticks += 1;
        }
    }

    /// This function applies speeds based on BOTH intra-lane (rear-end)
    /// safety and the long-term intersection plan.
    fn apply_intra_lane_safety(&self, vehicles: &mut [Vehicle]) {
        let vehicle_indices: Vec<usize> = (0..vehicles.len()).collect();

        for i in vehicle_indices {
            // --- A. INTER-LANE (Intersection) Logic ---
            // Determine the "planned" speed first.
            let mut planned_speed = VelocityTier::Medium;

            if vehicles[i].has_cleared_intersection() {
                planned_speed = VelocityTier::Fast;
            } else if let Some(plan) = vehicles[i].plan {
                
                // NEW LOGIC:
                // If we have a plan, follow its approach speed
                // *until* we reach the intersection.
                if vehicles[i].is_near_intersection() && !vehicles[i].in_intersection {
                     // We are in the 100px approach zone,
                     // so use the speed from the plan.
                    planned_speed = plan.approach_speed;
                }
                // Once `in_intersection` becomes true, this `if`
                // will be false, and speed defaults back to Medium.
                
            }
            // else: no plan yet (too far away), proceed at Medium.

            // --- B. INTRA-LANE (Rear-end) Logic ---
            // This logic overrides the plan if a car is in front.
            let mut final_speed = planned_speed;
            if let Some(ahead_v) =
                self.find_vehicle_ahead(&vehicles[i], &vehicles, i)
            {
                let min_safe_dist = SAFE_DISTANCE + VEHICLE_MAX as i32;
                let distance = vehicles[i].get_distance_to_vehicle(ahead_v);

                if distance < min_safe_dist {
                    // Adopt the speed of the vehicle ahead, or our planned speed,
                    // whichever is slower.
                    final_speed = ahead_v.current_velocity.min(planned_speed);
                }
            }

            vehicles[i].current_velocity = final_speed;
        }
    }

    /// Helper to get path info.
    /// *** This is where we ONLY define logic for '2' and '8' ***
    fn get_path_info(&self, direction: Direction, route: Route) -> PathInfo {
        match (direction, route) {
            // --- Northbound-Straight (Key '2') ---
            (Direction::North, Route::Straight) => {
                // Path: (4,5), (4,4), (4,3), (4,2), (4,1), (4,0)
                // Collision: (4,4)
                // Ticks from entry (4,5) to (4,4) = 1 tick
                PathInfo {
                    collision_points: vec![( (4, 4), 1 )],
                }
            }
            // --- Eastbound-Straight (Key '8') ---
            (Direction::East, Route::Straight) => {
                // Path: (0,4), (1,4), (2,4), (3,4), (4,4), (5,4)
                // Collision: (4,4)
                // Ticks from entry (0,4) to (4,4) = 4 ticks
                PathInfo {
                    collision_points: vec![( (4, 4), 4 )],
                }
            }

            // --- All other paths ---
            // For now, they have no collision points.
            _ => PathInfo {
                collision_points: Vec::new(),
            },
        }
    }

    /// Finds the vehicle (if any) directly in front of 'vehicle' in the same lane.
    /// (Copied from your original file)
    fn find_vehicle_ahead<'a>(
        &self,
        vehicle: &Vehicle,
        all_vehicles: &'a [Vehicle],
        index: usize,
    ) -> Option<&'a Vehicle> {
        let mut closest_vehicle: Option<&Vehicle> = None;
        let mut min_distance = i32::MAX;

        for (i, other_v) in all_vehicles.iter().enumerate() {
            if i == index {
                continue;
            }

            if other_v.original_direction() == vehicle.original_direction()
                && other_v.route() == vehicle.route()
            {
                let distance = vehicle.get_distance_to_vehicle(other_v);
                if distance > 0 && distance < min_distance {
                    min_distance = distance;
                    closest_vehicle = Some(other_v);
                }
            }
        }
        closest_vehicle
    }

    /// Helper to get tile (col, row) from pixel (x, y)
    /// (Not used in this logic, but good to keep for future debugging)
    #[allow(dead_code)]
    fn get_tile_from_pos(&self, pos: Point) -> Tile {
        let lane_width = LANE_WIDTH as i32;
        let col = (pos.x - INTERSECTION_START) / lane_width;
        let row = (pos.y - INTERSECTION_START) / lane_width;
        (col.max(0).min(5), row.max(0).min(5)) // Clamp to 6x6 grid
    }
}