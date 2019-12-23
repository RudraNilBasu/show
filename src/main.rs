use ggez::*;
use cgmath;

use cgmath::Point2;
use ggez::input::keyboard::KeyCode;
use ggez::input::keyboard::KeyMods;
use ggez::input::mouse::MouseButton;

use std::time::{Duration, SystemTime};
use std::fs;
use std::cmp;
use std::env;
use std::path;
use std::num;

mod draw;

// const SHOW_PATH: &str = "data/shows/blow.show";  //"data/shows/test.show"
const SHOW_PATH: &str = "data/shows/test.show";  //"data/shows/test.show"

// TODO: @Cleanup: using modules is probably a better solution,
// but it works for now, picked it up from this answer:
// https://stackoverflow.com/a/35158265
include!("slides.rs");
include!("cursor.rs");
include!("debug.rs");

// use slides::Vec2;
// mod slides;

// static WINDOW_X :f32 = 1536.0;
// static WINDOW_Y :f32= 864.0;
static WINDOW_X :f32 = 800.0;
static WINDOW_Y :f32= 400.0;
// static WINDOW_X :f32 = 640.0;
// static WINDOW_Y :f32= 480.0;
// static WINDOW_X :f32 = 1280.0;
// static WINDOW_Y :f32 = 720.0;

static BACK_BUFFER_HEIGHT :f32 = WINDOW_Y;
static BACK_BUFFER_WIDTH :f32 = WINDOW_X;

struct State
{
    slide_index: usize,
    slideshow: SlideShow,
    dt: std::time::Duration,
    is_fullscreen: bool,
    last_load_time: std::time::SystemTime,
    asset_name_to_image: HashMap<String, ggez::graphics::Image>,
}

impl State
{
    fn new(ctx: &mut Context) -> GameResult<State>
    {
        let the_slideshow = init_slideshow();
        let mut asset_name_to_image: HashMap<String, ggez::graphics::Image> = HashMap::new();

        // TODO: Profile the time
        for (name, asset_name) in &the_slideshow.texture_name_table
        {
            let loaded_image = draw::load_image(ctx, asset_name);
            if loaded_image.is_err()
            {
                logprint("load_slide_image", 1, &format!("Cannot load image asset: {}. Err: {:?}", asset_name, loaded_image));
            }
            else
            {
                asset_name_to_image.insert(asset_name.to_string(), loaded_image.unwrap());
            }
        }

        let state = State
        {
            slide_index: 0,
            slideshow: the_slideshow,
            dt: std::time::Duration::new(0, 0),
            is_fullscreen: false,
            last_load_time: SystemTime::now(),
            asset_name_to_image: asset_name_to_image,
        };

        Ok(state)
    }
}

impl ggez::event::EventHandler for State {
    fn update(&mut self, ctx: &mut Context) -> GameResult<()> {
        // This is were a game's physics logic takes place
        // load the slideshow details here in a variable
        self.dt = timer::delta(ctx);

        update_cursor(ctx);

        // ggez::graphics::set_fullscreen(ctx, conf::FullscreenType::Windowed)?;
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult<()> {
        // NOTE: This should probably move to update()
        let mut visible_slides = Vec::new();
        for i in &self.slideshow.slides
        {
            if (i.visible)
            {
                visible_slides.push(i.clone());
            }
        }

        self.slide_index = clamp_usize(self.slide_index, 0, visible_slides.len() - 1);
        assert!((0..visible_slides.len()).contains(&self.slide_index));
        // assert!((0..self.slideshow.slides.len()).contains(&self.slide_index));
        let current_slide = &visible_slides[self.slide_index];

        ggez::graphics::clear(ctx, [current_slide.background_color[0],
                              current_slide.background_color[1], current_slide.background_color[2],
                              current_slide.background_color[3]].into());

        // TODO: Use this for text rendering:
        // https://github.com/ggez/ggez/blob/master/examples/text.rs

        // TODO: Should we draw 4 lines with border_width instead?
        // let rect = draw::load_rectangle(ctx);
        // graphics::draw(ctx, &rect, graphics::DrawParam::new());


        for slide_image in &current_slide.images {
            // @Speed: we re-lookup the asset name every time, and then do the
            // catalog lookup, we could just store the pointer
            let image_name = &slide_image.image_name;
            let image = &self.asset_name_to_image[image_name];

            let drawparams = graphics::DrawParam::new();
            let x: f32 = slide_image.position[0] * WINDOW_X * 0.01;
            let y: f32 = slide_image.position[1] * WINDOW_Y * 0.01;
            let center_x: f32 = slide_image.position[0] * WINDOW_X * 0.01;
            let center_y: f32 = slide_image.position[1] * WINDOW_Y * 0.01;
            let scale: f32 =  (WINDOW_Y * slide_image.scale * 0.01) / (image.height() as f32);
            let color: graphics::Color = graphics::Color::new(
                slide_image.scale_color[0],
                slide_image.scale_color[1],
                slide_image.scale_color[2],
                slide_image.scale_color[3],
            );

            if slide_image.border_width != 0.0
            {
                // start image_border
                let border_width = slide_image.border_width;
                let border_color = slide_image.border_color;
                let border_rotation = -1.0 * slide_image.rotation;
                // let x1 = x - border_width;
                // let y1 = y - border_width;
                // let x2 = x + border_width + (image.width() as f32 * scale);
                // let y2 = y - border_width;

                let image_width = image.width() as f32 / slide_image.scale;
                let image_height = image.height() as f32 / slide_image.scale;

                // NOTE: sqrt
                let diagonal_length = (((image_width * image_width) + (image_height * image_height)) as f64).sqrt();
                let angle_in_degree = rad_to_deg(slide_image.rotation);

                let unrotated_start_point = mint::Point2 {x: x, y: y};
                let center_point = move_point(unrotated_start_point, diagonal_length as f32 / 2.0, 45.0 - angle_in_degree);

                // let _p3 = mint::Point2 {x: x, y: y}; // WRONG
                println!("angle_in_degree: {}", angle_in_degree);
                let __p3 = move_point(center_point, diagonal_length as f32 / 2.0, -1.0 * (45.0 + 90.0));
                let _p3 = move_point(center_point, diagonal_length as f32 / 2.0, -1.0 * (45.0 + 90.0 + angle_in_degree));
                let _p0 = move_point(_p3, image_height, 90.0 - angle_in_degree);
                let _p1 = move_point(_p0, image_width, -1.0 * angle_in_degree);
                let _p2 = move_point(_p3, image_width, -1.0 *  angle_in_degree);

                debug_draw_circle(ctx, __p3, 10.0, graphics::Color::new(0.0, 0.0, 0.0, 0.5));
                debug_draw_circle(ctx, _p3, 10.0, graphics::Color::new(0.0, 0.0, 0.0, 1.0));
                debug_draw_circle(ctx, center_point, 10.0, graphics::Color::new(0.0, 0.0, 0.0, 1.0));

                draw_line_normal(ctx, _p3, _p0, border_width, border_color);
                draw_line_normal(ctx, _p0, _p1, border_width, border_color);
                draw_line_normal(ctx, _p1, _p2, border_width, border_color);
                draw_line_normal(ctx, _p2, _p3, border_width, border_color);

                let p0 = mint::Point2 {x: x, y: y + (image.height() as f32 * scale)};
                let p1 = mint::Point2 {x: x + (image.width() as f32 * scale), y: y + (image.height() as f32 * scale)};
                let p2 = mint::Point2 {x: x + (image.width() as f32 * scale), y: y };
                let p3 = mint::Point2 {x: x, y: y};
                //
                // P3------P2
                // |        |
                // |        |
                // |        |
                // |        |
                // P0------P1
                /*
                // we are rotating (x2, y2) about (x1, y1)
                let angle:f32 = 10.0;//(slide_image.rotation * 1.0) * 57.298;
                let xx = (x2 * angle.cos()) - (y2 * angle.sin());
                let yy = (x2 * angle.sin()) + (y2 * angle.cos());
                */
                // draw_line(ctx, p2, p3, p3, border_rotation, border_width, border_color);
                // draw_line(ctx, p3, p0, p3, border_rotation, border_width, border_color);
                // draw_line(ctx, p0, p1, p3, border_rotation, border_width, border_color);
                // draw_line(ctx, p1, p2, p3, border_rotation, border_width, border_color);
                // end image_border
                /*
                   if slide_image.border_width
                   {
                   let border_width = 10.0;
                   let border_height = 10.0;
                // TODO: Should we draw 4 lines with border_width instead?
                let rect = draw::load_rectangle(ctx, x - border_width, y - border_height, (image.width() as f32 * scale + (2.0 * border_width)), (image.height() as f32 * scale + (2.0 * border_height)), 1.0, 1.0, 1.0, 1.0);
                // graphics::draw(ctx, &rect, graphics::DrawParam::new().rotation(slide_image.rotation * -1.0));
                graphics::draw(ctx, &rect, graphics::DrawParam::new());
                }
                */
            }

            // draw_rotated_image(ctx, image, -1.0 * rad_to_deg(slide_image.rotation), center_x, center_y, scale, color);
            draw_rotated_image_along_center(ctx, image, rad_to_deg(slide_image.rotation), center_x, center_y, scale, color);
            /*
            ggez::graphics::draw(ctx, image,
                                 drawparams
                                 .dest(cgmath::Point2::new(x, y))
                                 .rotation(slide_image.rotation * -1.0)
                                 .scale(mint::Vector2{x: scale, y: scale})
                                 .color(color)
                                 , )?;
            */
        }

        for slide_text in &current_slide.texts {
            let text = &slide_text.text;
            let text_color = slide_text.text_color;

            // TODO: Some fonts crash ex: Karmina

            // TODO: @Speed: Call this for every init_slideshow not for all draw()
            // and store it as a vec in MainState or something
            let font = draw::load_font(ctx, &slide_text.font_name);

            let integer_size = (slide_text.font_size as f32 * 0.01 * WINDOW_Y) as i32;
            let display_text = ggez::graphics::Text::new(
                ggez::graphics::TextFragment {
                    text: text.to_string(),
                    color: Some(ggez::graphics::Color::new(
                            text_color[0], text_color[1], text_color[2], text_color[3])
                               ),
                               // font: Some(ggez::graphics::Font::default()),
                               font: Some(font),
                               scale: Some(ggez::graphics::Scale::uniform(integer_size as f32)),
                }
                );
            // display_text.set_bounds(cgmath::Point2::new(100.0, 100.0), ggez::graphics::Align::Left);
            // let txt_pos_x = ((WINDOW_X - display_text.width(ctx) as f32) / 2.0) + slide_text.x_coordinate;
            // let txt_pos_y = ((WINDOW_Y - display_text.height(ctx) as f32) / 2.0) + slide_text.y_coordinate;

            let txt_pos_x : f32;
            match slide_text.justification
            {
                Justification::CENTER =>
                {
                    txt_pos_x = ((WINDOW_X - display_text.width(ctx) as f32) * 0.5) as f32;
                },
                Justification::LEFT =>
                {
                    let left_margin = slide_text.left_margin; // TODO: Get this from slide @Hardcoded
                    txt_pos_x = left_margin * WINDOW_X;
                },
                Justification::RIGHT =>
                {
                    let right_margin = slide_text.right_margin; // TODO: Get this from slide @Hardcoded
                    txt_pos_x = (1.0 - right_margin) * WINDOW_X - (display_text.width(ctx) as f32); // get 0.1 from slide
                },
                _ =>
                {
                    txt_pos_x = 0.0;
                },
            }

            // let display_mode = ctx.sdl_context.video().unwrap().current_display_mode(0).unwrap();
            // let display_mode = &ctx.filesystem;

            // let txt_pos_y = ((WINDOW_Y * slide_text.y_coordinate) - (display_text.height(ctx) as f32 / 2.0) as f32);
            let txt_pos_y = (WINDOW_Y * slide_text.y_coordinate);

            ggez::graphics::draw(ctx, &display_text,
                                 (cgmath::Point2::new(txt_pos_x, txt_pos_y),
                                 graphics::BLACK),)?;
        }

        draw_cursor(ctx);

        // draw_rotated_body(ctx);
        /*
        // FPS
        println!("dt = {}ns", self.dt.subsec_nanos());
        // println!("{} dt = {}ns", text, self.dt.subsec_nanos());
        */
        graphics::present(ctx)?;
        timer::yield_now();

        let metadata = fs::metadata(SHOW_PATH)?;
        if let Ok(modified_time) = metadata.modified()
        {
            let diff = self.last_load_time.duration_since(modified_time);
            if !diff.is_ok()
            {
                logprint("hotload", 0, &format!("Start..."));
                self.slideshow = init_slideshow();
                logprint("hotload", 0, &format!("Done."));
                self.slide_index = clamp_usize(self.slide_index, 0, self.slideshow.slides.len());
                self.last_load_time = modified_time;
            }
        }
        else
        {
            logprint("draw", 1, &format!("last_modified_time: Not supported on this platform"));
        }
        Ok(())
    }

    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        _keycode: KeyCode,
        _keymods: KeyMods,
        _repeat: bool
    )
    {
        if _keycode == KeyCode::Left {
            if self.slide_index > 0 {
                self.slide_index -= 1;
            } else {
                println!("Can't move to prev slide; limit reached");
            }
        }
        if _keycode == KeyCode::Right {
            if self.slide_index < (self.slideshow.slides.len() - 1) {
                self.slide_index += 1;
            } else {
                println!("Can't move to next slide; limit reached");
            }
        }
        if _keycode == KeyCode::Home {
            self.slide_index = 0;
        }
        if _keycode == KeyCode::End {
            self.slide_index = self.slideshow.slides.len();
        }
        if _keycode == KeyCode::F {
            let fullscreen_type = if self.is_fullscreen {
                // TODO: ctx->conf->dimensions(1536x864)
                println!("setting desktop\n");
                conf::FullscreenType::Desktop
            } else {
                println!("setting windowed\n");
                conf::FullscreenType::Windowed
            };
            ggez::graphics::set_fullscreen(_ctx, fullscreen_type);
            self.is_fullscreen = !self.is_fullscreen;

            // ggez::graphics::set_fullscreen(_ctx, conf::FullscreenType::Desktop);
        }
        if _keycode == KeyCode::Escape {
            println!("Bye :)");
            event::quit(_ctx);
        }
        if _keycode == KeyCode::Key1 {
            unsafe {
                integer_cursor_size = 1;
                cursor_visible = true;
            }
        }
        if _keycode == KeyCode::Key2 {
            unsafe {
                integer_cursor_size = 2;
                cursor_visible = true;
            }
        }
        if _keycode == KeyCode::Key3 {
            unsafe {
                integer_cursor_size = 3;
                cursor_visible = true;
            }
        }
        if _keycode == KeyCode::Key4 {
            unsafe {
                integer_cursor_size = 4;
                cursor_visible = true;
            }
        }
        if _keycode == KeyCode::Key5 {
            unsafe {
                integer_cursor_size = 5;
                cursor_visible = true;
            }
        }
        if _keycode == KeyCode::Space {
            unsafe {
                cursor_visible = !cursor_visible;
            }
        }
        if _keycode == KeyCode::F1 {
            unsafe {
                set_cursor_type(Cursor_Type::DOT);
            }
        }
        if _keycode == KeyCode::F2 {
            unsafe {
                set_cursor_type(Cursor_Type::ARROW);
            }
        }
    }

    fn mouse_button_down_event(&mut self, ctx: &mut Context, button: MouseButton, x: f32, y: f32) {
        if button == MouseButton::Right {
            unsafe {
                set_point_of_interest(ctx);
            }
        }
    }
}

fn main()
{
    let mut resource_dir = if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR")
    {
        let mut path = path::PathBuf::from(manifest_dir);
        path.push("run_tree");
        path
    }
    else
    {
        path::PathBuf::from("./run_tree")
    };

    let mut font_dir = resource_dir.clone();
    font_dir.push("fonts");
    let mut images_dir = resource_dir.clone();
    images_dir.push("images");
    /*
    // NOTE: Probably a hacky way to change the default window title
    let mut window_setup = ggez::conf::WindowSetup::default();
    window_setup.title = "Show".to_string();

    // TODO: put this as a toggle switch
    // let mut window_mode = ggez::conf::WindowMode::default();
    // window_mode.fullscreen_type = ggez::conf::FullscreenType::True;
    */

    /*
    // copied from jai
    for all_catalogs hotloader_register_catalog(it);

    hotloader_init();
    hotloader_register_callback(my_hotloader_callback);
    */

    /*
    // NOTE: As of now, it is marked as mut only to change the window_setup, if
    // there are any better ways to change the title of the program, do that
    let mut c = conf::Conf::new();
    c.window_setup = window_setup;
    // c.window_mode = window_mode;
    // let (ref mut ctx, ref mut event_loop) = ContextBuilder::new("show", "Rudra Nil Basu").conf(c).build().unwrap();
    */
    let (ref mut ctx, ref mut event_loop) = ContextBuilder::new("show", "Rudra Nil Basu")
        .add_resource_path(font_dir).add_resource_path(images_dir)
        .window_setup(ggez::conf::WindowSetup::default().title("Untitled :: Show"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(WINDOW_X, WINDOW_Y).resizable(false)).build().unwrap();


    let state = &mut State::new(ctx).unwrap();

    event::run(ctx, event_loop, state);
}

/*
// use windows api to check if the file has changed
fn my_hotloader_callback()
{
    if handled return;

    logprintf("hotloader_callback", "Non-catalog asset change: %\n", full_name);
    if change.extension == "show"
    {
        // @Incomplete: Only load the current show
        // @Incomplete: Destruct current slideshow

        the_slideshow = load_slideshow(full_name);
    }
}
*/

// TODO: Move it to a new file maybe
fn logprint(context: &str, log_type: u8, description: &str)
{
    let log_type_str: &str;
    if log_type == 0
    {
        log_type_str = "LOG";
    }
    else
    {
        log_type_str = "ERROR";
    }
    println!("[{}] [{}] {}", context, log_type_str, description);
}

// math

fn rotate_point(mut point: mint::Point2<f32>, center: mint::Point2<f32>, angle: f32) -> mint::Point2<f32>
{
    // for actual stuff check this: https://stackoverflow.com/a/2259502
    let sin = angle.sin();
    let cos = angle.cos();

    point.x = point.x - center.x;
    point.y = point.y - center.y;

    let xnew = (point.x * cos) - (point.y * sin);
    let ynew = (point.x * sin) + (point.y * cos);

    point.x = xnew + center.x;
    point.y = ynew + center.y;

    return point;
}

fn clamp_usize(num: usize, min: usize, max: usize) -> usize
{
    if num < min
    {
        return min;
    }

    if num > max
    {
        return max;
    }

    return num;
}

// draw_rotated_line

fn draw_rotated_line(ctx: &mut Context, start: mint::Point2<f32>, dest: mint::Point2<f32>, rotation: f32, border_width: f32)
{
    let rotated_point = rotate_point(start, dest,
                                   (rotation * (PI / 180.0)) // converting to radians here for some reason?
                                  );
    let line = draw::load_line(ctx,
                               start.x, start.y,
                               rotated_point.x, rotated_point.y,
                               border_width, 1.0, 1.0, 1.0, 1.0);
    graphics::draw(ctx, &line, graphics::DrawParam::new());
}

fn draw_line_normal(ctx: &mut Context, from: mint::Point2<f32>, to: mint::Point2<f32>, width: f32, color: [f32; 4])
{
    let line = draw::load_line_v2(ctx,
                                  from,
                                  to,
                                  width, color);
    graphics::draw(ctx, &line, graphics::DrawParam::new());
}

fn draw_line(ctx: &mut Context, from: mint::Point2<f32>, to: mint::Point2<f32>, rotate_about: mint::Point2<f32>, border_rotation: f32, border_width: f32, border_color: [f32; 4])
{
    let line = draw::load_line_v2(ctx,
                                  rotate_point(from, rotate_about, border_rotation),
                                  rotate_point(to, rotate_about, border_rotation),
                                  border_width, border_color);
    graphics::draw(ctx, &line, graphics::DrawParam::new());
}

fn move_toward(mut a: f32, b: f32, amount: f32) -> f32
{
    if a > b
    {
        a -= amount;
        if a < b { a = b; }
    }
    else
    {
        a += amount;
        if a > b { a = b; }
    }

    return a;
}

fn draw_rotated_body(ctx: &mut Context)
{
    // configs
    let fraction_from_x = 1.0;
    let fraction_from_y = 0.5;
    let angle = 30.0;

    let x = WINDOW_X / 4.0;
    let y = WINDOW_Y / 4.0;
    let width = 180.0;

    let rotate_about_relative = mint::Point2 {x: width * fraction_from_x, y: width * fraction_from_y};
    let rotate_about_absolute = mint::Point2 {x: x + rotate_about_relative.x, y: y + rotate_about_relative.y};

    let rect = graphics::Rect::new((-1.0 * rotate_about_relative.x), (-1.0 * rotate_about_relative.y), width, width);
    let color = graphics::Color::new(1.0, 1.0, 1.0, 1.0);
    let drawmode = graphics::DrawMode::Fill(graphics::FillOptions::default());
    let mesh = graphics::MeshBuilder::new().rectangle(drawmode, rect, color).build(ctx).unwrap();

    // let diff_top_left_rotated = rotate_point(mint::Point2{x: x + (width / 2.0), y: y + (width / 2.0)}, mint::Point2{x: 0.0, y: 0.0}, deg_to_rad(0.0));
    let diff_top_left_rotated = mint::Point2{x: rotate_about_absolute.x, y: rotate_about_absolute.y};
    graphics::draw(
        ctx, &mesh,
        graphics::DrawParam::new().rotation(deg_to_rad(angle)).dest(diff_top_left_rotated)
    );

    // center_dot
    let center_dot = draw::load_circle(ctx, rotate_about_absolute.x, rotate_about_absolute.y, 10.0, 0.0, 0.0, 0.0, 1.0);
    graphics::draw(ctx, &center_dot, graphics::DrawParam::new());
}

fn deg_to_rad(num: f32) -> f32
{
    return num * 0.0174533;
}

fn rad_to_deg(num: f32) -> f32
{
    return num * 57.2958;
}

fn draw_rotated_image(ctx: &mut Context, image: &graphics::Image, angle_degree: f32, x_top_left: f32, y_top_left: f32, scale: f32, color: graphics::Color)
{
    // configs
    // rotate around center
    let fraction_from_x = 0.5;
    let fraction_from_y = 0.5;

    // let x = WINDOW_X / 4.0;
    // let y = WINDOW_Y / 4.0;
    // let width = 180.0;

    let rotate_about_relative = mint::Point2 {
        x: image.width() as f32 * scale * fraction_from_x,
        y: image.height() as f32 * scale * fraction_from_y
    };

    let rotate_about_absolute = mint::Point2 {
        x: x_top_left + rotate_about_relative.x,
        y: y_top_left + rotate_about_relative.y
    };

    // let rect = graphics::Rect::new((-1.0 * rotate_about_relative.x), (-1.0 * rotate_about_relative.y), width, width);
    // let drawmode = graphics::DrawMode::Fill(graphics::FillOptions::default());
    // let mesh = graphics::MeshBuilder::new().rectangle(drawmode, rect, color).build(ctx).unwrap();

    // let diff_top_left_rotated = mint::Point2{x: rotate_about_absolute.x, y: rotate_about_absolute.y};
    // graphics::draw(
        // ctx, &mesh,
        // graphics::DrawParam::new().rotation(deg_to_rad(angle)).dest(diff_top_left_rotated)
    // );

    let d_width = image.width() as f32 * 1.0 * scale;
    let d_height = image.height() as f32 * 1.0 * scale;

    let cursor_pos_minus_width: mint::Point2<f32> = mint::Point2 {
        x: rotate_about_absolute.x - (deg_to_rad(angle_degree).cos() * d_width * fraction_from_x),
        y: rotate_about_absolute.y - (deg_to_rad(angle_degree).sin() * d_width * fraction_from_x)
    };

    let cursor_pos_minus_width_and_height: mint::Point2<f32> = mint::Point2 {
        x: cursor_pos_minus_width.x - (deg_to_rad(angle_degree + 90.0).cos() * d_height * fraction_from_y),
        y: cursor_pos_minus_width.y - (deg_to_rad(angle_degree + 90.0).sin() * d_height * fraction_from_y)
    };

    graphics::draw(
        ctx, image,
        graphics::DrawParam::new().rotation(deg_to_rad(angle_degree)).dest(cursor_pos_minus_width_and_height).scale(mint::Vector2{x: scale, y: scale}).color(color)
    );
    // graphics::draw(ctx, image,
                   // graphics::DrawParam::new()
                   // .dest(cgmath::Point2::new(x, y))
                   // .rotation(deg_to_rad(angle))
                   // .scale(mint::Vector2{x: scale, y: scale})
                   // .color(color)
                   // , )?;
    // center_dot
    debug_draw_circle(ctx, rotate_about_absolute, 5.0, graphics::Color::new(1.0, 0.0, 0.0, 1.0));
}

fn draw_rotated_image_along_center(ctx: &mut Context, image: &graphics::Image, angle_degree: f32, x_center: f32, y_center: f32, scale: f32, color: graphics::Color)
{
    /*
    let rotate_about_relative = mint::Point2 {
        x: image.width() as f32 * scale * fraction_from_x,
        y: image.height() as f32 * scale * fraction_from_y
    };

    let rotate_about_absolute = mint::Point2 {
        x: x_center + rotate_about_relative.x,
        y: y_center + rotate_about_relative.y
    };


    let d_width = image.width() as f32 * 1.0 * scale;
    let d_height = image.height() as f32 * 1.0 * scale;

    let cursor_pos_minus_width: mint::Point2<f32> = mint::Point2 {
        x: rotate_about_absolute.x - (deg_to_rad(angle_degree).cos() * d_width * fraction_from_x),
        y: rotate_about_absolute.y - (deg_to_rad(angle_degree).sin() * d_width * fraction_from_x)
    };

    let cursor_pos_minus_width_and_height: mint::Point2<f32> = mint::Point2 {
        x: cursor_pos_minus_width.x - (deg_to_rad(angle_degree + 90.0).cos() * d_height * fraction_from_y),
        y: cursor_pos_minus_width.y - (deg_to_rad(angle_degree + 90.0).sin() * d_height * fraction_from_y)
    };
    */

    let center = mint::Point2 {x: x_center, y: y_center};
    let top_left = move_point(
        move_point(center, image.width() as f32 * 0.5 * scale, 180.0 - angle_degree),
        image.height() as f32 * 0.5 * scale,
        -1.0 * (angle_degree + 90.0)
    );
    debug_draw_circle(ctx, top_left, 5.0, graphics::Color::new(0.0, 1.0, 0.0, 1.0));
    graphics::draw(
        ctx, image,
        graphics::DrawParam::new().rotation(deg_to_rad(-1.0 * angle_degree)).dest(top_left).scale(mint::Vector2{x: scale, y: scale}).color(color)
    );
    // center_dot
    debug_draw_circle(ctx, center, 5.0, graphics::Color::new(1.0, 0.0, 0.0, 1.0));
}

fn move_point(start_position: mint::Point2<f32>, distance: f32, angle_degree: f32) -> mint::Point2<f32>
{
    let moved_point: mint::Point2<f32> = mint::Point2 {
        x: start_position.x + (deg_to_rad(angle_degree).cos() * distance),
        y: start_position.y + (deg_to_rad(angle_degree).sin() * distance)
    };
    return moved_point;
}
