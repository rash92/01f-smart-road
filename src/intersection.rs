use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::intersection;
use crate::road::Road;

// --- GEOMETRY CONSTANTS (Defined locally for consistency) ---
const INTERSECTION_START: i32 = 300;
const INTERSECTION_END: i32 = 600;
const ROAD_WIDTH: u32 = 300;
const STOP_LINE_THICKNESS: u32 = 5;
const LINE_STOP_OFFSET: i32 = 45;

#[allow(dead_code)]
pub struct Intersection {
    pub road_ns: Road, // vertical road
    pub road_ew: Road, // horizontal road
}

impl Intersection {
    pub fn new(road_ns: Road, road_ew: Road) -> Self {
        Intersection { road_ns, road_ew }
    }
    pub fn draw(&self, canvas: &mut Canvas<Window>) {
        let crossing_color = Color::RGB(200, 200, 200);
        let square_color = Color::RGB(65, 65, 65);

        canvas.set_draw_color(square_color);

        // 1. Draw the intersection square (Pavement)
        let square = Rect::new(
            INTERSECTION_START,
            INTERSECTION_START,
            ROAD_WIDTH,
            ROAD_WIDTH,
        );
        let _ = canvas.fill_rect(square);

        canvas.set_draw_color(crossing_color);
        let lane_half_width = (ROAD_WIDTH / 2) as u32;

        // 2. Draw Stop Lines (Drawn ON TOP of the gray square, at the pavement boundary)

        // --- Vertical Road Stop Lines (North/South traffic) ---

        // Southbound Stop Line (Approaches Y=300 from North, covers X=300 to X=450 - AV lanes)
        // Line is at Y=300, 5px thick.
        let stop_line_s = Rect::new(
            INTERSECTION_START,
            INTERSECTION_START - LINE_STOP_OFFSET,
            lane_half_width,
            STOP_LINE_THICKNESS,
        );
        let _ = canvas.fill_rect(stop_line_s);

        // Northbound Stop Line (Approaches Y=600 from South, covers X=450 to X=600 - AV lanes)
        // Line is drawn at Y=600, 5px thick (at Y=595 to be drawn *before* the 600 line).
        let stop_line_n = Rect::new(
            INTERSECTION_START + lane_half_width as i32,
            INTERSECTION_END - STOP_LINE_THICKNESS as i32 + LINE_STOP_OFFSET,
            lane_half_width,
            STOP_LINE_THICKNESS,
        );
        let _ = canvas.fill_rect(stop_line_n);

        // --- Horizontal Road Stop Lines (East/West traffic) ---

        // Eastbound Stop Line (Approaches X=300 from West, covers Y=450 to Y=600 - AV lanes)
        // Line is drawn at X=300, 5px thick.
        let stop_line_e = Rect::new(
            INTERSECTION_START - LINE_STOP_OFFSET,
            INTERSECTION_END - lane_half_width as i32,
            STOP_LINE_THICKNESS,
            lane_half_width,
        );
        let _ = canvas.fill_rect(stop_line_e);

        // Westbound Stop Line (Approaches X=600 from East, covers Y=300 to Y=450 - AV lanes)
        // Line is drawn at X=600, 5px thick (at X=595 to be drawn *before* the 600 line).
        let stop_line_w = Rect::new(
            INTERSECTION_END - STOP_LINE_THICKNESS as i32 + LINE_STOP_OFFSET,
            INTERSECTION_START,
            STOP_LINE_THICKNESS,
            lane_half_width,
        );
        let _ = canvas.fill_rect(stop_line_w);

        // 3. Draw Crosswalk stripes (Your custom, wider crosswalks)
        for i in (300..600).step_by(20) {
            let _ = canvas.fill_rect(Rect::new(i, 270, 15, 30)); // North crosswalk (Y=270 to 300)
            let _ = canvas.fill_rect(Rect::new(i, 600, 15, 30)); // South crosswalk (Y=600 to 630)
            let _ = canvas.fill_rect(Rect::new(270, i, 30, 15)); // West crosswalk (X=270 to 300)
            let _ = canvas.fill_rect(Rect::new(600, i, 30, 15)); // East crosswalk (X=600 to 630)
        }
    }
}
