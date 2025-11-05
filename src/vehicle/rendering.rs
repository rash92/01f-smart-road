use crate::vehicle_backup::{Direction, Vehicle};
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;

impl Vehicle {
    /// Draw the vehicle on the canvas
    pub fn draw(&self, canvas: &mut Canvas<Window>, texture: &Texture) {
        let sprite_rect = match self.direction {
            Direction::North => Rect::new(0, 0, 64, 64),
            Direction::South => Rect::new(128, 0, 64, 64),
            Direction::East => Rect::new(64, 0, 64, 64),
            Direction::West => Rect::new(192, 0, 64, 64),
        };
        let _ = canvas.copy(
            texture,
            Some(sprite_rect),
            Some(Rect::new(self.x, self.y, self.w, self.h)),
        );
    }

    /// Get the rectangle bounds of the vehicle (for collision detection)
    pub fn get_rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.w, self.h)
    }
}
