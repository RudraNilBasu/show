use std::io::prelude::*;
use std::io::BufReader;
use std::fs::File;

struct SlideText
{
    text: std::string::String,
    text_color: [f32; 4], // TODO(@rudra): Set default value for this
    x_coordinate: f32,
    y_coordinate: f32,
}

struct Slide
{
    background_color: [f32; 4], // TODO(@rudra): Set default value for this
    texts: Vec<SlideText>, // TODO(@rudra): This should be SlideItem, and SlideText and SlideImage will inherit it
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

fn reset_to_defaults(slide_text: &mut SlideText) -> &SlideText
{
    slide_text.text = "".to_string();
    slide_text.text_color = [1.0, 1.0, 1.0, 1.0];
    slide_text.x_coordinate = 0.5;
    slide_text.y_coordinate = 0.5;

    return slide_text;
}

fn init_slide_text() -> SlideText
{
    let mut slide_text = SlideText {
        text: "".to_string(),
        text_color: [1.0, 1.0, 1.0, 1.0],
        x_coordinate: 0.5,
        y_coordinate: 0.5,
    };
    return slide_text;
}

fn make_text(s: String, state: &SlideText) -> SlideText
{
    let slide_text = SlideText {
        text: s,
        text_color: state.text_color,
        x_coordinate: state.x_coordinate,
        y_coordinate: state.y_coordinate,
    };
    return slide_text;
}

fn read_color_alpha_optional(cmd_list: &mut Vec<String>) -> (bool, [f32; 4])
{
    if cmd_list.len() < 3 {
        println!("Failed to read color vector");
        return (false, [0.0, 0.0, 0.0, 0.0]);
    }
    let mut r = cmd_list.remove(0);
    let mut g = cmd_list.remove(0);
    let mut b = cmd_list.remove(0);

    // let r = cmd_list.remove(0).parse().unwrap();
    // let g = cmd_list.remove(0).parse().unwrap();
    // let b = cmd_list.remove(0).parse().unwrap();
    let mut a: f32;
    if cmd_list.len() == 0
    {
        a = 1.0;
    }
    else
    {
        a = cmd_list.remove(0).parse().unwrap();
    }
    return (true, [
            r.parse().unwrap(), g.parse().unwrap(),
            b.parse().unwrap(), a
    ]);
}

fn read_from_file(full_path: String, slide_show: &mut SlideShow) -> std::io::Result<()> {
    let mut vec_slides = Vec::new();
    let mut slide_index: usize = 0;
    let mut current_text_state = init_slide_text();
    reset_to_defaults(&mut current_text_state);

    let f = File::open(full_path)?;
    let mut reader = BufReader::new(f);
    for line in reader.lines() {
        let mut command = String::new();
        for word in line.unwrap().split_whitespace() {
            command = format!("{} {} ", command, word);
        }
        command = command.trim().to_string();
        if !command.is_empty()
        {
            if command.starts_with(':')
            {
                // this is a command
                let mut cmd_list = Vec::new();
                for word in command.split_whitespace() {
                    cmd_list.push(word.to_string());
                }
                if cmd_list[1] == "slide"
                {
                    let mut slide = Slide {
                        background_color: [0.0, 0.0, 0.0, 1.0],
                        texts: Vec::new(),
                    };
                    slide_index = slide_index + 1;
                    vec_slides.push(slide);
                    reset_to_defaults(&mut current_text_state);
                }
                else if cmd_list[1] == "background"
                {
                    let (success, color) = read_color_alpha_optional(&mut cmd_list[2..].to_vec());
                    vec_slides[slide_index - 1].background_color = color;
                }
                else if cmd_list[1] == "text_color"
                {
                    let (success, color) = read_color_alpha_optional(&mut cmd_list[2..].to_vec());
                    current_text_state.text_color = color;
                }
                else if cmd_list[1] == "y"
                {
                    current_text_state.y_coordinate = cmd_list[2].parse().unwrap();
                }
                else
                {
                    println!("Command not implemented: {}", cmd_list[1]);
                }
            }
            else
            {
                let slide_text = make_text(format!("{}", &command), &current_text_state);
                vec_slides[slide_index - 1].texts.push(slide_text);
            }
        }
    }

    slide_show.slides = vec_slides;

    Ok(())
}

fn load_slideshow(full_path: String) -> SlideShow
{
    // @Cleanup: just to make sure things compile
    let mut vec_slides = Vec::new();
    let mut slide_show = SlideShow {
        slides: vec_slides,
    };

    read_from_file(full_path, &mut slide_show);

    return slide_show;
}

fn init_slideshow() -> SlideShow
{
    return load_slideshow("data/shows/test.show".to_string());

    /*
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

    return slide_show;
    */
}
