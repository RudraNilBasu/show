use std::io::prelude::*;
use std::io::BufReader;
use std::fs::File;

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

fn test(full_path: String, slide_show: &mut SlideShow) -> std::io::Result<()> {
    let mut vec_slides = Vec::new();
    let mut slide_index: usize = 0;

    let f = File::open(full_path)?;
    let mut reader = BufReader::new(f);
    for line in reader.lines() {
        let mut command = String::new();
        for word in line.unwrap().split_whitespace() {
            command = format!("{} {} ", command, word);
        }
        command = command.trim().to_string();
        if !command.is_empty() {
            if command.starts_with(':') {
                // this is a command
                let mut cmd_list = Vec::new();
                for word in command.split_whitespace() {
                    cmd_list.push(word.to_string());
                }
                // println!("command: {}", cmd_list[1]);
                if cmd_list[1] == "slide" {
                    let mut slide = Slide {
                        background: [0.0, 0.0, 0.0, 1.0],
                        texts: Vec::new(),
                    };
                    slide_index = slide_index + 1;
                    vec_slides.push(slide);
                }
                else if cmd_list[1] == "background" {
                    vec_slides[slide_index - 1].background = [cmd_list[2].parse().unwrap(), cmd_list[3].parse().unwrap(), cmd_list[4].parse().unwrap(), cmd_list[5].parse().unwrap()];
                }
            }
            else
            {
                // println!("text is {}", command);
            }
        }
    }

    // let a_text = SlideText {
        // text: "Hello Sailor?????",
        // text_color: [1.0, 0.0, 1.0, 1.0],
        // x_coordinate: 0.0,
        // y_coordinate: 0.0,
    // };
    // a.texts.push(a_text);
    // vec_slides.push(a);
    slide_show.slides = vec_slides;
    // println!("size: {}", slide_show.slides.len());

    Ok(())
}

fn load_slideshow(full_path: String) -> SlideShow
{
    // just to make sure things compile
    let mut vec_slides = Vec::new();
    let mut x = SlideShow {
        slides: vec_slides,
    };

    test(full_path, &mut x);
    println!("BG: {}", x.slides[0].background[1]);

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

    load_slideshow("data/shows/my.show".to_string());

    return slide_show;
}
