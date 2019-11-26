use ggez::Context;
use ggez::*;

pub fn load_rectangle(ctx: &mut Context) -> ggez::graphics::Mesh
{
    let rect = ggez::graphics::Rect {x: 0.0, y: 0.0, w: 50.0, h: 50.0};
    let color = graphics::Color::new(0.0, 0.0, 0.0, 1.0);
    let draw_mode :graphics::DrawMode = graphics::DrawMode::Fill(graphics::FillOptions::default());
    let mesh: graphics::Mesh = ggez::graphics::Mesh::new_rectangle(ctx, draw_mode, rect, color).unwrap();

    return mesh;
}

pub fn load_font(ctx: &mut Context, font_filename: &str) -> ggez::graphics::Font
{
    let mut font = ggez::graphics::Font::default();
    if !font_filename.is_empty()
    {
        let result = ggez::graphics::Font::new(ctx, format!("/{}", font_filename));
        if result.is_err()
        {
            return font;
        }

        font = ggez::graphics::Font::new(ctx, format!("/{}", font_filename)).unwrap();
    }

    return font;
}

pub fn load_image(ctx: &mut Context, image_filename: &str) -> Result<ggez::graphics::Image, String>
{
    let mut image : ggez::graphics::Image;
    if !image_filename.is_empty()
    {
        let result = ggez::graphics::Image::new(ctx, format!("/{}", image_filename));
        if result.is_err()
        {
            return Err("Failed to load image".to_string());
        }

        image = ggez::graphics::Image::new(ctx, format!("/{}", image_filename)).unwrap();
        return Ok(image);
    }
    else
    {
        return Err("image_name is empty".to_string());
    }
}
