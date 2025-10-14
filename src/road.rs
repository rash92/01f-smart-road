use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

// --- GEOMETRY CONSTANTS ---
const ROAD_WIDTH: u32 = 300; // Updated to match main.rs
const LANE_WIDTH: u32 = 50; // Updated: 300 / 6 lanes = 50
const DASH_LEN: u32 = 15;
const GAP_LEN: u32 = 15;
const LINE_THICKNESS: u32 = 2; // Thickness of the lane divider lines
const DOUBLE_LINE_GAP: i32 = 2; // Gap between the two yellow lines
const YELLOW: Color = Color::RGB(255, 255, 0); // Yellow color for the centerline

// --- INTERSECTION BOUNDS (derived from main.rs: 900x900 screen, 300px road) ---
const INTERSECTION_START: i32 = 300;
const INTERSECTION_END: i32 = 600;
const SCREEN_SIZE: i32 = 900;
// Offset to ensure lines stop before the stop line area (e.g., 15 pixels before 300/600)
const LINE_STOP_OFFSET: i32 = 45; // <-- Updated to 45

#[derive(Clone, Copy)]
pub struct Road {
    rect: Rect,
    color: Color,
    vertical: bool,
}

impl Road {
    pub fn new_vertical(x: i32, y: i32, w: u32, h: u32) -> Self {
        Road {
            rect: Rect::new(x, y, w, h),
            color: Color::RGB(50, 50, 50),
            vertical: true,
        }
    }
    pub fn new_horizontal(x: i32, y: i32, w: u32, h: u32) -> Self {
        Road {
            rect: Rect::new(x, y, w, h),
            color: Color::RGB(50, 50, 50),
            vertical: false,
        }
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) {
        // 1. Draw the dark grey pavement
        canvas.set_draw_color(self.color);
        let _ = canvas.fill_rect(self.rect);

        // 2. Iterate and draw lane markings
        for i in 1..6 {
            // i=1 to 5
            let offset = (i * LANE_WIDTH) as i32;
            let is_centerline = i == 3; // Centerline is the 3rd divider (at 150 pixels)
            let line_half_thickness = (LINE_THICKNESS as i32) / 2;

            // --- Define Segment Boundaries (Skipping Intersection) ---
            if self.vertical {
                // Vertical road: lines run North-South (adjust X)
                let segments = [
                    (self.rect.y(), INTERSECTION_START - LINE_STOP_OFFSET), // Top segment (North Arm)
                    (
                        INTERSECTION_END + LINE_STOP_OFFSET,
                        self.rect.y() + self.rect.height() as i32,
                    ), // Bottom segment (South Arm)
                ];

                for (y_start_boundary, y_end_boundary) in segments.iter().cloned() {
                    let segment_height = (y_end_boundary - y_start_boundary) as u32;

                    if is_centerline {
                        // --- DOUBLE YELLOW CENTERLINE ---
                        canvas.set_draw_color(YELLOW);

                        // Center point X: X_start + 150 (half road width)
                        let center_x = self.rect.x() + (ROAD_WIDTH as i32 / 2);

                        // Line 1 (Left of center)
                        let line1_x = center_x - LINE_THICKNESS as i32 - (DOUBLE_LINE_GAP / 2);
                        let line1 =
                            Rect::new(line1_x, y_start_boundary, LINE_THICKNESS, segment_height);
                        let _ = canvas.fill_rect(line1);

                        // Line 2 (Right of center)
                        let line2_x = center_x + (DOUBLE_LINE_GAP / 2);
                        let line2 =
                            Rect::new(line2_x, y_start_boundary, LINE_THICKNESS, segment_height);
                        let _ = canvas.fill_rect(line2);

                        canvas.set_draw_color(Color::RGB(220, 220, 220)); // Restore white for dashed lines
                    } else {
                        // Internal lane dividers (dashed white lines)
                        canvas.set_draw_color(Color::RGB(220, 220, 220));
                        let line_x = self.rect.x() + offset - line_half_thickness;
                        let step = (DASH_LEN + GAP_LEN) as usize;
                        let y_end_boundary_inclusive = y_end_boundary + 1;

                        for y_start in (y_start_boundary..y_end_boundary_inclusive).step_by(step) {
                            let dash_y_end = y_start + DASH_LEN as i32;
                            if dash_y_end <= y_end_boundary {
                                let dash = Rect::new(line_x, y_start, LINE_THICKNESS, DASH_LEN);
                                let _ = canvas.fill_rect(dash);
                            }
                        }
                    }
                }
            } else {
                // Horizontal road: lines run East-West (adjust Y)
                let segments = [
                    (self.rect.x(), INTERSECTION_START - LINE_STOP_OFFSET), // Left segment (West Arm)
                    (
                        INTERSECTION_END + LINE_STOP_OFFSET,
                        self.rect.x() + self.rect.width() as i32,
                    ), // Right segment (East Arm)
                ];

                for (x_start_boundary, x_end_boundary) in segments.iter().cloned() {
                    let segment_width = (x_end_boundary - x_start_boundary) as u32;

                    if is_centerline {
                        // --- DOUBLE YELLOW CENTERLINE ---
                        canvas.set_draw_color(YELLOW);

                        // Center point Y: Y_start + 150 (half road width)
                        let center_y = self.rect.y() + (ROAD_WIDTH as i32 / 2);

                        // Line 1 (Above center)
                        let line1_y = center_y - LINE_THICKNESS as i32 - (DOUBLE_LINE_GAP / 2);
                        let line1 =
                            Rect::new(x_start_boundary, line1_y, segment_width, LINE_THICKNESS);
                        let _ = canvas.fill_rect(line1);

                        // Line 2 (Below center)
                        let line2_y = center_y + (DOUBLE_LINE_GAP / 2);
                        let line2 =
                            Rect::new(x_start_boundary, line2_y, segment_width, LINE_THICKNESS);
                        let _ = canvas.fill_rect(line2);

                        canvas.set_draw_color(Color::RGB(220, 220, 220)); // Restore white for dashed lines
                    } else {
                        // Internal lane dividers (dashed white lines)
                        canvas.set_draw_color(Color::RGB(220, 220, 220));
                        let line_y = self.rect.y() + offset - line_half_thickness;
                        let step = (DASH_LEN + GAP_LEN) as usize;
                        let x_end_boundary_inclusive = x_end_boundary + 1;

                        for x_start in (x_start_boundary..x_end_boundary_inclusive).step_by(step) {
                            let dash_x_end = x_start + DASH_LEN as i32;
                            if dash_x_end <= x_end_boundary {
                                let dash = Rect::new(x_start, line_y, DASH_LEN, LINE_THICKNESS);
                                let _ = canvas.fill_rect(dash);
                            }
                        }
                    }
                }
            }
        }
    }
}
