struct SlideText
{
    background: [f32; 4],
    text: &'static str,
    text_color: [f32; 4], // TODO(@rudra): Set default value for this
}

struct SlideShow
{
    slides: Vec<SlideText>,
}

static DefaultSlide: SlideText = SlideText {
    background: [0.0, 0.0, 0.0, 1.0],
    text: "You have reached the bounds",
    text_color: [0.0, 0.0, 1.0, 1.0],
};

static current_slide_index :usize = 1;

fn init_slideshow() -> Vec<SlideText>
{
    let mut vec_slides = Vec::new();
    let a = SlideText {
        background: [0.0, 0.5, 0.5, 1.0],
        text: "Hello Sailor?????",
        text_color: [1.0, 0.0, 1.0, 1.0]
    };

    let b = SlideText {
        background: [0.5, 0.5, 0.0, 1.0],
        text: "There are 69,105 leaves in the pile",
        text_color: [0.0, 0.0, 0.0, 1.0]
    };

    let c = SlideText {
        background: [0.0, 0.7, 0.2, 1.0],
        text: "That's it",
        text_color: [0.0, 0.0, 1.0, 1.0]
    };

    vec_slides.push(a);
    vec_slides.push(b);
    vec_slides.push(c);

    return vec_slides;
}
