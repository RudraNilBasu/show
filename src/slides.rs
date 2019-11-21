use std::io::prelude::*;
use std::io::BufReader;
use std::fs::File;

const DEFAULT_FONT_SIZE: u32 = 10;

struct SlideText
{
    text: std::string::String,
    text_color: [f32; 4],
    x_coordinate: f32,
    y_coordinate: f32,
    justification: Justification,
    font_size: u32,
}

struct Slide
{
    background_color: [f32; 4],
    left_margin: i32,
    right_margin: i32,
    texts: Vec<SlideText>, // TODO(@rudra): This should be SlideItem, and SlideText and SlideImage will inherit it
}

struct SlideShow
{
    slides: Vec<Slide>,
}

enum Justification {
    LEFT,
    RIGHT,
    CENTER
}

impl Default for SlideText {
    fn default() -> SlideText {
        SlideText {
            text: "".to_string(),
            text_color: [1.0, 1.0, 1.0, 1.0],
            x_coordinate: 0.5,
            y_coordinate: 0.5,
            justification: Justification::CENTER,
            font_size: DEFAULT_FONT_SIZE,
        }
    }
}

impl Default for Slide {
    fn default() -> Slide {
        Slide {
            background_color: [0.0, 0.0, 0.0, 1.0],
            texts: Vec::new(),
            left_margin: -1,
            right_margin: -1, // => unspecified
        }
    }
}

static current_slide_index :usize = 1;

fn reset_to_defaults(slide_text: &mut SlideText) -> &SlideText
{
    slide_text.text = "".to_string();
    slide_text.text_color = [1.0, 1.0, 1.0, 1.0];
    slide_text.x_coordinate = 0.5;
    slide_text.y_coordinate = 0.5;
    slide_text.justification = Justification::CENTER;
    slide_text.font_size = DEFAULT_FONT_SIZE;

    return slide_text;
}

fn make_text(s: String, state: &SlideText) -> SlideText
{
    let mut slide_text = SlideText {
        text: s,
        text_color: state.text_color,
        x_coordinate: state.x_coordinate,
        y_coordinate: state.y_coordinate,
        justification: Justification::CENTER,
        font_size: state.font_size,
    };

    // TODO: HACK: FIND A BETTER WAY TO COPY
    match state.justification
    {
        Justification::CENTER =>
        {
            slide_text.justification = Justification::CENTER;
        },
        Justification::LEFT =>
        {
            slide_text.justification = Justification::LEFT;
        },
        Justification::RIGHT =>
        {
            slide_text.justification = Justification::RIGHT;
        },
    }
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

fn load_slideshow_from_file(full_path: String, slide_show: &mut SlideShow) -> std::io::Result<()> {
    let mut vec_slides = Vec::new();
    let mut slide_index: usize = 0;
    let mut current_text_state : SlideText = Default::default();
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
                match cmd_list[1].as_ref()
                {
                    "slide" => {
                        let mut slide : Slide = Default::default();
                        slide_index = slide_index + 1;
                        vec_slides.push(slide);
                        reset_to_defaults(&mut current_text_state);
                    },
                    "background" => {
                        if !check_current_slide(&vec_slides) { continue; }

                        let (success, color) = read_color_alpha_optional(&mut cmd_list[2..].to_vec());
                        vec_slides[slide_index - 1].background_color = color;
                    },
                    "text_color" => {
                        if !check_current_slide(&vec_slides) { continue; }

                        let (success, color) = read_color_alpha_optional(&mut cmd_list[2..].to_vec());
                        current_text_state.text_color = color;
                    },
                    "size" => {
                        if !check_current_slide(&vec_slides) { continue; }

                        // TODO: font_size <= 0
                        current_text_state.font_size = cmd_list[2].parse().unwrap();
                        if (current_text_state.font_size <= 0)
                        {
                            current_text_state.font_size = DEFAULT_FONT_SIZE;
                            println!("ERROR: Invalid font size: {}", cmd_list[2]);
                        }
                    },
                    "justify" => {
                        if !check_current_slide(&vec_slides) { continue; }

                        // TODO: HACK: FIND A BETTER WAY
                        let kind = &cmd_list[2];

                        let mut just = Justification::CENTER;
                        match kind.as_ref()
                        {
                            // TODO: forced to be small case for now
                            "left" =>
                            {
                                just = Justification::LEFT;
                            }
                            "right" =>
                            {
                                just = Justification::RIGHT;
                            }
                            "center" =>
                            {
                                just = Justification::CENTER;
                            }
                            _ =>
                            {
                                println!("Error, unknown justification: {}, (valid options are 'left', 'right' and 'center')", kind);
                            }
                        }
                        current_text_state.justification = just;
                    }
                    /*
                    "justify" => {
                        // start JAI
                        kind, rest := break_by_spaces(rhs);
                        if rest {
                            logprint(agent, "Junk at end of line: ");
                            continue;
                        }

                        using Justification;
                        just := CENTER;

                        if kind == {
                            case "left"; just = LEFT;
                            case "right"; just = RIGHT;
                            case "center"; just = CENTER;
                            case;
                            logprint(agent, "Error at line: Unknown justification, (valid options are 'left', 'right' and 'center')")
                        }

                        if current_slide {
                            current_text_state.justification = just;
                        } else {
                            logprint(agent, "Error in line %: Got a justification but didnt start a slide yet");
                            return null;
                        }
                        // end JAI
                    },
                    */
                    "y" => {
                        if !check_current_slide(&vec_slides) { continue; }

                        current_text_state.y_coordinate = cmd_list[2].parse().unwrap();
                    },
                    _ => {
                        println!("Command not implemented: {}", cmd_list[1]);
                    },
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

fn init_slideshow() -> SlideShow
{
    let mut vec_slides = Vec::new();
    let mut slide_show = SlideShow {
        slides: vec_slides,
    };

    load_slideshow_from_file(SHOW_PATH.to_string(), &mut slide_show);

    return slide_show;
}

fn check_current_slide(vec_slides: &Vec<Slide>) -> bool
{
    if vec_slides.is_empty()
    {
        println!("Error in line <>: Got a slide or text property, but we haven't started a slide yet");
        return false;
    }
    return true;
}
