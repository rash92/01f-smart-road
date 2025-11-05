mod constants;
mod smart_intersection;
mod stats;
mod vehicle;

use sdl2::event::Event;
use sdl2::image::{self, InitFlag, LoadTexture};
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::collections::HashMap;
use std::collections::HashSet;
use std::time::{Duration, Instant};

use constants::*;
use stats::{display_statistics, display_stats_overlay};
use vehicle::{Direction, Route, Vehicle, VelocityTier};

fn main() -> Result<(), String> {
    let mut rng = rand::rng(); // Changed this from rand::rng()

    // Initialize SDL2 context and video subsystem
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    // Initialize TTF
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let font = ttf_context.load_font("./assets/Goudy-Old-Style Bold.ttf", 16)?;

    //Initialize images
    let _image_context = image::init(InitFlag::PNG);

    let mut frame_counter: u64 = 0; // ADD frame counter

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
    let mut spawn_queues: HashMap<(Direction, Route), u32> = HashMap::new();
    const MAX_SPAWN_QUEUE: u32 = 1;

    // Stats and Control variables
    let mut max_velocity_achieved = 0;
    let mut min_velocity_achieved = VelocityTier::Fast as i32 + 1;
    let mut max_clearance_time = Duration::ZERO;
    let mut min_clearance_time = Duration::from_secs(999);
    let mut vehicles_cleared_count = 0;

    // --- CRASH/CLOSE CALL TRACKING ---
    let mut total_crashes: u32 = 0;
    let mut total_close_calls: u32 = 0; // Simple frame-by-frame counter for *any* violation
    let mut recorded_crashes: HashSet<(u32, u32)> = HashSet::new();
    let mut total_dangers: u32 = 0; // real close calls
    let mut recorded_dangers: HashSet<(u32, u32)> = HashSet::new();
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
                    // We now check for a specific spawn request (key), not just a direction
                    let mut spawn_request: Option<(Direction, Route)> = None;

                    match keycode {
                        // --- Arrow keys (random route from a direction) ---
                        Keycode::Up => {
                            spawn_request =
                                Some((Direction::North, Vehicle::gen_random_route(&mut rng)));
                        }
                        Keycode::Down => {
                            spawn_request =
                                Some((Direction::South, Vehicle::gen_random_route(&mut rng)));
                        }
                        Keycode::Right => {
                            spawn_request =
                                Some((Direction::East, Vehicle::gen_random_route(&mut rng)));
                        }
                        Keycode::Left => {
                            spawn_request =
                                Some((Direction::West, Vehicle::gen_random_route(&mut rng)));
                        }

                        // --- Specific lane keys (1-3: Northbound) ---
                        Keycode::Num1 => {
                            spawn_request = Some((Direction::North, Route::Left));
                        }
                        Keycode::Num2 => {
                            spawn_request = Some((Direction::North, Route::Straight));
                        }
                        Keycode::Num3 => {
                            spawn_request = Some((Direction::North, Route::Right));
                        }

                        // --- Specific lane keys (4-6: Southbound) ---
                        Keycode::Num4 => {
                            spawn_request = Some((Direction::South, Route::Left));
                        }
                        Keycode::Num5 => {
                            spawn_request = Some((Direction::South, Route::Straight));
                        }
                        Keycode::Num6 => {
                            spawn_request = Some((Direction::South, Route::Right));
                        }

                        // --- Specific lane keys (7-9: Eastbound) ---
                        Keycode::Num7 => {
                            spawn_request = Some((Direction::East, Route::Left));
                        }
                        Keycode::Num8 => {
                            spawn_request = Some((Direction::East, Route::Straight));
                        }
                        Keycode::Num9 => {
                            spawn_request = Some((Direction::East, Route::Right));
                        }

                        // --- Specific lane keys (0, -, =: Westbound) ---
                        Keycode::Num0 => {
                            spawn_request = Some((Direction::West, Route::Left));
                        }
                        Keycode::Minus => {
                            spawn_request = Some((Direction::West, Route::Straight));
                        }
                        Keycode::Equals => {
                            spawn_request = Some((Direction::West, Route::Right));
                        }

                        // --- Other control keys ---
                        Keycode::R => {
                            auto_spawn = !auto_spawn;
                        }
                        Keycode::Space => {
                            paused = !paused;
                        }
                        Keycode::Escape => break 'running, // Exit and show stats
                        _ => {}
                    };

                    // If a valid spawn request was made, try to queue it
                    if let Some(key) = spawn_request {
                        let total_queued: u32 = spawn_queues.values().sum();

                        if total_queued < MAX_SPAWN_QUEUE {
                            // Add to spawn queue for this specific lane/route
                            let queue_count = spawn_queues.entry(key).or_insert(0);
                            *queue_count += 1;
                        }
                        // else: Total queue is full, key press is ignored
                    }
                }
                _ => {}
            }
        }

        // Auto-Spawn Logic (using 'R' key)
        if auto_spawn
            && current_instant.duration_since(last_auto_spawn) > Duration::from_millis(500)
        {
            last_auto_spawn = current_instant; // Reset timer regardless of queue state

            // ADD: Check total queue size BEFORE attempting to add
            let total_queued: u32 = spawn_queues.values().sum();

            if total_queued < MAX_SPAWN_QUEUE {
                // 1. Pick random direction
                let dir = Vehicle::gen_random_direction(&mut rng);
                let route = Vehicle::gen_random_route(&mut rng);

                // 2. Add to spawn queue for this specific lane/route
                let queue_count = spawn_queues.entry((dir, route)).or_insert(0);
                *queue_count += 1;
                // Note: Individual lane check removed, total cap is sufficient
                // if *queue_count < MAX_SPAWN_QUEUE {
                //     *queue_count += 1;
                // }
            }
            // else: Total queue is full, auto-spawn attempt ignored for this cycle
        }

        // logic update
        if !paused {
            // *** SPAWN QUEUE PROCESSING ***
            // Check if it's a spawn tick (every 25 frames)
            if frame_counter % 2 == 0 {
                // Iterate over *a copy* of keys to avoid borrowing issues while modifying the map
                let keys_to_process: Vec<_> = spawn_queues.keys().cloned().collect();

                for key in keys_to_process {
                    if let Some(count) = spawn_queues.get_mut(&key) {
                        if *count > 0 {
                            let (dir, route) = key;

                            // Check if we can spawn (only distance check now)
                            if Vehicle::can_spawn(
                                &vehicles,
                                dir,
                                route,
                                current_instant, // Pass instant, though can_spawn might not use it
                                last_spawn.get(&key).copied(), // Pass last_spawn, though can_spawn might not use it
                            ) {
                                // If yes, spawn ONE vehicle
                                // let speed = Vehicle::gen_random_velocity(&mut rng);
                                let speed = match route {
                                    Route::Left => VelocityTier::Slow,
                                    Route::Straight => VelocityTier::Medium,
                                    Route::Right => VelocityTier::Fast,
                                };
                                let vehicle = Vehicle::new(dir, route, speed as i32);
                                vehicles.push(vehicle);

                                // Update the last_spawn time for this specific lane/route combo
                                // (Still useful for tracking, even if not used in can_spawn)
                                last_spawn.insert(key, current_instant);

                                // Decrement the queue count
                                *count -= 1;

                                // *** Ensure only ONE spawn per tick ***
                                break; // Exit the loop after spawning one vehicle
                            }
                            // If can_spawn is false, we just wait. The vehicle stays in the queue.
                        }
                    }
                }
                // Clean up empty queue entries (optional, but good practice)
                spawn_queues.retain(|_, count| *count > 0);
            }

            // STEP 1: Apply physics movement and update stats
            // NOTE: Without the SIM manager, vehicles move at their default speed
            let all_vehicles = vehicles.clone();
            for vehicle in vehicles.iter_mut() {
                // Vehicle movement is now based on its current velocity
                let (crash_result, danger_result) =
                    vehicle.update(all_vehicles.clone(), dt, &mut total_close_calls);

                // calculate crash count
                if let Some((id_a, id_b)) = crash_result {
                    // 1. Normalize the pair
                    let crash_key = if id_a < id_b {
                        (id_a, id_b)
                    } else {
                        (id_b, id_a)
                    };

                    // 2. Use the central set to count uniquely
                    // The .insert() method returns true if the key was NOT already present.
                    if recorded_crashes.insert(crash_key) {
                        total_crashes += 1;
                        println!("🚨 NEW CRASH RECORDED! Total Crashes: {}", total_crashes);
                    }
                }

                // calculate uniq close call count
                if let Some((id_a, id_b)) = danger_result {
                    // 1. Normalize the pair
                    let close_key = if id_a < id_b {
                        (id_a, id_b)
                    } else {
                        (id_b, id_a)
                    };

                    if recorded_dangers.insert(close_key) {
                        total_dangers += 1;
                        println!("🚨 NEW DANGER RECORDED! Total DANGERS: {}", total_dangers);
                    }
                }

                let speed = vehicle.current_velocity as i32;
                max_velocity_achieved = max_velocity_achieved.max(speed);
                min_velocity_achieved = min_velocity_achieved.min(speed);
                if vehicle.waiting {
                    min_velocity_achieved = 0;
                }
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
            let total_queued: u32 = spawn_queues.values().sum();

            let stats_text = format!(
                "FPS: {:.1}\nVehicles: {}\nQueued: {}\nCleared: {}\nAuto-Spawn: {}\nStatus: {}",
                fps_smoothed,
                vehicles.len(),
                total_queued,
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

        frame_counter += 1; // INCREMENT frame counter at the end of the loop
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
        total_dangers,
    )?;

    // Also print to console
    let stats_window = display_statistics(
        vehicles_cleared_count,
        max_velocity_achieved,
        min_velocity_achieved,
        max_clearance_time,
        min_clearance_time,
        total_dangers,
    );
    println!("{}", stats_window);

    Ok(())
}
