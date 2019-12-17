
static mut cursor_position: mint::Point2<f32> = mint::Point2 {x: WINDOW_X / 2.0, y: WINDOW_Y / 2.0};

static CURSOR_SIZE_MAX: i8 = 5;
// static mut integer_cursor_size: i8 = 10;
static mut integer_cursor_size: i8 = CURSOR_SIZE_MAX;
static mut cursor_visible:bool = false;
static mut cursor_unit_scale_size:f32 = 0.0;
static mut cursor_window_size:f32 = 0.0;

fn update_cursor(ctx: &mut Context)
{
    let mouse_position = ggez::input::mouse::position(ctx);
    unsafe
    {
        cursor_position = mint::Point2 {x: mouse_position.x, y: mouse_position.y};

        // let mut rate = 0.0005 / 2.0;
        // let mut rate = 0.0001 / 2.0;
        let mut rate = 0.13;
        let dt = timer::delta(ctx).as_millis() as f32 * 0.001;

        let mut desired_cursor_size = 0.007 * (integer_cursor_size as f32); // integer_cursor_size => set by user from inp
        if !cursor_visible { desired_cursor_size = 0.0; }

        if desired_cursor_size < cursor_unit_scale_size
        {
            rate *= 1.4;
            if desired_cursor_size == 0.0 { rate *= 2.0; }
        }
        cursor_unit_scale_size = move_toward(cursor_unit_scale_size, desired_cursor_size, dt * rate);
        
        cursor_window_size = WINDOW_Y * cursor_unit_scale_size;
    }
}

fn draw_cursor(ctx: &mut Context)
{
    unsafe
    {
        if cursor_window_size == 0.0 { return; }
        // if !cursor_visible { return };
        // 20.0
        // WINDOW_Y * 0.05
        let cursor = draw::load_circle(ctx, cursor_position.x, cursor_position.y, cursor_window_size, 1.0, 1.0, 1.0, 1.0);
        graphics::draw(ctx, &cursor, graphics::DrawParam::new());
    }
}
