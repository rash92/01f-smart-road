pub const SCREEN_WIDTH: u32 = 900;
pub const ROAD_WIDTH: u32 = 300;
pub const SCREEN_RIGHT_X: i32 = 900;
pub const SCREEN_BOTTOM_Y: i32 = 900;

// Intersection geometry (300 to 600)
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
pub const VEHICLE_MIN: u32 = 20;
pub const VEHICLE_MAX: u32 = 40;

// // Drawing Constants
pub const DASH_LEN: u32 = 15;
pub const GAP_LEN: u32 = 15;
pub const LINE_THICKNESS: u32 = 2;
pub const DOUBLE_LINE_GAP: i32 = 2;
pub const STOP_LINE_THICKNESS: u32 = 5;
pub const LINE_STOP_OFFSET: i32 = 45; // Gap before stop line / intersection
pub const YELLOW: sdl2::pixels::Color = sdl2::pixels::Color::RGB(255, 255, 0);

// Physics
// TODO: not use yet
pub const SAFE_DISTANCE: i32 = 50; // Minimum safe distance between vehicles
