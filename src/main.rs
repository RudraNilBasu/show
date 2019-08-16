use ggez::*;
use cgmath;

use cgmath::Point2;

struct State
{
    dt: std::time::Duration,
}

impl ggez::event::EventHandler for State {
    fn update(&mut self, ctx: &mut Context) -> GameResult<()> {
        // This is were a game's physics logic takes place, we won't
        // be needing it
        self.dt = timer::delta(ctx);
        Ok(())
    }
    fn draw(&mut self, ctx: &mut Context) -> GameResult<()> {
        // graphics::clear(ctx, [0.1, 0.2, 0.3, 1.0].into());
        ggez::graphics::clear(ctx, [0.0, 0.0, 0.0, 1.0].into());

        let name = "Sailor!";
        println!("Hello {} dt = {}ns", name, self.dt.subsec_nanos());
        let display_text = ggez::graphics::Text::new(format!("Hello {}", name));
        ggez::graphics::draw(ctx, &display_text, (cgmath::Point2::new(400.0, 400.0), graphics::WHITE),)?;

        graphics::present(ctx)?;
        timer::yield_now();
        Ok(())
    }
    // TODO: There are other stuff in this we can implement later: ex: mouse_button_up_event
}

fn main() {
    // NOTE: Probably a hacky way to change the default window title
    let mut window_setup = ggez::conf::WindowSetup::default();
    window_setup.title = "Show".to_string();
    let state = &mut State { dt: std::time::Duration::new(0, 0) };

    // NOTE: As of now, it is marked as mut only to change the window_setup, if
    // there are any better ways to change the title of the program, do that
    let mut c = conf::Conf::new();
    c.window_setup = window_setup;
    let (ref mut ctx, ref mut event_loop) = ContextBuilder::new("show", "Rudra Nil Basu").conf(c).build().unwrap();
    event::run(ctx, event_loop, state);
    println!("Hello, world!");
}
