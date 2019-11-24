fn load_font(ctx: &mut Context, font_filename: &str) -> ggez::graphics::Font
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

fn load_image(ctx: &mut Context, image_filename: &str) -> Result<ggez::graphics::Image, String>
{
    let mut image : ggez::graphics::Image;
    if !image_filename.is_empty()
    {
        let result = ggez::graphics::Image::new(ctx, format!("/{}", image_filename));
        if result.is_err()
        {
            logprint("load_image", 1, &format!("Failed to load image: {}", image_filename));
            return Err("Failed to load image".to_string());
        }

        image = ggez::graphics::Image::new(ctx, format!("/{}", image_filename)).unwrap();
        return Ok(image);
    }
    else
    {
        logprint("load_image", 1, &format!("Can't load image, image name is empty"));
        return Err("image_name is empty".to_string());
    }
}
