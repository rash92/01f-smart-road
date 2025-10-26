mod constants;
mod stats;
mod vehicle;
mod smart_intersection;

use sdl2::event::Event;
use sdl2::image::{self, InitFlag, LoadTexture};
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use constants::*;
use stats::{display_statistics, display_stats_overlay};
use vehicle::{Direction, Route, Vehicle, VelocityTier};
use smart_intersection::SmartIntersectionManager;

// TODO: Collision Avoidance(smart_intersection.rs), Animation impliment
fn main() -> Result<(), String> {
    let mut rng = rand::rng();

    // Initialize SDL2 context and video subsystem
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    // Initialize TTF
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let font = ttf_context.load_font("./assets/Goudy-Old-Style Bold.ttf", 16)?;

    //Initialize images
    let _image_context = image::init(InitFlag::PNG);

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

    let texture_creator = canvas.texture_creator();
    let texture_car = texture_creator.load_texture("assets/coffin_set.png")?;
    let texture_road = texture_creator.load_texture("assets/background.png")?;

    let mut vehicles = Vec::new();
    let mut sim = SmartIntersectionManager::new();

    // Stats and Control variables
    let mut max_velocity_achieved = 0;
    let mut min_velocity_achieved = VelocityTier::Fast as i32 + 1;
    let mut max_clearance_time = Duration::ZERO;
    let mut min_clearance_time = Duration::from_secs(999);
    let mut vehicles_cleared_count = 0;

    // TODO: close_calls_count Not Calculated yet: This variable is initialized to 0 but is never incremented. The SIM algorithm must detect and count safety distance violations to fulfill the statistics requirement.
    let close_calls_count = 0;
    let mut auto_spawn = false;

    let mut event_pump = sdl_context.event_pump()?;
    let mut paused = false;

    // Time tracking
    // Track the last spawn time (using Instant now), store each instant inside their key(dir, route)
    let mut last_spawn: HashMap<(Direction, Route), Instant> = HashMap::new();
    let mut last_instant = Instant::now();
    let mut fps_smoothed: f32 = 60.0;
    let mut last_auto_spawn = Instant::now();

    let mut last_text_update = Instant::now();
    let mut stats_texture: Option<sdl2::render::Texture> = None;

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

                    // If a valid direction key was pressed, try to spawn a vehicle (only when not paused)
                    if !paused {
                        if let Some(dir) = direction {
                            let route = Vehicle::gen_random_route(&mut rng);

                            if Vehicle::can_spawn(
                                &vehicles,
                                dir,
                                route,
                                current_instant,
                                last_spawn.get(&(dir, route)).copied(),
                            ) {
                                // --- NEW SIM LOGIC ---
                                // 1. Create a "ghost" car to test with
                                let ghost = Vehicle::new(dir, route, VelocityTier::Fast as i32);

                                // 2. Ask the SIM for a safe cruising speed
                                if let Some(safe_speed) = sim.find_safe_spawn_speed(&ghost, &vehicles) {
                                    // 3. Spawn the *real* vehicle with that safe speed
                                    let vehicle = Vehicle::new(dir, route, safe_speed);
                                    vehicles.push(vehicle);
                                    last_spawn.insert((dir, route), current_instant);
                                }
                                // else: No safe speed found, so we don't spawn a car.
                            }
                        }
                    }
                },
                _ => {}
            }
        }

        // --- AUTO-SPAWN LOGIC (MODIFIED) ---
        if !paused
            && auto_spawn
            && current_instant.duration_since(last_auto_spawn) > Duration::from_millis(500)
        {
            let dir = Vehicle::gen_random_direction(&mut rng);
            let route = Vehicle::gen_random_route(&mut rng);

            if Vehicle::can_spawn(
                &vehicles,
                dir,
                route,
                current_instant,
                last_spawn.get(&(dir, route)).copied(),
            ) {
                // --- NEW SIM LOGIC ---
                let ghost = Vehicle::new(dir, route, VelocityTier::Fast as i32);
                if let Some(safe_speed) = sim.find_safe_spawn_speed(&ghost, &vehicles) {
                    let vehicle = Vehicle::new(dir, route, safe_speed);
                    vehicles.push(vehicle);
                    last_spawn.insert((dir, route), current_instant);
                    last_auto_spawn = current_instant;
                }
                // else: No safe speed, don't spawn, but *do* update timer
                // to prevent a rapid-fire spawn check loop.
                last_auto_spawn = current_instant;
            }
        }


        // --- LOGIC UPDATE (SIMPLIFIED) ---
        if !paused {

            // 1. Determine target speeds (ONLY for same-lane safety)
            let mut target_speeds: Vec<(u32, i32)> = Vec::new();
            for vehicle in &vehicles {
                // This function now ONLY handles tailgating.
                let target_speed = sim.update_vehicle_speed(vehicle, &vehicles);
                target_speeds.push((vehicle.id, target_speed));
            }

            let all_vehicles = vehicles.clone();
            // 2. Apply target speeds and update physics
            for vehicle in vehicles.iter_mut() {
                if let Some((_, speed)) = target_speeds.iter().find(|(id, _)| *id == vehicle.id) {
                    vehicle.current_velocity = *speed;
                }

                vehicle.update(dt);
                // TEMP: janky check to see if collision detection working, should likely not be cloning this much and do it with references instead.
                if !vehicle.is_safe_to_move(all_vehicles.clone(), dt, 4){
                    vehicle.current_velocity = VelocityTier::Slow as i32;
                };
                // println!("{:?}",vehicle.get_trajectory(vehicle.current_velocity, dt));
                let speed = vehicle.current_velocity as i32;
                max_velocity_achieved = max_velocity_achieved.max(speed);
                min_velocity_achieved = min_velocity_achieved.min(speed);
            }

            // STEP 2: Cleanup and Stat Collection
            vehicles.retain(|v| {
                if v.is_on_screen() {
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
        let _ = canvas.copy(&texture_road, None, None);

        // Draw vehicles only
        for vehicle in &vehicles {
            vehicle.draw(&mut canvas, &texture_car);
        }

        // HUD: top-left panel with FPS and counts (bars)
        canvas.set_draw_color(Color::RGBA(20, 20, 20, 31));
        canvas.set_blend_mode(sdl2::render::BlendMode::Blend);
        let _ = canvas.fill_rect(sdl2::rect::Rect::new(8, 8, 280, 140));

        // FPS Bar (Yellow)
        let fps_cap = 120.0;
        let fps_w = ((fps_smoothed.min(fps_cap) / fps_cap) * 200.0) as u32;
        canvas.set_draw_color(Color::RGB(220, 200, 40));
        let _ = canvas.fill_rect(sdl2::rect::Rect::new(18, 18, fps_w.min(250), 14));

        // === Stats Text Rendering (update every 500ms) ===
        if current_instant.duration_since(last_text_update) > Duration::from_millis(500) {
            let stats_text = format!(
                "FPS: {:.1}\nVehicles: {}\nCleared: {}\nAuto-Spawn: {}\nStatus: {}",
                fps_smoothed,
                vehicles.len(),
                vehicles_cleared_count,
                if auto_spawn { "ON" } else { "OFF" },
                if paused { "PAUSED" } else { "RUNNING" }
            );

            let surface = font
                .render(&stats_text)
                .blended_wrapped(Color::RGB(220, 220, 220), 280)
                .map_err(|e| e.to_string())?;

            // use the same texture_creator every frame
            stats_texture = Some(
                texture_creator
                    .create_texture_from_surface(&surface)
                    .map_err(|e| e.to_string())?,
            );
            last_text_update = current_instant;
        }

        if let Some(texture) = &stats_texture {
            let query = texture.query();
            let target = sdl2::rect::Rect::new(18, 38, query.width, query.height);
            canvas.copy(texture, None, Some(target))?;
        }
        canvas.present();

        // Frame Rate Capping (Attempting to maintain 60FPS)
        let frame_time = current_instant.elapsed();
        if frame_time < Duration::from_millis(1000 / 60) {
            std::thread::sleep(Duration::from_millis(1000 / 60) - frame_time);
        }
    }

    // --- Simulation Exit: Display Statistics Overlay ---
    display_stats_overlay(
        &mut canvas,
        &texture_creator,
        &mut event_pump,
        vehicles_cleared_count,
        max_velocity_achieved,
        min_velocity_achieved,
        max_clearance_time,
        min_clearance_time,
        close_calls_count,
    )?;

    // Also print to console
    let stats_window = display_statistics(
        vehicles_cleared_count,
        max_velocity_achieved,
        min_velocity_achieved,
        max_clearance_time,
        min_clearance_time,
        close_calls_count,
    );
    println!("{}", stats_window);

    Ok(())
}
