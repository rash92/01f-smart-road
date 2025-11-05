use crate::vehicle::{Direction, Route, Vehicle, VelocityTier};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

/// Holds all simulation state
pub struct GameState {
    // Vehicle management
    pub vehicles: Vec<Vehicle>,
    pub spawn_queues: HashMap<(Direction, Route), u32>,
    pub last_spawn: HashMap<(Direction, Route), Instant>,

    // Control flags
    pub paused: bool,
    pub auto_spawn: bool,
    pub last_auto_spawn: Instant,

    // Frame tracking
    pub frame_counter: u64,

    // Statistics
    pub max_velocity_achieved: i32,
    pub min_velocity_achieved: i32,
    pub max_clearance_time: Duration,
    pub min_clearance_time: Duration,
    pub vehicles_cleared_count: usize,

    // Crash tracking
    pub total_crashes: u32,
    pub total_close_calls: u32,
    pub recorded_crashes: HashSet<(u32, u32)>,
}

impl GameState {
    /// Create a new game state with default values
    pub fn new() -> Self {
        GameState {
            vehicles: Vec::new(),
            spawn_queues: HashMap::new(),
            last_spawn: HashMap::new(),

            paused: false,
            auto_spawn: false,
            last_auto_spawn: Instant::now(),

            frame_counter: 0,

            max_velocity_achieved: 0,
            min_velocity_achieved: VelocityTier::Fast as i32 + 1,
            max_clearance_time: Duration::ZERO,
            min_clearance_time: Duration::from_secs(999),
            vehicles_cleared_count: 0,

            total_crashes: 0,
            total_close_calls: 0,
            recorded_crashes: HashSet::new(),
        }
    }

    /// Get total number of queued spawn requests
    pub fn total_queued(&self) -> u32 {
        self.spawn_queues.values().sum()
    }

    /// Increment frame counter
    pub fn increment_frame(&mut self) {
        self.frame_counter += 1;
    }

    /// Queue a vehicle spawn request
    pub fn queue_spawn(&mut self, dir: Direction, route: Route, max_queue: u32) {
        if self.total_queued() < max_queue {
            let queue_count = self.spawn_queues.entry((dir, route)).or_insert(0);
            *queue_count += 1;
        }
    }

    /// Process spawn queue - returns true if a vehicle was spawned
    pub fn process_spawn_queue(
        &mut self,
        current_instant: Instant,
        spawn_cooldown: Duration,
    ) -> bool {
        if self.frame_counter % 2 != 0 {
            return false; // Only process every other frame
        }

        let keys_to_process: Vec<_> = self.spawn_queues.keys().cloned().collect();

        for key in keys_to_process {
            if let Some(count) = self.spawn_queues.get_mut(&key) {
                if *count > 0 {
                    let (dir, route) = key;

                    if Vehicle::can_spawn(
                        &self.vehicles,
                        dir,
                        route,
                        current_instant,
                        self.last_spawn.get(&key).copied(),
                        spawn_cooldown,
                    ) {
                        let speed = match route {
                            Route::Left => VelocityTier::Slow,
                            Route::Straight => VelocityTier::Medium,
                            Route::Right => VelocityTier::Fast,
                        };
                        let vehicle = Vehicle::new(dir, route, speed as i32);
                        self.vehicles.push(vehicle);

                        self.last_spawn.insert(key, current_instant);
                        *count -= 1;

                        self.spawn_queues.retain(|_, count| *count > 0);
                        return true; // Spawned a vehicle
                    }
                }
            }
        }

        self.spawn_queues.retain(|_, count| *count > 0);
        false // No vehicle spawned
    }

    /// Update all vehicles and collect statistics
    pub fn update_vehicles(&mut self, dt: Duration) {
        let all_vehicles = self.vehicles.clone();

        // Collect crash results first to avoid borrow issues
        let mut crashes_to_record = Vec::new();
        // Collect close call pairs this frame to dedupe and print once
        let mut close_calls_this_frame: Vec<(u32, u32)> = Vec::new();

        for vehicle in self.vehicles.iter_mut() {
            let (crash_result, close_result) =
                vehicle.update(all_vehicles.clone(), dt, &mut self.total_close_calls);

            if let Some((id_a, id_b)) = crash_result {
                crashes_to_record.push((id_a, id_b));
            }

            if let Some((a, b)) = close_result {
                close_calls_this_frame.push((a, b));
            }

            // Update velocity stats inline
            let speed = vehicle.current_velocity as i32;
            self.max_velocity_achieved = self.max_velocity_achieved.max(speed);
            self.min_velocity_achieved = self.min_velocity_achieved.min(speed);
            if vehicle.waiting {
                self.min_velocity_achieved = 0;
            }
        }

        // Now record crashes
        for (id_a, id_b) in crashes_to_record {
            let crash_key = if id_a < id_b {
                (id_a, id_b)
            } else {
                (id_b, id_a)
            };

            if self.recorded_crashes.insert(crash_key) {
                self.total_crashes += 1;
                println!(
                    "🚨 NEW CRASH RECORDED! Total Crashes: {}",
                    self.total_crashes
                );
            }
        }

        // Dedupe and print close calls once per frame
        use std::collections::HashSet as HS;
        let mut seen: HS<(u32, u32)> = HS::new();
        for (a, b) in close_calls_this_frame.into_iter() {
            let key = if a < b { (a, b) } else { (b, a) };
            if seen.insert(key) {
                println!(
                    "🛑 CLOSE CALL detected between {:?}. Total Close Calls: {}",
                    key, self.total_close_calls
                );
            }
        }
    }

    /// Clean up off-screen vehicles and collect stats
    pub fn cleanup_vehicles(&mut self) {
        // Collect clearance times first
        let mut clearance_times = Vec::new();

        self.vehicles.retain(|v| {
            if v.is_on_screen() {
                true
            } else {
                clearance_times.push(v.time_in_system);
                false
            }
        });

        // Now update stats
        for clearance_time in clearance_times {
            self.vehicles_cleared_count += 1;

            if self.min_clearance_time.as_secs() == 999 {
                self.min_clearance_time = clearance_time;
            } else {
                self.min_clearance_time = self.min_clearance_time.min(clearance_time);
            }
            self.max_clearance_time = self.max_clearance_time.max(clearance_time);
        }
    }

    /// Handle auto-spawn logic
    pub fn handle_auto_spawn(
        &mut self,
        current_instant: Instant,
        input_handler: &mut crate::input::InputHandler,
        max_queue: u32,
        auto_spawn_interval: Duration,
    ) {
        if self.auto_spawn
            && current_instant.duration_since(self.last_auto_spawn) > auto_spawn_interval
        {
            self.last_auto_spawn = current_instant;

            if self.total_queued() < max_queue {
                let dir = input_handler.gen_random_direction();
                let route = input_handler.gen_random_route();
                self.queue_spawn(dir, route, max_queue);
            }
        }
    }
}
