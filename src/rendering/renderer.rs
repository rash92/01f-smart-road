use crate::vehicle_backup::Vehicle;
use sdl2::pixels::Color;
use sdl2::render::Canvas;
use sdl2::video::Window;
use std::time::Instant;

use super::hud::HudRenderer;

/// Main renderer coordinating all drawing
pub struct Renderer {
    pub hud: HudRenderer,
}

impl Renderer {
    /// Create a new renderer
    pub fn new() -> Self {
        Renderer {
            hud: HudRenderer::new(),
        }
    }

    /// Render a complete frame
    pub fn render_frame(
        &mut self,
        canvas: &mut Canvas<Window>,
        texture_creator: &sdl2::render::TextureCreator<sdl2::video::WindowContext>,
        font: &sdl2::ttf::Font,
        texture_road: &sdl2::render::Texture,
        texture_car: &sdl2::render::Texture,
        vehicles: &[Vehicle],
        fps: f32,
        queued_count: u32,
        cleared_count: usize,
        auto_spawn: bool,
        paused: bool,
        current_instant: Instant,
    ) -> Result<(), String> {
        // Clear screen
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();

        // Draw road background
        let _ = canvas.copy(texture_road, None, None);

        // Draw all vehicles
        for vehicle in vehicles {
            vehicle.draw(canvas, texture_car);
        }

        // Draw HUD
        self.hud.render(
            canvas,
            texture_creator,
            font,
            fps,
            vehicles.len(),
            queued_count,
            cleared_count,
            auto_spawn,
            paused,
            current_instant,
        )?;

        // Present to screen
        canvas.present();

        Ok(())
    }
}