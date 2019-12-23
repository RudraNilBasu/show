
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

            let direction_to_point_at_vector: Point2<f32> = Point2 {x: point_of_interest_unit_scale.x - cursor_position.x, y: point_of_interest_unit_scale.y - cursor_position.y };
            c_rotation = (direction_to_point_at_vector.y).atan2(direction_to_point_at_vector.x);
            draw_rotated_arrow_cursor(ctx, arrow_image.unwrap());
        }
    }
}

fn draw_rotated_arrow_cursor(ctx: &mut Context, arrow_image: graphics::Image)
{
    unsafe {
        // configs
        let fraction_from_x = 1.0;
        let fraction_from_y = 0.5;
        // let angle = c_rotation;
        // TODO: Figure out if rust's atan2 returns degree or radians
        let angle = rad_to_deg(c_rotation);

        let x = cursor_position.x - (arrow_image.width() as f32 * 0.1 * fraction_from_x);
        let y = cursor_position.y - (arrow_image.height() as f32 * 0.1 * fraction_from_y);

        let rotate_about_relative = mint::Point2 {x: (arrow_image.width() as f32 * 0.1) * fraction_from_x, y: (arrow_image.height() as f32 * 0.1) * fraction_from_y};
        let rotate_about_absolute = mint::Point2 {x: x + rotate_about_relative.x, y: y + rotate_about_relative.y};

        let color = graphics::Color::new(1.0, 1.0, 1.0, 1.0);
        let drawmode = graphics::DrawMode::Fill(graphics::FillOptions::default());

        // let diff_top_left_rotated = rotate_point(mint::Point2{x: x + (width / 2.0), y: y + (width / 2.0)}, mint::Point2{x: 0.0, y: 0.0}, deg_to_rad(0.0));
        // let diff_top_left_rotated = mint::Point2{x: rotate_about_absolute.x - rotate_about_relative.x, y: rotate_about_absolute.y - rotate_about_relative.y};
        // let diff_top_left_rotated = Point2{
            // x: cursor_position.x - (arrow_image.width() as f32 * 0.1 * fraction_from_x),
            // y: cursor_position.y - (arrow_image.height() as f32 * 0.1 * fraction_from_y)
        // };
        let diff_top_left_rotated = mint::Point2{
            x: (rotate_about_absolute.x - (arrow_image.width() as f32 * fraction_from_x)) * (angle * -1.0).cos(),
            y: (rotate_about_absolute.y - (arrow_image.height() as f32 * fraction_from_y)) * (angle * -1.0).sin()
        };

        // debug_draw_circle(ctx, rotate_about_absolute, 10.0, graphics::Color::new(0.0, 0.0, 0.0, 1.0));

        let d_width = arrow_image.width() as f32 * 1.0;
        let d_height = arrow_image.height() as f32 * 1.0;

        // TODO: multiply by fraction_from_x and fraction_from_y
        let cursor_pos_minus_width: mint::Point2<f32> = mint::Point2 { x: rotate_about_absolute.x - (deg_to_rad(angle).cos() * d_width), y: rotate_about_absolute.y - (deg_to_rad(angle).sin() * d_width) };
        let cursor_pos_minus_width_and_height: mint::Point2<f32> = mint::Point2 { x: cursor_pos_minus_width.x - (deg_to_rad(angle + 90.0).cos() * d_height * 0.5), y: cursor_pos_minus_width.y - (deg_to_rad(angle + 90.0).sin() * d_height * 0.5) };

        // debug_draw_circle(ctx, cursor_pos_minus_width, 10.0, graphics::Color::new(1.0, 0.0, 0.0, 1.0));
        // debug_draw_circle(ctx, cursor_pos_minus_width_and_height, 5.0, graphics::Color::new(1.0, 1.0, 0.0, 1.0));

        graphics::draw(
            ctx, &arrow_image,
            graphics::DrawParam::new().rotation(deg_to_rad(angle)).dest(cursor_pos_minus_width_and_height)
        );
    }
}
