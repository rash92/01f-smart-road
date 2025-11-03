use sdl2::image::LoadTexture;
use sdl2::render::TextureCreator;
use sdl2::video::WindowContext;

/// Holds all loaded game assets (textures, fonts)
pub struct GameAssets<'a> {
    pub texture_car: sdl2::render::Texture<'a>,
    pub texture_road: sdl2::render::Texture<'a>,
    pub font: sdl2::ttf::Font<'a, 'static>,
}

impl<'a> GameAssets<'a> {
    /// Load all game assets
    pub fn load(
        texture_creator: &'a TextureCreator<WindowContext>,
        ttf_context: &'a sdl2::ttf::Sdl2TtfContext,
    ) -> Result<Self, String> {
        let texture_car = texture_creator.load_texture("assets/coffin_set.png")?;
        let texture_road = texture_creator.load_texture("assets/background.png")?;
        let font = ttf_context.load_font("./assets/Goudy-Old-Style Bold.ttf", 16)?;

        Ok(GameAssets {
            texture_car,
            texture_road,
            font,
        })
    }
}