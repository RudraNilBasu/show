use ggez::*;
use cgmath;

use cgmath::Point2;

// TODO: @Cleanup: using modules is probably a better solution,
// but it works for now, picked it up from this answer:
// https://stackoverflow.com/a/35158265
include!("slides.rs");

// use slides::Vec2;
// mod slides;

struct State
{
    slideshow: Vec<SlideText>,
    dt: std::time::Duration,
}

impl ggez::event::EventHandler for State {
    fn update(&mut self, ctx: &mut Context) -> GameResult<()> {
        // This is were a game's physics logic takes place
        // load the slideshow details here in a variable
        self.dt = timer::delta(ctx);
        Ok(())
    }
    fn draw(&mut self, ctx: &mut Context) -> GameResult<()> {
        // let current_slide = &Slides.slides[current_slide_index];
        assert!((0..self.slideshow.len()).contains(&current_slide_index));
        let current_slide = &self.slideshow[current_slide_index];
        // let current_slide = &DefaultSlide;
        ggez::graphics::clear(ctx, [current_slide.background[0], current_slide.background[1], current_slide.background[2], current_slide.background[3]].into());

        // TODO: Use this for text rendering:
        // https://github.com/ggez/ggez/blob/master/examples/text.rs
        let text = current_slide.text;
        println!("{} dt = {}ns", text, self.dt.subsec_nanos());
        let display_text = ggez::graphics::Text::new(format!("{}", text));
        ggez::graphics::draw(ctx, &display_text, (cgmath::Point2::new(400.0, 400.0), graphics::WHITE),)?;

        graphics::present(ctx)?;
        timer::yield_now();
        Ok(())
    }
    // TODO: There are other stuff in this we can implement later: ex: mouse_button_up_event
    // TODO: Oscillate between full-screen and non-fullscreen mode
}

fn main() {
    /*
    // NOTE: Probably a hacky way to change the default window title
    let mut window_setup = ggez::conf::WindowSetup::default();
    window_setup.title = "Show".to_string();

    // TODO: put this as a toggle switch
    // let mut window_mode = ggez::conf::WindowMode::default();
    // window_mode.fullscreen_type = ggez::conf::FullscreenType::True;
    */
    let state = &mut State { slideshow: init_slideshow(), dt: std::time::Duration::new(0, 0) };

    /*
    // NOTE: As of now, it is marked as mut only to change the window_setup, if
    // there are any better ways to change the title of the program, do that
    let mut c = conf::Conf::new();
    c.window_setup = window_setup;
    // c.window_mode = window_mode;
    // let (ref mut ctx, ref mut event_loop) = ContextBuilder::new("show", "Rudra Nil Basu").conf(c).build().unwrap();
    */
    let (ref mut ctx, ref mut event_loop) = ContextBuilder::new("show", "Rudra Nil Basu")
        .window_setup(ggez::conf::WindowSetup::default().title("Untitled :: Show"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(640.0, 480.0).resizable(true)).build().unwrap();
    event::run(ctx, event_loop, state);
}
