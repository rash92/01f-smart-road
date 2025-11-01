pub const SCREEN_WIDTH: u32 = 900;
pub const SCREEN_HEIGHT: u32 = 900;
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
pub const SAFE_DISTANCE: i32 = 120; // Minimum safe distance between vehicles

// todo: if not use delete
/* pub const GRID_SIZE: i32 = 50; // 900px / 18 = 50px
pub const COLLISION_ZONE_START_GRID: i32 = 7; // 7 * 50 = 350px
pub const COLLISION_ZONE_END_GRID: i32 = 10;   // 10 * 50 = 500px (ends at 550px)

pub const COLLISION_ZONE_START_PX: i32 = COLLISION_ZONE_START_GRID * GRID_SIZE; // 350
pub const COLLISION_ZONE_END_PX: i32 = (COLLISION_ZONE_END_GRID + 1) * GRID_SIZE; // 550

pub const DEFAULT_VEHICLE_SPEED: i32 = 7; // From VelocityTier::Fast*/

pub const MIN_VELOCITY: i32 = 0; // for stop
pub const TRAFFIC_DENSITY_THRESHOLD: usize = 5;

pub const CLOSE_CALL_THRESHOLD: i32 = 60; // pixels
