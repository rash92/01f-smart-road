use crate::constants::INTERSECTION_START;
use crate::vehicle::VelocityTier;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::Duration;

pub fn display_statistics(
    max_vehicles: usize,
    max_vel: i32,
    min_vel: i32,
    max_time: Duration,
    min_time: Duration,
    close_calls: i32,
) -> String {
    format!(
        "--- Simulation Statistics ---\n\
        Max number of vehicles cleared: {}\n\
        Max velocity achieved: {} px/frame\n\
        Min velocity achieved: {} px/frame\n\
        Max time to clear intersection: {:.2}s\n\
        Min time to clear intersection: {:.2}s\n\
        Close calls (Safety distance violation): {}\n\
        -----------------------------",
        max_vehicles,
        max_vel,
        if min_vel > VelocityTier::Fast as i32 {
            0
        } else {
            min_vel
        },
        max_time.as_secs_f32(),
        if min_time.as_secs() == 999 {
            0.0
        } else {
            min_time.as_secs_f32()
        },
        close_calls
    )
}

/// Display statistics overlay on the simulation window
pub fn display_stats_overlay(
    canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
    texture_creator: &sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    event_pump: &mut sdl2::EventPump,
    vehicles_cleared: usize,
    max_vel: i32,
    min_vel: i32,
    max_time: Duration,
    min_time: Duration,
    close_calls: i32,
) -> Result<(), String> {
    // Load fonts for different sizes (using regular weight for better readability)
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let title_font = ttf_context.load_font("./assets/Roboto-Regular.ttf", 24)?;
    let stats_font = ttf_context.load_font("./assets/Roboto-Regular.ttf", 18)?;
    let instruction_font = ttf_context.load_font("./assets/Roboto-Regular.ttf", 14)?;

    // Create overlay to match intersection square dimensions (300x300, from 300 to 600)
    let overlay_width = 300;
    let _overlay_height = 300;
    let overlay_x = INTERSECTION_START; // 300
    let overlay_y = INTERSECTION_START; // 300

    // Format the stats text
    // let min_vel_display = if min_vel > VelocityTier::Fast as i32 { 0 } else { min_vel };
    let min_vel_display = if min_vel == i32::MAX { 0 } else { min_vel };
    let min_time_display = if min_time.as_secs() == 999 {
        0.0
    } else {
        min_time.as_secs_f32()
    };

    let stats_lines: Vec<(String, u8)> = vec![
        ("SIMULATION STATISTICS".to_string(), 0), // 0 = title
        ("".to_string(), 0),
        (format!("Vehicles Cleared: {}", vehicles_cleared), 1), // 1 = stats
        (format!("Max Velocity: {} px/frame", max_vel), 1),
        (format!("Min Velocity: {} px/frame", min_vel_display), 1),
        (format!("Max Clear Time: {:.2}s", max_time.as_secs_f32()), 1),
        (format!("Min Clear Time: {:.2}s", min_time_display), 1),
        (format!("Close Calls: {}", close_calls), 1),
        ("".to_string(), 0),
        ("Press ESC or Q to quit".to_string(), 2), // 2 = instruction
    ];

    // Render loop for stats overlay
    'stats_display: loop {
        // Handle events
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                }
                | Event::KeyDown {
                    keycode: Some(Keycode::Q),
                    ..
                } => break 'stats_display,
                _ => {}
            }
        }

        // No background - text will be directly on the intersection
        // (Removed dark overlay and gold borders for transparent effect)

        // Render each line of text (adjusted spacing for 300x300 square)
        let mut y_offset = overlay_y + 20;
        for (i, (line, line_type)) in stats_lines.iter().enumerate() {
            if !line.is_empty() {
                let (color, current_font) = match line_type {
                    0 => (Color::RGB(255, 200, 0), &title_font), // Gold for title
                    2 => (Color::RGB(180, 180, 180), &instruction_font), // Gray for instruction
                    _ => (Color::RGB(255, 255, 255), &stats_font), // White for stats
                };

                // Create surface with text
                let surface = current_font
                    .render(line.as_str())
                    .blended(color)
                    .map_err(|e| e.to_string())?;

                let texture = texture_creator
                    .create_texture_from_surface(&surface)
                    .map_err(|e| e.to_string())?;

                let query = texture.query();
                let text_x = overlay_x + (overlay_width - query.width as i32) / 2;
                let text_rect = Rect::new(text_x, y_offset, query.width, query.height);

                canvas.copy(&texture, None, Some(text_rect))?;
            }

            y_offset += if i == 0 {
                35
            } else if i == 1 {
                5
            } else {
                26
            };
        }

        canvas.present();
        std::thread::sleep(Duration::from_millis(16)); // ~60 FPS
    }

    Ok(())
}
