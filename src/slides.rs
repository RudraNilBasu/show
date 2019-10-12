struct SlideText
{
    text: &'static str,
    text_color: [f32; 4], // TODO(@rudra): Set default value for this
    x_coordinate: f32,
    y_coordinate: f32,
}

struct Slide
{
    background: [f32; 4], // TODO(@rudra): Set default value for this
    texts: Vec<SlideText>,
}

struct SlideShow
{
    slides: Vec<Slide>,
}

/*
static DefaultSlide: SlideText = SlideText {
    background: [0.0, 0.0, 0.0, 1.0],
    text: "You have reached the bounds",
    text_color: [0.0, 0.0, 1.0, 1.0],
};
*/

static current_slide_index :usize = 1;

fn load_slideshow(full_path: String) -> SlideShow
{
    let vec_slides = Vec::new();
    let x = SlideShow {
        slides: vec_slides,
    };
    return x;
}

fn init_slideshow() -> SlideShow
{
    let mut vec_slides = Vec::new();

    let mut a = Slide {
        background: [0.0, 0.5, 0.5, 1.0],
        texts: Vec::new(),
    };
    let a_text = SlideText {
        text: "Hello Sailor?????",
        text_color: [1.0, 0.0, 1.0, 1.0],
        x_coordinate: 0.0,
        y_coordinate: 0.0,
    };
    a.texts.push(a_text);

    let mut b = Slide {
        background: [0.5, 0.5, 0.0, 1.0],
        texts: Vec::new(),
    };
    let b_text = SlideText {
        text: "There are 69,105 leaves",
        text_color: [0.0, 0.0, 0.0, 1.0],
        x_coordinate: 0.0,
        y_coordinate: 0.0,
    };
    let b_text_2 = SlideText {
        text: "in the pile",
        text_color: [0.0, 0.0, 0.0, 1.0],
        x_coordinate: 0.0,
        y_coordinate: 50.0,
    };
    b.texts.push(b_text);
    b.texts.push(b_text_2);

    let mut c = Slide {
        background: [0.5, 0.5, 0.0, 1.0],
        texts: Vec::new(),
    };
    let c_text = SlideText {
        text: "That's it",
        text_color: [0.0, 0.0, 1.0, 1.0],
        x_coordinate: 0.0,
        y_coordinate: 0.0,
    };
    c.texts.push(c_text);

    vec_slides.push(a);
    vec_slides.push(b);
    vec_slides.push(c);

    let slide_show = SlideShow {
        slides: vec_slides,
    };

    // vec_slides = load_slideshow("data/shows/my.show");

    return slide_show;
}
