/// Configuration for the simulation
#[derive(Debug, Clone)]
pub struct SimulationConfig {
    // Screen settings
    pub screen_width: u32,
    pub screen_height: u32,
    
    // Intersection settings
    pub intersection_start: i32,
    pub intersection_end: i32,
    pub center_x: i32,
    pub center_y: i32,
    pub center_lane_offset: i32,
    
    // Road settings
    pub lane_width: u32,
    pub road_start_x: i32,
    pub road_end_x: i32,
    pub road_start_y: i32,
    pub road_end_y: i32,
    
    // Vehicle settings
    pub vehicle_min: u32,
    pub vehicle_max: u32,
    pub safe_distance: i32,
    
    // Spawn settings
    pub max_spawn_queue: u32,
    pub spawn_cooldown_ms: u64,
    pub auto_spawn_interval_ms: u64,
}

impl SimulationConfig {
    /// Create a new configuration with default values
    pub fn default() -> Self {
        let screen_width = 800;
        let screen_height = 800;
        let intersection_start = 300;
        let intersection_end = 600;
        
        SimulationConfig {
            screen_width,
            screen_height,
            intersection_start,
            intersection_end,
            center_x: 450,
            center_y: 450,
            center_lane_offset: 50,
            lane_width: 50,
            road_start_x: 300,
            road_end_x: 600,
            road_start_y: 300,
            road_end_y: 600,
            vehicle_min: 50,
            vehicle_max: 50,
            safe_distance: 10,
            max_spawn_queue: 1,
            spawn_cooldown_ms: 500,
            auto_spawn_interval_ms: 500,
        }
    }
    
    /// Builder pattern - set screen dimensions
    pub fn with_screen_size(mut self, width: u32, height: u32) -> Self {
        self.screen_width = width;
        self.screen_height = height;
        self
    }
    
    /// Builder pattern - set intersection size
    pub fn with_intersection(mut self, start: i32, end: i32) -> Self {
        self.intersection_start = start;
        self.intersection_end = end;
        // Recalculate center
        self.center_x = (start + end) / 2;
        self.center_y = (start + end) / 2;
        self
    }
    
    /// Builder pattern - set vehicle size
    pub fn with_vehicle_size(mut self, min: u32, max: u32) -> Self {
        self.vehicle_min = min;
        self.vehicle_max = max;
        self
    }
    
    /// Builder pattern - set safety distance
    pub fn with_safe_distance(mut self, distance: i32) -> Self {
        self.safe_distance = distance;
        self
    }
    
    /// Builder pattern - set spawn settings
    pub fn with_spawn_settings(mut self, max_queue: u32, cooldown_ms: u64, auto_interval_ms: u64) -> Self {
        self.max_spawn_queue = max_queue;
        self.spawn_cooldown_ms = cooldown_ms;
        self.auto_spawn_interval_ms = auto_interval_ms;
        self
    }
}

// Convenience constants that match the old system
impl SimulationConfig {
    pub fn screen_bottom_y(&self) -> i32 {
        self.screen_height as i32
    }
    
    pub fn screen_right_x(&self) -> i32 {
        self.screen_width as i32
    }
}