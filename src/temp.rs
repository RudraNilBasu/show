
                // let xxx: mint::Point2<f32> = mint::Point2 {x: 10.0, y: 10.0};
                // debug_draw_circle(ctx, xxx, 5.0, graphics::Color::new(1.0, 0.0, 0.0, 1.0));
                // let yyy = move_point(xxx, 10.0, 30.0);
                // debug_draw_circle(ctx, yyy, 5.0, graphics::Color::new(1.0, 1.0, 0.0, 1.0));

fn test_draw_rotated_body(ctx: &mut Context)
{
    // let x = WINDOW_X / 2.0;
    // let y = WINDOW_Y / 2.0;
    let x = WINDOW_X / 4.0;
    let y = WINDOW_Y / 4.0;
    let width = 180.0;

    let xx = x + (width / 2.0);
    let yy = y + (width / 2.0);

    let angle = 60.0;

    // let rect = graphics::Rect::new(x, y, width, width); // test_1
    let rect = graphics::Rect::new((width / (-2.0)), (width / (-2.0)), width, width); // test_2
    let color = graphics::Color::new(1.0, 1.0, 1.0, 1.0);
    let drawmode = graphics::DrawMode::Fill(graphics::FillOptions::default());
    let mesh = graphics::MeshBuilder::new().rectangle(drawmode, rect, color).build(ctx).unwrap();
    // graphics::draw(ctx, &mesh, graphics::DrawParam::new().rotation(deg_to_rad(-00.0)).dest(Point2 {x: x, y: y}));
    // graphics::draw(ctx, &mesh, graphics::DrawParam::new().rotation(deg_to_rad(-45.0)).dest(Point2{x: (width / (-2.0)), y: (width / (-2.0))}));
    // graphics::draw(ctx, &mesh, graphics::DrawParam::new().rotation(deg_to_rad(00.0)).dest(Point2{x: 0.0, y: 0.0})); // test_1
    // graphics::draw(ctx, &mesh, graphics::DrawParam::new().rotation(deg_to_rad(45.0)).dest(Point2{x: x, y: y})); // test_2
    graphics::draw(ctx, &mesh, graphics::DrawParam::new().rotation(deg_to_rad(angle)).dest(rotate_point(mint::Point2{x: x + (width / 2.0), y: y + (width / 2.0)}, mint::Point2{x: 0.0, y: 0.0}, deg_to_rad(0.0)))); // test_2_1
    // graphics::draw(ctx, &mesh, graphics::DrawParam::new().rotation(deg_to_rad(angle)).dest(mint::Point2{x: x + (width / 2.0), y: y + (width / 2.0)})); // test_2_1

            // center
            let huehuehue = draw::load_circle(ctx, xx, yy, 10.0, 0.0, 0.0, 0.0, 1.0);
            graphics::draw(ctx, &huehuehue, graphics::DrawParam::new());
}
