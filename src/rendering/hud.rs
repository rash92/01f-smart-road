use sdl2::pixels::Color;
use sdl2::render::{Canvas, TextureCreator};
use sdl2::video::{Window, WindowContext};
use std::time::{Duration, Instant};

/// Manages the HUD overlay (FPS bar, stats text)
pub struct HudRenderer {
    last_text_update: Instant,
    stats_texture: Option<sdl2::render::Texture<'static>>,
}

impl HudRenderer {
    pub fn new() -> Self {
        HudRenderer {
            last_text_update: Instant::now(),
            stats_texture: None,
        }
    }

    /// Render the HUD overlay
    pub fn render(
        &mut self,
        canvas: &mut Canvas<Window>,
        texture_creator: &TextureCreator<WindowContext>,
        font: &sdl2::ttf::Font,
        fps: f32,
        vehicle_count: usize,
        queued_count: u32,
        cleared_count: usize,
        auto_spawn: bool,
        paused: bool,
        current_instant: Instant,
    ) -> Result<(), String> {
        // Draw semi-transparent background panel
        canvas.set_draw_color(Color::RGBA(20, 20, 20, 31));
        canvas.set_blend_mode(sdl2::render::BlendMode::Blend);
        let _ = canvas.fill_rect(sdl2::rect::Rect::new(8, 8, 280, 140));

        // FPS Bar (Yellow)
        let fps_cap = 120.0;
        let fps_w = ((fps.min(fps_cap) / fps_cap) * 200.0) as u32;
        canvas.set_draw_color(Color::RGB(220, 200, 40));
        let _ = canvas.fill_rect(sdl2::rect::Rect::new(18, 18, fps_w.min(250), 14));

        // Update stats text every 500ms
        if current_instant.duration_since(self.last_text_update) > Duration::from_millis(500) {
            let stats_text = format!(
                "FPS: {:.1}\nVehicles: {}\nQueued: {}\nCleared: {}\nAuto-Spawn: {}\nStatus: {}",
                fps,
                vehicle_count,
                queued_count,
                cleared_count,
                if auto_spawn { "ON" } else { "OFF" },
                if paused { "PAUSED" } else { "RUNNING" }
            );

            let surface = font
                .render(&stats_text)
                .blended_wrapped(Color::RGB(220, 220, 220), 280)
                .map_err(|e| e.to_string())?;

            // This is a workaround for lifetime issues - we'll fix it properly later
            self.stats_texture = Some(unsafe {
                std::mem::transmute(
                    texture_creator
                        .create_texture_from_surface(&surface)
                        .map_err(|e| e.to_string())?,
                )
            });
            
            self.last_text_update = current_instant;
        }

        // Draw stats text
        if let Some(texture) = &self.stats_texture {
            let query = texture.query();
            let target = sdl2::rect::Rect::new(18, 38, query.width, query.height);
            canvas.copy(texture, None, Some(target))?;
        }

        Ok(())
    }
}