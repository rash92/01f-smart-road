pub const SCREEN_WIDTH: u32 = 900;
pub const SCREEN_RIGHT_X: i32 = 900;
pub const SCREEN_BOTTOM_Y: i32 = 900;

pub const INTERSECTION_START: i32 = 300;
pub const INTERSECTION_END: i32 = 600;
pub const ROAD_START_X: i32 = INTERSECTION_START;
pub const ROAD_END_X: i32 = INTERSECTION_END;
pub const ROAD_START_Y: i32 = INTERSECTION_START;
pub const ROAD_END_Y: i32 = INTERSECTION_END;

// Lane geometry
pub const LANE_WIDTH: u32 = 50; // 300 / 6 lanes = 50
pub const CENTER_X: i32 = (INTERSECTION_START + INTERSECTION_END) / 2; // 450
pub const CENTER_Y: i32 = (INTERSECTION_START + INTERSECTION_END) / 2; // 450
pub const CENTER_LANE_OFFSET: i32 = (LANE_WIDTH / 2) as i32; // 25 (Half lane width, center point of vehicle front)
pub const VEHICLE_MIN: u32 = 50;
pub const VEHICLE_MAX: u32 = 50;

// Physics
pub const PIXELS_PER_VELOCITY_UNIT: f32 = 60.0;
pub const SAFE_DISTANCE: i32 = 30; // Minimum safe distance between vehicles
