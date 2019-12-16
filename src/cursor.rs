
static mut cursor_position: mint::Point2<f32> = mint::Point2 {x: WINDOW_X / 2.0, y: WINDOW_Y / 2.0};

static CURSOR_SIZE_MAX: i8 = 5;
static mut integer_cursor_size: i8 = 10;
static mut cursor_visible:bool = false;

fn update_cursor(ctx: &mut Context)
{
    let mouse_position = ggez::input::mouse::position(ctx);
    unsafe {
        cursor_position = mint::Point2 {x: mouse_position.x, y: mouse_position.y};
    }
}

fn draw_cursor(ctx: &mut Context)
{
    unsafe {
        if !cursor_visible { return };
        // 20.0
        // WINDOW_Y * 0.05
        let cursor = draw::load_circle(ctx, cursor_position.x, cursor_position.y, WINDOW_Y * 0.007 * (integer_cursor_size as f32), 1.0, 1.0, 1.0, 1.0);
        graphics::draw(ctx, &cursor, graphics::DrawParam::new());
    }
}
