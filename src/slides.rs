use std::io::prelude::*;
use std::io::BufReader;
use std::fs::File;
use std::collections::HashMap;
use std::fmt;

const DEFAULT_FONT_SIZE: u32 = 10;
const PI: f32 = 3.141592653589793238;

#[derive(Clone)]
struct SlideText
{
    text: std::string::String,
    text_color: [f32; 4],
    left_margin: f32,
    right_margin: f32,
    x_coordinate: f32,
    y_coordinate: f32,
    justification: Justification,
    font_size: u32,
    font_name: String,
    line_spacing_factor: f32,
}

// NOTE: rectangle is just a SlideImage with no image_name
#[derive(Clone)]
struct SlideImage
{
    image_name: String,
    position: [f32; 2], // TODO: maybe Use mint::Vector2 { x: 1.0, y: 1.0 }
    other_pos: mint::Point2<f32>, // other_pos: width and height of rectangle
    scale_color: [f32; 4],
    scale: f32,
    border_color: [f32; 4],
    border_width: f32,
    rotation: f32, // this stored as radian
}

#[derive(Clone)]
struct Slide
{
    background_color: [f32; 4],
    visible: bool,
    left_margin: f32,
    right_margin: f32,
    images: Vec<SlideImage>,
    texts: Vec<SlideText>, // TODO(@rudra): This should be SlideItem, and SlideText and SlideImage will inherit it
    // font_asset_name_to_pointer: Table(String, *Dynamic_Font),
}

struct SlideShow
{
    slides: Vec<Slide>,     // @Rename: These are only the slides that will be shown
    // all_slides: Vec<Slide>, // all slides in the template, incl templates, not displayed, NOT
    // GOING THIS WAY BECAUSE OF THE BORROW CHECKER
    font_short_name_to_asset_name: HashMap<String, String>,
    texture_name_table:            HashMap<String, String>,
    style_table:                   HashMap<String, SlideText>,
    slide_name_to_vec_id:          HashMap<String, usize>,
    // slide_name_table:              HashMap<String, Slide>,
    variables_table:               HashMap<String, f32>,

    aspect_ratio_set_by_user: bool,
    aspect_ratio_x: f32,
    aspect_ratio_y: f32,
}

#[derive(Copy, Clone)]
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
            left_margin: 0.1,
            right_margin: 0.1,
            x_coordinate: 0.5,
            y_coordinate: 0.5,
            justification: Justification::CENTER,
            font_size: DEFAULT_FONT_SIZE,
            font_name: "".to_string(),
            line_spacing_factor: 1.0,
        }
    }
}

impl Default for SlideImage {
    fn default() -> SlideImage {
        SlideImage {
            image_name: "".to_string(),
            position: [0.0, 0.0],
            other_pos: mint::Point2 {x: 0.0, y: 0.0},
            scale_color: [1.0, 1.0, 1.0, 1.0],
            scale: 100.0,
            border_color: [0.0, 0.0, 0.0, 0.0],
            border_width: 0.0,
            rotation: 0.0,
        }
    }
}

impl Default for Slide {
    fn default() -> Slide {
        Slide {
            background_color: [0.0, 0.0, 0.0, 1.0],
            visible: true,
            texts: Vec::new(),
            images: Vec::new(),
            left_margin: 0.1,
            right_margin: 0.1, // -1 => unspecified ?
        }
    }
}

impl fmt::Display for SlideImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: Color not drawn
        write!(f, "(image_name: {}, x: {}, y: {}, scale: {}, scale_color: {}, {}, {}, {}, rotation: {}, border_width: {}, border_color: ({}, {}, {}, {}))",
        self.image_name, self.position[0], self.position[1], self.scale, self.scale_color[0],
        self.scale_color[1], self.scale_color[2], self.scale_color[3],
        self.rotation,
        self.border_width,
        self.border_color[0], self.border_color[1], self.border_color[2], self.border_color[3]
        )
    }
}

impl fmt::Display for SlideText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(text: {}, y: {}, font: {}, font_size: {})", self.text, self.y_coordinate, self.font_name, self.font_size)
    }
}

impl fmt::Display for Slide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(l_margin: {}, r_margin: {}, len(texts): {})", self.left_margin, self.right_margin, self.texts.len())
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
    slide_text.font_name = default_slide_text.font_name;
    slide_text.font_size = default_slide_text.font_size;
    slide_text.line_spacing_factor = default_slide_text.line_spacing_factor;

    return slide_text;
}

fn copy_slide(source: &SlideText, dest: &mut SlideText)
{
    dest.text = source.text.parse().unwrap();
    dest.text_color = source.text_color;
    dest.x_coordinate = source.x_coordinate;
    dest.y_coordinate = source.y_coordinate;
    dest.justification = source.justification;
    dest.font_size = source.font_size;
    dest.line_spacing_factor = source.line_spacing_factor;
}

fn make_text(s: String, state: &SlideText) -> SlideText
{
    let slide_text = SlideText {
        text: s,
        text_color: state.text_color,
        left_margin: state.left_margin,
        right_margin: state.right_margin,
        x_coordinate: state.x_coordinate,
        y_coordinate: state.y_coordinate,
        justification: state.justification,
        font_size: state.font_size,
        font_name: state.font_name.parse().unwrap(),
        line_spacing_factor: state.line_spacing_factor,
    };
    return slide_text;
}

fn read_color_alpha_optional(cmd_list: &mut Vec<String>) -> (bool, [f32; 4])
{
    if cmd_list.len() < 3 {
        logprint("read_color_alpha_optional", 1, &format!("Failed to read color vector"));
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
    let mut defining_style_name : String = "".to_string(); // TODO: Verify String vs &str
    reset_to_defaults(&mut current_text_state);

    // println!("doing");
    // let font = File::open("src/photo_sign.ttf");
    // // let font = File::open("C:\\Users\\rudra\\Downloads\\Fonts\\photograph_signature\\photo_sign.ttf");
    // println!("{:?}", font);
    // println!("done");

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
            if command.starts_with('#') { continue; }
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
                        if !defining_style_name.is_empty() {
                            logprint("load_slideshow", 1, &format!("Attempt to start a new slide while defining a style. (Missing :end_style for {}).", defining_style_name));
                            define_style(slide_show, &current_text_state, defining_style_name);
                            defining_style_name = "".to_string();
                        }

                        let mut slide_name = "".to_string();
                        let mut visibility : bool = true;
                        if cmd_list.len() > 2 {
                            let attempted_slide_name = &cmd_list[2];
                            if (cmd_list.len() > 3) {
                                let visibility_name = &cmd_list[3];

                                match visibility_name.as_ref()
                                {
                                    "yes" =>
                                    {
                                        visibility = true;
                                    },
                                    "no" =>
                                    {
                                        visibility = false;
                                    },
                                    _ =>
                                    {
                                        logprint("load_slideshow", 1, &format!("Unrecognized visibility type: {}. Valid options are 'yes', 'no' and leaving it blank", visibility_name));
                                    }
                                }
                            }

                            if slide_show.slide_name_to_vec_id.contains_key(attempted_slide_name)
                            {
                                logprint("load_slideshow", 1, &format!("Attempted to redefine slide {}", attempted_slide_name));
                            }
                            else
                            {
                                slide_name = attempted_slide_name.to_string();
                            }
                        }

                        let mut slide : Slide = Default::default();
                        slide_index = slide_index + 1;
                        // slide_show.all_slides.push(slide);
                        if !visibility  { slide.visible = false; } // TODO: Set slide.visibility = false;
                        vec_slides.push(slide);

                        if !slide_name.is_empty()
                        {
                            let _name = slide_name.clone();
                            slide_show.slide_name_to_vec_id.insert(slide_name, vec_slides.len() - 1);
                            // TODO: THIS IS WRONG, DON'T COPY, STORE REF, WE ARE SAVING EMPTY
                            // SLIDE
                            // slide_show.slide_name_table.insert(slide_name.clone(), slide.clone());
                        }

                        reset_to_defaults(&mut current_text_state);
                    },
                    "background" => {
                        if !check_slide_property(&vec_slides, line_number) { continue; }

                        let (success, color) = read_color_alpha_optional(&mut cmd_list[2..].to_vec());
                        // TODO: This breaks for visible = false since
                        vec_slides[slide_index - 1].background_color = color;
                    },
                    "text_color" => {
                        if !check_text_property(&vec_slides, &defining_style_name, line_number) { continue; }

                        let (success, color) = read_color_alpha_optional(&mut cmd_list[2..].to_vec());
                        current_text_state.text_color = color;
                    },
                    "aspect" => {
                        if slide_show.aspect_ratio_set_by_user
                        {
                            logprint("int_slideshow", 1, &format!("Aspect ratio already set by user"));
                            continue;
                        }

                        if cmd_list.len() > 4
                        {
                            logprint("int_slideshow", 1, &format!("Junk at end of line: {}", line_number));
                            continue;
                        }

                        let ax: f32 = cmd_list[2].parse().unwrap();

                        if ax <= 0.0
                        {
                            logprint("int_slideshow", 1, &format!("Invalid value of Aspect ratio"));
                            continue;
                        }

                        let ay: f32 = cmd_list[3].parse().unwrap();

                        if ay <= 0.0
                        {
                            logprint("int_slideshow", 1, &format!("Invalid value of Aspect ratio"));
                            continue;
                        }

                        slide_show.aspect_ratio_set_by_user = true;
                        slide_show.aspect_ratio_x = ax;
                        slide_show.aspect_ratio_y = ay;
                    },
                    "size" => {
                        if !check_text_property(&vec_slides, &defining_style_name, line_number) { continue; }

                        current_text_state.font_size = cmd_list[2].parse().unwrap();
                        if (current_text_state.font_size <= 0)
                        {
                            current_text_state.font_size = DEFAULT_FONT_SIZE;
                            println!("ERROR: Invalid font size: {}", cmd_list[2]);
                        }
                    },
                    "justify" => {
                        if !check_text_property(&vec_slides, &defining_style_name, line_number) { continue; }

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
                        if !check_text_property(&vec_slides, &defining_style_name, line_number) { continue; }

                        current_text_state.y_coordinate = cmd_list[2].parse().unwrap();
                    },
                    "rect_screen_coords" => {
                        if !check_text_property(&vec_slides, &defining_style_name, line_number) { continue; }

                        let mut slide_image = parse_image_properties(slide_show, cmd_list.clone());

                        vec_slides[slide_index - 1].images.push(slide_image);
                    },
                    "image" => {
                        if !check_text_property(&vec_slides, &defining_style_name, line_number) { continue; }

                        let use_image_name = &cmd_list[2];
                        if !slide_show.texture_name_table.contains_key(use_image_name)
                        {
                            logprint("load_slideshow", 1, &format!("Image not defined: {}", use_image_name));
                        }

                        let asset_name = slide_show.texture_name_table[use_image_name].clone();

                        let mut slide_image = parse_image_properties(slide_show, cmd_list.clone());
                        slide_image.image_name = asset_name;

                        vec_slides[slide_index - 1].images.push(slide_image);
                    },
                    "load_image" => {
                        let short_name = &cmd_list[2];
                        let asset_name = &cmd_list[3];

                        if slide_show.texture_name_table.contains_key(short_name)
                        {
                            let desc = format!("line {}: Re-declaration of image: {}", line_number, short_name);
                            logprint("load_image", 1, &desc);
                            continue;
                        }
                        // TODO: Load and save the font in the MainState?
                        slide_show.texture_name_table.insert(short_name.to_string(), asset_name.to_string());
                        // test code
                        /*
                        map = find(catalog, asset_name);

                        if !map {
                            println!("Didn't find");
                            continue;
                        }

                        dummy, found = table_find(texture_name_table, short_name);
                        if found {
                            println!("Re-define image <short_name>");
                        }

                        table_add(texture_name_table, short_name.clone(), asset_name.clone());
                        */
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
                        if !check_text_property(&vec_slides, &defining_style_name, line_number) { continue; }

                        let font_name = &cmd_list[2];
                        let mut font_asset_name = "KarminaBoldItalic.otf";
                        if slide_show.font_short_name_to_asset_name.contains_key(font_name) {
                            font_asset_name = &slide_show.font_short_name_to_asset_name[font_name];
                        }
                        else {
                            logprint("load_slideshow", 1, &format!("undefined font: {}; Using default", font_name));
                        }
                        current_text_state.font_name = font_asset_name.to_string();
                    },
                    "style" => {
                        if !slide_show.style_table.contains_key(&cmd_list[2])
                        {
                            logprint("load_slideshow", 1, &format!("Attempt to use undefined style: {}", cmd_list[2]));
                            continue;
                        }

                        let state = slide_show.style_table[&cmd_list[2]].clone();
                        copy_slide(&state, &mut current_text_state);
                    },
                    "begin_style" => {
                        if !defining_style_name.is_empty() {
                            logprint("begin_style", 1, &format!("Already defining style name: {}", defining_style_name));
                            define_style(slide_show, &current_text_state, defining_style_name);
                            defining_style_name = "".to_string();
                        }

                        // free_string(defining_style_name);
                        // let tests :Result<String, std::convert::Infallible> = cmd_list[2].parse();
                        defining_style_name = cmd_list[2].parse().unwrap();
                    },
                    "end_style" => {
                        if cmd_list.len() > 2 {
                            logprint("load_slideshow", 1, &format!("Junk at end of line {}", line_number));
                        }
                        // TODO: if (cmd_list[3].present?) { "Junk at end of line" }

                        if !defining_style_name.is_empty() {
                            // end_style(*defining_style_name);
                            define_style(slide_show, &current_text_state, defining_style_name);
                            defining_style_name = "".to_string();
                            // TODO: reset_to_defaults() ??
                        }
                        else {
                            logprint("load_slideshow", 1, &format!("'end_style' without a matching 'begin_style'"));
                        }
                    },
                    "line_factor" => {
                        if cmd_list.len() < 2
                        {
                            logprint("load_slideshow", 1, &format!("line_factor value not provided. Use=> : line_factor 0.5"));
                            continue;
                        }
                        if cmd_list.len() > 3
                        {
                            logprint("load_slideshow", 1, &format!("Line: {}: Junk at end of line", line_number));
                            continue;
                        }
                        let line_multiplier = cmd_list[2].parse().unwrap();
                        current_text_state.line_spacing_factor = line_multiplier;
                        // vec_slides[slide_index - 1].left_margin = margin;
                    },
                    "left_margin" => {
                        if cmd_list.len() < 2
                        {
                            logprint("load_slideshow", 1, &format!("left_margin value not provided. Use=> : left_margin 0.5"));
                            continue;
                        }
                        if cmd_list.len() > 3
                        {
                            logprint("load_slideshow", 1, &format!("Line: {}: Junk at end of line", line_number));
                            continue;
                        }
                        let margin = cmd_list[2].parse().unwrap();
                        current_text_state.left_margin = margin;
                        // vec_slides[slide_index - 1].left_margin = margin;
                    },
                    "right_margin" => {
                        if cmd_list.len() < 2
                        {
                            logprint("load_slideshow", 1, &format!("right_margin value not provided. Use=> : left_margin 0.5"));
                            continue;
                        }
                        if cmd_list.len() > 3
                        {
                            logprint("load_slideshow", 1, &format!("Line: {}: Junk at end of line", line_number));
                            continue;
                        }
                        let margin = cmd_list[2].parse().unwrap();
                        current_text_state.right_margin = margin;
                        // vec_slides[slide_index - 1].right_margin = margin;
                    },
                    /*
                    "blank" => {
                        if !check_slide_property(&vec_slides, line_number) { continue; }
                        current_text_state = add_line_to_slide(&mut vec_slides, slide_index, current_text_state, format!(""), line_number);
                    },
                    */
                    "use_slide" => {
                        if !check_slide_property(&vec_slides, line_number) { continue; }
                        let use_slide_name = &cmd_list[2];
                        if slide_show.slide_name_to_vec_id.contains_key(use_slide_name)
                        {
                            let vec_id = slide_show.slide_name_to_vec_id[use_slide_name];
                            let original_visibility = vec_slides[slide_index - 1].visible;
                            vec_slides[slide_index - 1] = vec_slides[vec_id].clone();
                            vec_slides[slide_index - 1].visible = original_visibility;
                        }
                        else
                        {
                            logprint("load_slideshow", 1, &format!("Style not defined: {}", use_slide_name));
                        }
                        // let slide = vec_slides[]
                    },
                    "var" => {
                        if cmd_list.len() != 4
                        {
                            logprint("init_slideshow", 1, &format!("Line: {}, wrong number of args, `usage: : var 50.0`", line_number));
                        }

                        let name = &cmd_list[2];

                        if slide_show.variables_table.contains_key(name)
                        {
                            logprint("init_slideshow", 1, &format!("Line: {}: Attempt to re-declare variable {}.", line_number, name));
                            continue;
                        }

                        let value:f32;

                        let var_declare_result = string_to_float(slide_show, cmd_list[3].clone());
                        if var_declare_result.is_ok()
                        {
                            value = var_declare_result.unwrap();
                        }
                        else
                        {
                            logprint("init_slideshow", 1, &format!("Line: {}: Unable to parse variable value: {}", line_number, cmd_list[3]));
                            continue;
                        }

                        slide_show.variables_table.insert(name.to_string(), value);
                        /*
                         * TODO: Delete
                        println!("sda: {:?}", string_to_float(slide_show, "$x0".to_string()));
                        println!("sda: {:?}", string_to_float(slide_show, "$x1".to_string()));
                        println!("sda: {:?}", string_to_float(slide_show, ".1".to_string()));
                        */
                    },
                    _ => {
                        logprint("load_slideshow", 1, &format!("Command not implemented: {}", cmd_list[1]));
                    },
                }
            }
            else
            {
                if (command.starts_with('\\'))
                {
                    command = command[1..].to_string();
                }
                current_text_state = add_line_to_slide(&mut vec_slides, slide_index, current_text_state, format!("{}", &command), line_number);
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
        texture_name_table: HashMap::new(),
        style_table: HashMap::new(),
        slide_name_to_vec_id: HashMap::new(),
        variables_table: HashMap::new(),
        aspect_ratio_set_by_user: false,
        aspect_ratio_x: 16.0,
        aspect_ratio_y: 9.0,
    };

    load_slideshow_from_file(SHOW_PATH.to_string(), &mut slide_show);
    logprint("init_slideshow", 0, "Slideshow loaded successfully.");

    return slide_show;
}

fn check_slide_property(vec_slides: &Vec<Slide>, line_number: i32) -> bool
{
    if vec_slides.is_empty()
    {
        let desc = format!("Line {}: Got a slide or text property, but we haven't started a slide yet", line_number);
        logprint("load_slideshow", 1, &desc);
        // println!("Error in line {}: Got a slide or text property, but we haven't started a slide yet", line_number);
        return false;
    }
    return true;

    /*
     * TODO: why do we need the vector? Why not pass the current_slide?
     * JAI
     * if !slide { logprint("error"); return false; } return true;
     */
}

fn check_text_property(vec_slides: &Vec<Slide>, define_style: &str, line_number: i32) -> bool
{
    if (vec_slides.is_empty() && define_style.is_empty())
    {
        let desc = format!("Line {}: Got a slide or text property, but we haven't started a slide or style yet", line_number);
        logprint("load_slideshow", 1, &desc);
        return false;
    }
    return true;
}

fn define_style(show: &mut SlideShow, state: &SlideText, name: String)
{
    // table = show.style_table;
    // @Speed: Do we need to do contains_key and then get?
    // Can it be done in once?
    if show.style_table.contains_key(&name) {
        logprint("define_style", 1, &format!("Attempt to re-declare style: {}", name));
        return;
    }

    let state_copy: SlideText = SlideText {
        text: state.text.parse().unwrap(),
        text_color: state.text_color,
        left_margin: state.left_margin,
        right_margin: state.right_margin,
        x_coordinate: state.x_coordinate,
        y_coordinate: state.y_coordinate,
        justification: state.justification,
        font_size: state.font_size,
        font_name: state.font_name.parse().unwrap(), // TODO: Use clone() instead everywhere
        line_spacing_factor: state.line_spacing_factor,
    };

    show.style_table.insert(name, state_copy.clone());
}

fn add_line_to_slide(vec_slides: &mut Vec<Slide>, slide_index: usize, mut current_text_state: SlideText, text: String, line_number: i32) -> SlideText
{
    if (vec_slides.len() > 0)
    {
        let slide_text = make_text(text, &current_text_state);
        vec_slides[slide_index - 1].texts.push(slide_text);

        // TODO: Hack: font_spacing / WINDOW_Y
        let delta_y = (current_text_state.font_size as f32 * 0.01) * current_text_state.line_spacing_factor;
        current_text_state.y_coordinate += delta_y;
    }
    else
    {
        logprint("load_slideshow", 1, &format!("Line: {}: Found text for slide, but we haven't started a slide yet!", line_number));
    }

    return current_text_state;
}

fn parse_image_properties(show: &mut SlideShow, mut command_list: Vec<String>) -> SlideImage
{
    let mut slide_image: SlideImage = Default::default();

    // TODO: Removing : image <image_name>
    // handle errors
    command_list.remove(0); // remove ":"
    let slide_type = command_list[0].clone();
    command_list.remove(0); // remove "image" or "rect_screen_coords"
    if slide_type == "image" { command_list.remove(0); } // remove image name if image

    while(command_list.len() > 0)
    {
        let command = &command_list[0].clone();
        command_list.remove(0);
        match command.as_ref()
        {
            "pos" => {
                // x coordinate
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: pos: x_coordinate not provided"));
                }

                let mut result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("X coord not invalid"));
                    continue;
                }
                let x_coordinate : f32 = result.unwrap();
                command_list.remove(0);

                // y coordinate
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: y_coordinate not provided"));
                }
                result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    continue;
                }
                let y_coordinate : f32 = result.unwrap();
                command_list.remove(0);
                slide_image.position = [x_coordinate, y_coordinate];
            },
            "other_pos" => {
                // x coordinate
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: other_pos: x_coordinate not provided"));
                }

                let mut result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("X coord not invalid"));
                    continue;
                }
                let other_pos_x : f32 = result.unwrap();
                command_list.remove(0);

                // y coordinate
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: other_pos_y not provided"));
                }
                result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    continue;
                }
                let other_pos_y : f32 = result.unwrap();
                command_list.remove(0);
                slide_image.other_pos = mint::Point2 {x: other_pos_x, y: other_pos_y};
            },
            "scale" => {
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: scale value not provided"));
                }

                if let Ok(scale) = string_to_float(show, command_list[0].clone())
                {
                    slide_image.scale = scale;
                }
                command_list.remove(0);
            },
            "border_width" => {
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: scale value not provided"));
                }
                if let Ok(border_width) = string_to_float(show, command_list[0].clone())
                {
                    slide_image.border_width = border_width;
                }
                command_list.remove(0);
            },
            "border_color" => {
                let (mut r, mut g, mut b, mut a) = (1.0, 1.0, 1.0, 1.0);

                // r
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: color r not provided"));
                }

                let mut result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("R value not provided"));
                    continue;
                }
                r = result.unwrap();
                command_list.remove(0);

                // g
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: color g not provided"));
                }

                result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("G value not provided"));
                    continue;
                }
                g = result.unwrap();
                command_list.remove(0);

                // b
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: color b not provided"));
                }

                result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("B value not provided"));
                    continue;
                }
                b = result.unwrap();
                command_list.remove(0);

                // alpha
                if !(command_list.len() == 0)
                {
                    let alpha_present = command_list[0].parse::<f32>().is_ok();
                    if alpha_present
                    {
                        a = string_to_float(show, command_list[0].clone()).unwrap();
                        command_list.remove(0);
                    }
                }
                slide_image.border_color = [r, g, b, a];
            },
            "scale_color" => {
                let (mut r, mut g, mut b, mut a) = (1.0, 1.0, 1.0, 1.0);

                // r
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: color r not provided"));
                }

                let mut result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("R value not provided"));
                    continue;
                }
                r = result.unwrap();
                command_list.remove(0);

                // g
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: color g not provided"));
                }

                result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("G value not provided"));
                    continue;
                }
                g = result.unwrap();
                command_list.remove(0);

                // b
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: color b not provided"));
                }

                result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("B value not provided"));
                    continue;
                }
                b = result.unwrap();
                command_list.remove(0);

                // alpha
                if !(command_list.len() == 0)
                {
                    let alpha_present = command_list[0].parse::<f32>().is_ok();
                    if alpha_present
                    {
                        a = string_to_float(show, command_list[0].clone()).unwrap();
                        command_list.remove(0);
                    }
                }
                slide_image.scale_color = [r, g, b, a];
            },
            "rotation" => {
                // TODO: Rotate around center?
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: crop left not provided"));
                }

                let mut result = string_to_float(show, command_list[0].clone());
                if !result.is_ok()
                {
                    logprint("image_parse", 1, &format!("Invalid rotation"));
                    continue;
                }
                let degree: f32 = result.unwrap();
                command_list.remove(0);

                slide_image.rotation = degree * (PI / 180.0);
            },
            "crop" => {
                // TODO: Implement variables: string_to_float
                let (mut left, mut right, mut top, mut bottom) = (0.0, 0.0, 0.0, 0.0);

                // left
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: crop left not provided"));
                }
                left = command_list[0].parse().unwrap();
                command_list.remove(0);

                // right
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: crop right not provided"));
                }
                right = command_list[0].parse().unwrap();
                command_list.remove(0);

                // bottom
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: bottom value not provided"));
                }
                bottom = command_list[0].parse().unwrap();
                command_list.remove(0);

                // top
                if command_list.len() == 0
                {
                    logprint("load_slideshow", 1, &format!("image: top value not provided"));
                }
                top = command_list[0].parse().unwrap();
                command_list.remove(0);

                println!("Crop is not implemented though :jebated");
            },
            _ => {
                logprint("image_property", 1, &format!("Unknown image property: {}", command));
            },
        }
    }
    return slide_image;
}

const PRECEDENCE_MULTIPLY   : i8 = 2;
const PRECEDENCE_ADD        : i8 = 1;
const PRECEDENCE_NONE       : i8 = 0;

fn string_to_float(show: &mut SlideShow, value_string: String) -> Result<f32, String>
{
    let (result, success, more_expression) = parse_expression(show, value_string, PRECEDENCE_NONE);
    if !success
    {
        return Err(format!("string_to_float: Junk at end of line: {}", more_expression));
    }
    Ok(result)
}

// TODO: 1-1+1 should be 1 and not -1
fn parse_expression(show: &mut SlideShow, value_string: String, precedence: i8) -> (f32, bool, String)
{
    let mut value: f32;
    let mut rest_of_expression: String = "".to_string();

    if value_string.starts_with('$')
    {
        // if the first operand is a variable, get it's value
        // from show.variables_table
        let expression = &value_string[1..];

        let (variable_name, _rest_of_expression) = get_variable_name(expression.to_string());
        rest_of_expression = _rest_of_expression;

        if show.variables_table.contains_key(&variable_name)
        {
            value = show.variables_table[&variable_name];
        }
        else
        {
            let err = format!("variable not declared: {}", variable_name);
            logprint("parse_expression", 1, &err);
            return (0.0, false, rest_of_expression);
        }
    }
    else
    {
        // if not, get the first constant in the expression
        let (float_val, _rest_of_expression) = get_float_value(value_string.to_string());
        rest_of_expression = _rest_of_expression;
        if float_val.parse::<f32>().is_ok()
        {
            value = float_val.parse().unwrap();
        }
        else
        {
            let err = format!("Failed to parse string to float: {}", float_val);
            logprint("parse_expression", 1, &err);
            return (0.0, false, rest_of_expression);
        }
    }

    while !rest_of_expression.is_empty()
    {
        let subexpression = &rest_of_expression[1..];
        match rest_of_expression.chars().nth(0)
        {
            None => logprint("parse_expression", 1, &format!("Failed to get next operator for: {}", rest_of_expression)),
            Some(next_operator) => {

                // precedence is checked to avoid confusion in
                // case of
                // $x*1+$y
                // which should be ($x * 1) + $y
                // and not $x * (1 + $y)
                let mut next_precedence = PRECEDENCE_MULTIPLY;
                // * and / are of same precedence
                if (next_operator == '+' || next_operator == '-')
                {
                    next_precedence = PRECEDENCE_ADD;
                }

                if next_precedence < precedence
                {
                    return (value, true, rest_of_expression);
                }

                // if there is any decrease in precedence in the subexpression,
                // that will be returned.
                // Ex: $x*1+$y will return ($x * 1), "+$y"
                let (subresult, success, more_expression) = parse_expression(show, subexpression.to_string(), next_precedence);
                if !success
                {
                    let err = format!("Failed to parse sub-expression: {}: {:?}", subexpression, subresult);
                    logprint("parse_expression", 1, &err);
                    return (0.0, false, rest_of_expression);
                }

                if next_operator == '+'
                {
                    value += subresult;
                }
                else if next_operator == '-'
                {
                    value -= subresult;
                }
                else if next_operator == '*'
                {
                    value *= subresult;
                }
                else if next_operator == '/'
                {
                    if subresult != 0.0
                    {
                        value /= subresult;
                    }
                    else
                    {
                        logprint("parse_expression", 1, &format!("Division by zero: {}", rest_of_expression));
                    }
                }
                else
                {
                    logprint("parse_expression", 1, &format!("Unknown operator: {}", next_operator));
                }
                rest_of_expression = more_expression;
            },
        }

    }
    return (value, true, "".to_string());
}

fn is_identifier_character(ch: char) -> bool
{
    if (ch.is_alphabetic()) { return true; }
    if (ch.is_digit(10)) { return true; }
    if (ch == '_') { return true; }
    return false;
}

// input = "x0+$y0+$h"
// output = "x0", "+$y0+$h"
fn get_variable_name(expression: String) -> (String, String)
{
    for (i, c) in expression.chars().enumerate()
    {
        if !is_identifier_character(c)
        {
            let x1 = &expression[..i];
            let x2 = &expression[i..];
            return (x1.to_string(), x2.to_string());
        }
    }

    return (expression, "".to_string());
}

fn get_float_value(expression: String) -> (String, String)
{
    for (i, c) in expression.chars().enumerate()
    {
        if !(c.is_digit(10) || c == '.' || (c == '-' && i == 0))
        {
            let x1 = &expression[..i];
            let x2 = &expression[i..];
            return (x1.to_string(), x2.to_string());
        }
    }

    return (expression, "".to_string());
}

/*
fn end_style(name: &str)
{
    define_style(slide_show, &current_text_state, defining_style_name);
    defining_style_name = "".to_string();
}
*/

// test stuff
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
