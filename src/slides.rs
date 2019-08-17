struct SlideText
{
    background: [f32; 4],
    text: &'static str,
}

struct SlideShow
{
    slides: Vec<SlideText>,
}

static DefaultSlide: SlideText = SlideText {
    background: [0.0, 0.0, 0.0, 1.0],
    text: "You have reached the bounds",
};

static current_slide_index :usize = 1;

fn init_slideshow() -> Vec<SlideText>
{
    let mut vec_slides = Vec::new();
    let a = SlideText {
        background: [0.0, 0.5, 0.5, 1.0],
        text: "Hello Sailor?????"
    };

    let b = SlideText {
        background: [0.5, 0.5, 0.0, 1.0],
        text: "There are 69,105 leaves in the pile"
    };
    vec_slides.push(a);
    vec_slides.push(b);

    return vec_slides;
}
