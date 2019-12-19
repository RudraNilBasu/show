

static mut cursor_position: mint::Point2<f32> = mint::Point2 {x: WINDOW_X / 2.0, y: WINDOW_Y / 2.0};

static CURSOR_SIZE_MAX: i8 = 5;
// static mut integer_cursor_size: i8 = 10;
static mut integer_cursor_size: i8 = CURSOR_SIZE_MAX;
static mut cursor_visible:bool = false;
static mut cursor_unit_scale_size:f32 = 0.0;
static mut cursor_window_size:f32 = 0.0;
static mut cursor_type:Cursor_Type = Cursor_Type::DOT;
static mut point_of_interest_unit_scale: Point2<f32> = Point2 {x: 0.5, y: 0.5 };

static mut c_rotation:f32 = 0.0;

#[derive(PartialEq)]
enum Cursor_Type {
    DOT,
    ARROW
}

fn set_cursor_type(_cursor_type: Cursor_Type)
{
    unsafe
    {
        cursor_type = _cursor_type;
    }
}

fn set_point_of_interest(ctx: &mut Context)
{
    let mouse_position = ggez::input::mouse::position(ctx);
    unsafe
    {
        point_of_interest_unit_scale.x = mouse_position.x;
        point_of_interest_unit_scale.y = mouse_position.y;
    }
}

fn update_cursor(ctx: &mut Context)
{
    ggez::input::mouse::set_cursor_hidden(ctx, true);

    let mouse_position = ggez::input::mouse::position(ctx);
    unsafe
    {
        cursor_position = mint::Point2 {x: mouse_position.x, y: mouse_position.y};

        // let mut rate = 0.0005 / 2.0;
        // let mut rate = 0.0001 / 2.0;
        let mut rate = 0.13;
        let dt = timer::delta(ctx).as_millis() as f32 * 0.001;

        // delta_pos = point_of_interest_unit_scale - target_unit_scale
        // theta = atan2(delta_pos.y, delta_pos.x);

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
        if cursor_type == Cursor_Type::DOT
        {
            let cursor = draw::load_circle(ctx, cursor_position.x, cursor_position.y, cursor_window_size, 1.0, 1.0, 1.0, 1.0);
            graphics::draw(ctx, &cursor, graphics::DrawParam::new());
        }
        else
        {
            // let arrow_image = draw::load_image(ctx, "arrow_resize_2.png");
            // let arrow_image = draw::load_image(ctx, "arrow_2.png");
            let arrow_image = draw::load_image(ctx, "arrow_resize_3.png");
            if arrow_image.is_err()
            {
                logprint("draw_cursor", 1, &format!("Unable to load cursor image: {:?}", arrow_image));
                return;
            }
            // rotation
            // c_rotation = c_rotation + 0.25;
            // if c_rotation > 360.0 { c_rotation = 0.0; }

            let delta_pos: Point2<f32> = Point2 {x: cursor_position.x - point_of_interest_unit_scale.x, y: cursor_position.y - point_of_interest_unit_scale.y };
            c_rotation = (delta_pos.y).atan2(delta_pos.x);
            c_rotation += (180.0 * 0.0174533); // HACK: TODO: ROTATE ALONG THE TIP!!!

            use graphics::{DrawParam, Color};
            ggez::graphics::draw(ctx, &arrow_image.unwrap(),
                                 DrawParam::new()
                                 .dest(cgmath::Point2::new(cursor_position.x, cursor_position.y))
                                 .rotation(c_rotation) // TODO: ROTATE ALONG THE TIP!!!
                                 .scale(mint::Vector2{x: cursor_window_size * 0.1, y: cursor_window_size * 0.1})
                                 .color(Color::new(1.0, 1.0, 1.0, 1.0))
                                 , );
        }
    }
}
