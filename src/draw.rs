use ggez::Context;
use ggez::*;

pub fn load_rectangle(ctx: &mut Context, x: f32, y: f32, w: f32, h: f32, r: f32, g: f32, b: f32, a: f32) -> ggez::graphics::Mesh
{
    // let mut rect = ggez::graphics::Rect {x: x, y: y, w: w, h: h};
    let mut rect = ggez::graphics::Rect {x: 0.0, y: 0.0, w: w, h: h};
    // rect.rotate(-1.0);
    let color = graphics::Color::new(r, g, b, a);
    let draw_mode :graphics::DrawMode = graphics::DrawMode::Fill(graphics::FillOptions::default());
    let mesh: graphics::Mesh = ggez::graphics::Mesh::new_rectangle(ctx, draw_mode, rect, color).unwrap();

    return mesh;
}

pub fn load_line(ctx: &mut Context, x_from: f32, y_from: f32, x_to: f32, y_to: f32, w: f32, r: f32, g: f32, b: f32, a: f32) -> ggez::graphics::Mesh
{
    let color = graphics::Color::new(r, g, b, a);
    // mint::Point2 {x: x, y: y};
    let points = [mint::Point2 {x: x_from, y: y_from}, mint::Point2 {x: x_to, y: y_to}];
    let mesh: graphics::Mesh = ggez::graphics::Mesh::new_line(ctx, &points, w, color).unwrap();

    return mesh;
}

pub fn load_line_v2(ctx: &mut Context, from: mint::Point2<f32>, to: mint::Point2<f32>, w: f32, arr_color: [f32; 4]) -> ggez::graphics::Mesh
{
    let color = graphics::Color::new(arr_color[0], arr_color[1], arr_color[2], arr_color[3]);
    let points = [from, to];
    let mesh: graphics::Mesh = ggez::graphics::Mesh::new_line(ctx, &points, w, color).unwrap();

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

pub fn load_circle(ctx: &mut Context, x: f32, y: f32, radius: f32, r: f32, g: f32, b: f32, a: f32) -> ggez::graphics::Mesh
{
    let color = graphics::Color::new(r, g, b, a);
    let point = mint::Point2 {x: x, y: y};
    let draw_mode :graphics::DrawMode = graphics::DrawMode::Fill(graphics::FillOptions::default());
    let mesh = ggez::graphics::Mesh::new_circle(ctx, draw_mode, point, radius, 0.2, color).unwrap(); // 0.2 = tolerance sets the no of triangles, get proper value
    return mesh;
}
