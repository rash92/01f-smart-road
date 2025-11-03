mod constants;
mod core;
mod vehicle;
mod rendering;
mod input;
mod stats;
mod smart_intersection;

// TEMPORARY: Keep old vehicle code accessible during migration
#[path = "vehicle.rs.backup"]
mod vehicle_backup;

use sdl2::image::{self, InitFlag, LoadTexture};
use sdl2::pixels::Color;
use std::time::{Duration, Instant};

use constants::*;
use core::GameState;
use input::InputHandler;
use rendering::Renderer;
use stats::{display_statistics, display_stats_overlay};
// Keep the rest of main.rs the same

fn main() -> Result<(), String> {
    // Initialize SDL2
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let _image_context = image::init(InitFlag::PNG);

    // Initialize TTF
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    let font = ttf_context.load_font("./assets/Goudy-Old-Style Bold.ttf", 16)?;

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

    // Load textures
    let texture_creator = canvas.texture_creator();
    let texture_car = texture_creator.load_texture("assets/coffin_set.png")?;
    let texture_road = texture_creator.load_texture("assets/background.png")?;

    // ========================================
    // PHASE 3 CHANGE: All state in one place!
    // ========================================
    let mut game_state = GameState::new();
    let mut input_handler = InputHandler::new();
    let mut renderer = Renderer::new();
    
    const MAX_SPAWN_QUEUE: u32 = 1;
    
    let mut event_pump = sdl_context.event_pump()?;
    let mut last_instant = Instant::now();
    let mut fps_smoothed: f32 = 60.0;

    'running: loop {
        let current_instant = Instant::now();
        let dt = current_instant.duration_since(last_instant);
        last_instant = current_instant;

        // Input handling
        for event in event_pump.poll_iter() {
            if let Some(action) = input_handler.handle_event(&event) {
                match action {
                    input::InputAction::Exit => break 'running,
                    
                    input::InputAction::SpawnVehicle(dir, route) => {
                        game_state.queue_spawn(dir, route, MAX_SPAWN_QUEUE);
                    }
                    
                    input::InputAction::ToggleAutoSpawn => {
                        game_state.auto_spawn = !game_state.auto_spawn;
                    }
                    
                    input::InputAction::TogglePause => {
                        game_state.paused = !game_state.paused;
                    }
                    
                    input::InputAction::None => {}
                }
            }
        }

        // Auto-spawn logic
        game_state.handle_auto_spawn(current_instant, &mut input_handler, MAX_SPAWN_QUEUE);

        // Logic update
        if !game_state.paused {
            game_state.process_spawn_queue(current_instant);
            game_state.update_vehicles(dt);
            game_state.cleanup_vehicles();
        }

        // Rendering
        let inst_fps = 1.0 / dt.as_secs_f32();
        fps_smoothed = fps_smoothed * 0.92 + inst_fps * 0.08;

        renderer.render_frame(
            &mut canvas,
            &texture_creator,
            &font,
            &texture_road,
            &texture_car,
            &game_state.vehicles,
            fps_smoothed,
            game_state.total_queued(),
            game_state.vehicles_cleared_count,
            game_state.auto_spawn,
            game_state.paused,
            current_instant,
        )?;

        // Frame rate capping
        let frame_time = current_instant.elapsed();
        if frame_time < Duration::from_millis(1000 / 60) {
            std::thread::sleep(Duration::from_millis(1000 / 60) - frame_time);
        }

        game_state.increment_frame();
    }

    // Display stats
    display_stats_overlay(
        &mut canvas,
        &texture_creator,
        &mut event_pump,
        game_state.vehicles_cleared_count,
        game_state.max_velocity_achieved,
        game_state.min_velocity_achieved,
        game_state.max_clearance_time,
        game_state.min_clearance_time,
        game_state.total_close_calls,
    )?;

    let stats_window = display_statistics(
        game_state.vehicles_cleared_count,
        game_state.max_velocity_achieved,
        game_state.min_velocity_achieved,
        game_state.max_clearance_time,
        game_state.min_clearance_time,
        game_state.total_close_calls,
    );
    println!("{}", stats_window);

    Ok(())
}