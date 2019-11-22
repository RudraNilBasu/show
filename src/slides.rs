use std::io::prelude::*;
use std::io::BufReader;
use std::fs::File;
use std::collections::HashMap;

const DEFAULT_FONT_SIZE: u32 = 10;

struct SlideText
{
    text: std::string::String,
    text_color: [f32; 4],
    x_coordinate: f32,
    y_coordinate: f32,
    justification: Justification,
    font_size: u32,
    font_name: String,
}

struct Slide
{
    background_color: [f32; 4],
    left_margin: i32,
    right_margin: i32,
    texts: Vec<SlideText>, // TODO(@rudra): This should be SlideItem, and SlideText and SlideImage will inherit it
    // font_asset_name_to_pointer: Table(String, *Dynamic_Font),
}

struct SlideShow
{
    slides: Vec<Slide>,
    font_short_name_to_asset_name: HashMap<String, String>,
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
            font_name: "KarminaBoldItalic.otf".to_string(),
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
    let default_slide_text: SlideText = Default::default();
    slide_text.text = default_slide_text.text;
    slide_text.text_color = default_slide_text.text_color;
    slide_text.x_coordinate = default_slide_text.x_coordinate;
    slide_text.y_coordinate = default_slide_text.y_coordinate;
    slide_text.justification = default_slide_text.justification;
    slide_text.font_size = default_slide_text.font_size;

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
        font_name: state.font_name.as_str().to_string(), // WTF?????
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

    println!("doing");
    let font = File::open("src/photo_sign.ttf");
    // let font = File::open("C:\\Users\\rudra\\Downloads\\Fonts\\photograph_signature\\photo_sign.ttf");
    println!("{:?}", font);
    println!("done");

    let f = File::open(full_path)?;
    let mut reader = BufReader::new(f);
    let mut line_number : i32 = 0;

    for line in reader.lines() {
        line_number = line_number + 1;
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
                        let slide : Slide = Default::default();
                        slide_index = slide_index + 1;
                        vec_slides.push(slide);
                        reset_to_defaults(&mut current_text_state);
                    },
                    "background" => {
                        if !check_current_slide(&vec_slides, line_number) { continue; }

                        let (success, color) = read_color_alpha_optional(&mut cmd_list[2..].to_vec());
                        vec_slides[slide_index - 1].background_color = color;
                    },
                    "text_color" => {
                        if !check_current_slide(&vec_slides, line_number) { continue; }

                        let (success, color) = read_color_alpha_optional(&mut cmd_list[2..].to_vec());
                        current_text_state.text_color = color;
                    },
                    "size" => {
                        if !check_current_slide(&vec_slides, line_number) { continue; }

                        // TODO: font_size <= 0
                        current_text_state.font_size = cmd_list[2].parse().unwrap();
                        if (current_text_state.font_size <= 0)
                        {
                            current_text_state.font_size = DEFAULT_FONT_SIZE;
                            println!("ERROR: Invalid font size: {}", cmd_list[2]);
                        }
                    },
                    "justify" => {
                        if !check_current_slide(&vec_slides, line_number) { continue; }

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
                        if !check_current_slide(&vec_slides, line_number) { continue; }

                        current_text_state.y_coordinate = cmd_list[2].parse().unwrap();
                    },
                    "declare_font" => {
                        let short_name = &cmd_list[2];
                        let asset_name = &cmd_list[3];
                        if slide_show.font_short_name_to_asset_name.contains_key(short_name)
                        {
                            let desc = format!("line {}: Re-declaration of font name: {}", line_number, short_name);
                            logprint("declare_font", 1, &desc);
                            continue;
                        }
                        // TODO: Should we just store the ref instead?
                        slide_show.font_short_name_to_asset_name.insert(short_name.to_string(), asset_name.to_string());
                    },
                    "font" => {
                        if !check_current_slide(&vec_slides, line_number) { continue; }

                        let font_name = &cmd_list[2];
                        let mut font_asset_name = "KarminaBoldItalic.otf";
                        if slide_show.font_short_name_to_asset_name.contains_key(font_name) {
                            font_asset_name = &slide_show.font_short_name_to_asset_name[font_name];
                        }
                        current_text_state.font_name = font_asset_name.to_string();
                        println!("{}, {}", font_name, font_asset_name);
                    }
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
        font_short_name_to_asset_name: HashMap::new(),
    };

    load_slideshow_from_file(SHOW_PATH.to_string(), &mut slide_show);

    return slide_show;
}

fn check_current_slide(vec_slides: &Vec<Slide>, line_number: i32) -> bool
{
    if vec_slides.is_empty()
    {
        let desc = format!("Error in line {}: Got a slide or text property, but we haven't started a slide yet", line_number);
        logprint("load_slideshow", 1, &desc);
        // println!("Error in line {}: Got a slide or text property, but we haven't started a slide yet", line_number);
        return false;
    }
    return true;
}

struct Dad
{
    texts: Vec<Children>,
}

struct Children
{
    // age: u8,
}

struct Son
{
    child: Children,
}

fn test()
{
    let child_1 = &mut Children {};
    let son_1 = &mut Son { child: Children {} };
    let mut dads_slides = Vec::new();
    dads_slides.push(child_1);
    dads_slides.push(&mut son_1.child);
}
