use ggez::*;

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
        println!("Hello Show! dt = {}ns", self.dt.subsec_nanos());
        Ok(())
    }
    // TODO: There are other stuff in this we can implement later: ex: mouse_button_up_event
}

fn main() {
    let state = &mut State { dt: std::time::Duration::new(0, 0) };

    let c = conf::Conf::new();
    let (ref mut ctx, ref mut event_loop) = ContextBuilder::new("show", "Rudra Nil Basu").conf(c).build().unwrap();
    event::run(ctx, event_loop, state);
    println!("Hello, world!");
}
