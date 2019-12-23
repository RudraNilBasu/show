
// if cfg!(debug_assertions) {
// println!("Debugging enabled");
// } else {
// println!("Debugging disabled");
// }

fn debug_draw_circle(ctx: &mut Context, point: mint::Point2<f32>, size: f32, color: graphics::Color)
{
    // if !cfg!(debug_assertions) { return; }
    let center_dot = draw::load_circle(ctx, point.x, point.y, size, color.r, color.g, color.b, color.a);
    graphics::draw(ctx, &center_dot, graphics::DrawParam::new());
}
