// src/main.rs
mod intersection;
mod road;
mod vehicle;

use rand::Rng;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use intersection::Intersection;
use road::Road;
use vehicle::{Direction, Vehicle, VelocityTier};

// --- GEOMETRY CONSTANTS (180px wide road for 3 lanes per direction) ---
const SCREEN_WIDTH: u32 = 900;
const ROAD_WIDTH: u32 = 300;
const ROAD_START_X: i32 = (SCREEN_WIDTH as i32 - ROAD_WIDTH as i32) / 2; // X=300
const SAFE_DISTANCE: i32 = 50; // Minimum safe distance between vehicles

// --- MAIN ---

fn main() -> Result<(), String> {
    // Initialize SDL2 context and video subsystem
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    // Create window and canvas
    let window = video_subsystem
        .window("AVs Simulation", SCREEN_WIDTH, SCREEN_WIDTH)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window
        .into_canvas()
        .present_vsync()
        .build()
        .map_err(|e| e.to_string())?;

    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();
    canvas.present();

    // Instantiate our modular components
    // Dimensions adjusted for 300px road width (300 to 600)
    let road_ns = Road::new_vertical(ROAD_START_X, 0, ROAD_WIDTH, SCREEN_WIDTH);
    let road_ew = Road::new_horizontal(0, ROAD_START_X, SCREEN_WIDTH, ROAD_WIDTH);
    let intersection = Intersection::new(road_ns, road_ew);

    let mut vehicles = Vec::new();

    // Track the last spawn time (using Instant now)
    let mut last_spawn = HashMap::new();

    // Stats and Control variables
    let mut max_velocity_achieved = 0;
    let mut min_velocity_achieved = VelocityTier::Fast as i32 + 1;
    let mut max_clearance_time = Duration::ZERO;
    let mut min_clearance_time = Duration::from_secs(999);
    let mut vehicles_cleared_count = 0;
    let close_calls_count = 0;
    let mut auto_spawn = false;

    let mut rng = rand::rng();
    let mut event_pump = sdl_context.event_pump()?;
    let mut paused = false;

    // Time tracking
    let mut last_instant = Instant::now();
    let mut fps_smoothed: f32 = 60.0;
    let mut last_auto_spawn = Instant::now();

    'running: loop {
        let current_instant = Instant::now();
        // Time difference is now calculated for physics update
        let dt = current_instant.duration_since(last_instant);
        last_instant = current_instant;

        // Input handling
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => {
                    let direction = match keycode {
                        Keycode::Up => Some(Direction::North),
                        Keycode::Down => Some(Direction::South),
                        Keycode::Left => Some(Direction::West),
                        Keycode::Right => Some(Direction::East),
                        Keycode::R => {
                            auto_spawn = !auto_spawn;
                            None
                        } // Toggle auto-spawn
                        Keycode::Space => {
                            paused = !paused;
                            None
                        } // Toggle pause
                        Keycode::Escape => break 'running, // Exit and show stats
                        _ => None,
                    };

                    // If a valid direction key was pressed, try to spawn a vehicle
                    if let Some(dir) = direction {
                        if is_safe_to_spawn(&vehicles, dir, &last_spawn, current_instant) {
                            vehicles.push(Vehicle::new(dir));
                            last_spawn.insert(dir, current_instant);
                        }
                    }
                }
                _ => {}
            }
        }

        // Auto-Spawn Logic (using 'R' key)
        if auto_spawn
            && current_instant.duration_since(last_auto_spawn) > Duration::from_millis(500)
        {
            let random_dir = match rng.random_range(0..4) {
                0 => Direction::North,
                1 => Direction::South,
                2 => Direction::East,
                3 => Direction::West,
                _ => unreachable!(),
            };
            if is_safe_to_spawn(&vehicles, random_dir, &last_spawn, current_instant) {
                vehicles.push(Vehicle::new(random_dir));
                last_spawn.insert(random_dir, current_instant);
            }
            last_auto_spawn = current_instant;
        }

        // logic update
        if !paused {
            // STEP 1: Apply physics movement and update stats
            // NOTE: Without the SIM manager, vehicles move at their default speed (FAST)
            for vehicle in vehicles.iter_mut() {
                // Vehicle movement is now based on its current velocity and time delta (dt)
                vehicle.update(dt);

                let speed = vehicle.current_velocity as i32;
                max_velocity_achieved = max_velocity_achieved.max(speed);
                min_velocity_achieved = min_velocity_achieved.min(speed);
            }

            // STEP 2: Cleanup and Stat Collection
            vehicles.retain(|v| {
                if is_on_screen(v) {
                    true
                } else {
                    // Collect exit statistics before removal
                    vehicles_cleared_count += 1;
                    let clearance_time = v.time_in_system;

                    if min_clearance_time.as_secs() == 999 {
                        min_clearance_time = clearance_time;
                    } else {
                        min_clearance_time = min_clearance_time.min(clearance_time);
                    }
                    max_clearance_time = max_clearance_time.max(clearance_time);

                    false
                }
            });
        }

        // Drawing
        // Update FPS estimate
        let inst_fps = 1.0 / dt.as_secs_f32();
        fps_smoothed = fps_smoothed * 0.92 + inst_fps * 0.08;

        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
        road_ns.draw(&mut canvas);
        road_ew.draw(&mut canvas);
        intersection.draw(&mut canvas);

        // Draw vehicles only
        for vehicle in &vehicles {
            vehicle.draw(&mut canvas);
        }

        // HUD: top-left panel with FPS and counts (bars)
        canvas.set_draw_color(Color::RGB(20, 20, 20));
        let _ = canvas.fill_rect(sdl2::rect::Rect::new(8, 8, 280, 72));

        // FPS Bar (Yellow)
        let fps_cap = 120.0;
        let fps_w = ((fps_smoothed.min(fps_cap) / fps_cap) * 200.0) as u32;
        canvas.set_draw_color(Color::RGB(220, 200, 40));
        let _ = canvas.fill_rect(sdl2::rect::Rect::new(18, 18, fps_w.min(250), 14));

        canvas.present();

        // Frame Rate Capping (Attempting to maintain 60FPS)
        let frame_time = current_instant.elapsed();
        if frame_time < Duration::from_millis(1000 / 60) {
            std::thread::sleep(Duration::from_millis(1000 / 60) - frame_time);
        }
    }

    // --- Simulation Exit: Display Statistics ---
    let stats_window = display_statistics(
        vehicles_cleared_count,
        max_velocity_achieved,
        min_velocity_achieved,
        max_clearance_time,
        min_clearance_time,
        close_calls_count,
    );
    // Print the summary statistics to the console/window
    println!("{}", stats_window);

    Ok(())
}

fn display_statistics(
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

// --- HELPER FUNCTIONS ---

/// Checks for required time gap between spawns in the same lane direction.
fn is_safe_to_spawn(
    _vehicles: &[Vehicle],
    direction: Direction,
    last_spawn: &HashMap<Direction, Instant>,
    last_frame_time: Instant,
) -> bool {
    // 400ms buffer between spawns to prevent instantaneous stacking
    const MIN_SPAWN_INTERVAL: Duration = Duration::from_millis(400);

    if let Some(last_time) = last_spawn.get(&direction) {
        if last_frame_time.duration_since(*last_time) < MIN_SPAWN_INTERVAL {
            return false;
        }
    }
    true
}

/// Function to check if a vehicle is still on screen
fn is_on_screen(vehicle: &Vehicle) -> bool {
    let rect = vehicle.rect();
    // Allow vehicle to fully leave the screen
    match vehicle.direction() {
        Direction::North => rect.y() > -50,
        Direction::South => rect.y() < 850,
        Direction::East => rect.x() < 850,
        Direction::West => rect.x() > -50,
    }
}
