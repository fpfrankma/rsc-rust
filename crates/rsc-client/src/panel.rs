//! The small widget toolkit behind the login screens, chat box and lists.

use crate::{game::Key, surface::{Surface, rgb}};

/// Slots of the scroll bar, corner and arrow pictures.
pub const PICTURES: usize = 2100;

const TYPEABLE: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!\"\u{a3}$%^&*()-_=+[{]};:'@#~,<.>/?\\| ";

pub fn typeable(c: char) -> bool {
    TYPEABLE.contains(c)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text,
    Background,
    /// Lines of text that scroll.
    Log,
    /// Typed text that starts at the left.
    LeftInput,
    Input,
    /// A scrolling list whose lines can be picked.
    List,
    Button,
    RoundedBox,
    Picture(usize),
}

#[derive(Debug, Clone)]
struct Control {
    kind: Kind,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    font: usize,
    white: bool,
    masked: bool,
    text: String,
    /// Most characters of an input or lines of a list.
    limit: usize,
    lines: Vec<String>,
    scroll: i32,
    hovered: Option<usize>,
    selected: Option<usize>,
    dragging: bool,
    clicked: bool,
    shown: bool,
}

impl Control {
    fn new(kind: Kind, x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            kind, x, y, width, height, font: 0, white: false, masked: false, text: String::new(), limit: 0,
            lines: Vec::new(), scroll: 0, hovered: None, selected: None, dragging: false, clicked: false, shown: true,
        }
    }

    fn centred(kind: Kind, x: i32, y: i32, width: i32, height: i32) -> Self {
        Self::new(kind, x - width / 2, y - height / 2, width, height)
    }

    fn colour(&self) -> i32 {
        if self.white { 0xffffff } else { 0 }
    }

    fn is_input(&self) -> bool {
        matches!(self.kind, Kind::Input | Kind::LeftInput)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Panel {
    controls: Vec<Control>,
    focus: Option<usize>,
    mouse_x: i32,
    mouse_y: i32,
    pressed: i32,
    held: i32,
}

impl Panel {
    pub fn new() -> Self {
        Self::default()
    }

    fn add(&mut self, control: Control) -> usize {
        self.controls.push(control);
        self.controls.len() - 1
    }

    pub fn add_text(&mut self, x: i32, y: i32, text: &str, font: usize, white: bool) -> usize {
        self.add(Control { font, white, text: text.to_owned(), ..Control::new(Kind::Text, x, y, 0, 0) })
    }

    pub fn add_background(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.add(Control::centred(Kind::Background, x, y, width, height));
    }

    pub fn add_rounded_box(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.add(Control::centred(Kind::RoundedBox, x, y, width, height));
    }

    pub fn add_picture(&mut self, surface: &Surface, x: i32, y: i32, sprite: usize) {
        let (width, height) = (surface.sprites[sprite].width, surface.sprites[sprite].height);
        self.add(Control::centred(Kind::Picture(sprite), x, y, width, height));
    }

    pub fn add_button(&mut self, x: i32, y: i32, width: i32, height: i32) -> usize {
        self.add(Control::centred(Kind::Button, x, y, width, height))
    }

    pub fn add_log(&mut self, [x, y, width, height]: [i32; 4], font: usize, limit: usize) -> usize {
        self.add(Control { font, limit, white: true, ..Control::new(Kind::Log, x, y, width, height) })
    }

    pub fn add_list(&mut self, [x, y, width, height]: [i32; 4], font: usize) -> usize {
        self.add(Control { font, white: true, ..Control::new(Kind::List, x, y, width, height) })
    }

    pub fn add_left_input(&mut self, [x, y, width, height]: [i32; 4], font: usize, limit: usize) -> usize {
        self.add(Control { font, limit, white: true, ..Control::new(Kind::LeftInput, x, y, width, height) })
    }

    pub fn add_input(&mut self, [x, y, width, height]: [i32; 4], font: usize, limit: usize, masked: bool) -> usize {
        self.add(Control { font, limit, masked, ..Control::new(Kind::Input, x, y, width, height) })
    }

    pub fn show(&mut self, control: usize, shown: bool) {
        self.controls[control].shown = shown;
    }

    pub fn focus(&mut self, control: usize) {
        self.focus = Some(control);
    }

    pub fn text(&self, control: usize) -> &str {
        &self.controls[control].text
    }

    pub fn set_text(&mut self, control: usize, text: impl Into<String>) {
        self.controls[control].text = text.into();
    }

    /// True once per click, or once per Enter for an input.
    pub fn take_click(&mut self, control: usize) -> bool {
        let control = &mut self.controls[control];
        control.shown && std::mem::take(&mut control.clicked)
    }

    // Lists

    pub fn set_lines(&mut self, control: usize, lines: Vec<String>) {
        self.controls[control].lines = lines;
    }

    pub fn hovered(&self, control: usize) -> Option<usize> {
        self.controls[control].hovered
    }

    pub fn reset_list(&mut self, control: usize) {
        self.controls[control].scroll = 0;
        self.controls[control].hovered = None;
    }

    /// Adds a line at the end, dropping the first when full. A log that was at its end stays there.
    pub fn log(&mut self, control: usize, line: &str) {
        let control = &mut self.controls[control];
        let at_end = control.scroll == control.lines.len() as i32 - 4;
        if control.lines.len() >= control.limit {
            control.lines.remove(0);
        }
        control.lines.push(line.to_owned());
        if at_end {
            control.scroll = i32::MAX / 2;
        }
    }

    pub fn scroll_to_end(&mut self, control: usize) {
        self.controls[control].scroll = i32::MAX / 2;
    }

    // Input

    pub fn mouse(&mut self, x: i32, y: i32, pressed: i32, held: i32) {
        (self.mouse_x, self.mouse_y, self.held) = (x, y, held);
        if pressed != 0 {
            self.pressed = pressed;
        }
        if pressed == 1 {
            for control in self.controls.iter_mut().filter(|control| control.shown && control.kind == Kind::Button) {
                if (control.x..=control.x + control.width).contains(&x)
                    && (control.y..=control.y + control.height).contains(&y)
                {
                    control.clicked = true;
                }
            }
        }
    }

    pub fn key(&mut self, key: Key) {
        let Some(focus) = self.focus else { return };
        let control = &mut self.controls[focus];
        if !control.shown {
            return;
        }
        match key {
            Key::Backspace => _ = control.text.pop(),
            Key::Enter if !control.text.is_empty() => control.clicked = true,
            Key::Char(c) if typeable(c) && control.text.chars().count() < control.limit => control.text.push(c),
            Key::Tab => {
                let next = (1..=self.controls.len()).map(|step| (focus + step) % self.controls.len());
                self.focus = next.into_iter().find(|&at| self.controls[at].is_input());
            }
            _ => {}
        }
    }

    // Drawing

    /// `squeeze` moves the lines of a log closer together.
    pub fn draw(&mut self, surface: &mut Surface, squeeze: i32) {
        for at in 0..self.controls.len() {
            let control = &self.controls[at];
            if !control.shown {
                continue;
            }
            let Control { x, y, width, height, font, .. } = *control;
            match control.kind {
                Kind::Text => {
                    let left = x - surface.text_width(&control.text, font) / 2;
                    surface.draw_string(&control.text, left, y + surface.text_height(font) / 3, font, control.colour());
                }
                Kind::Background => draw_background(surface, x, y, width, height),
                Kind::RoundedBox => draw_rounded_box(surface, x, y, width, height),
                Kind::Picture(sprite) => surface.draw_sprite(x, y, sprite),
                Kind::Log => self.draw_log(surface, at, squeeze),
                Kind::List => self.draw_list(surface, at),
                Kind::Input | Kind::LeftInput => self.draw_input(surface, at),
                Kind::Button => {}
            }
        }
        self.pressed = 0;
    }

    fn draw_input(&mut self, surface: &mut Surface, at: usize) {
        let control = &self.controls[at];
        let (font, mut x, y) = (control.font, control.x, control.y);
        let mut text = if control.masked { "X".repeat(control.text.chars().count()) } else { control.text.clone() };
        let left = if control.kind == Kind::Input { x - control.width / 2 } else { x };
        let right = if control.kind == Kind::Input { x + control.width / 2 } else { x + control.width };
        if self.pressed == 1
            && (left..=right).contains(&self.mouse_x)
            && (y - control.height / 2..=y + control.height / 2).contains(&self.mouse_y)
        {
            self.focus = Some(at);
        }
        if control.kind == Kind::Input {
            x -= surface.text_width(&text, font) / 2;
        }
        if self.focus == Some(at) {
            text.push('*');
        }
        surface.draw_string(&text, x, y + surface.text_height(font) / 3, font, control.colour());
    }

    /// Draws the scroll bar of a list that has more lines than fit, and lets the mouse move it.
    fn scroll_bar(&mut self, surface: &mut Surface, at: usize, fit: i32) {
        let (mouse_x, mouse_y, held) = (self.mouse_x, self.mouse_y, self.held == 1);
        let control = &mut self.controls[at];
        let Control { x, y, width, height, .. } = *control;
        let lines = control.lines.len() as i32;
        let last = lines - fit;
        let bar = x + width - 12;
        let handle = ((height - 27) * fit / lines).max(6);
        let on_bar = (bar..=bar + 12).contains(&mouse_x);
        if held && on_bar {
            if mouse_y > y && mouse_y < y + 12 && control.scroll > 0 {
                control.scroll -= 1;
            }
            if mouse_y > y + height - 12 && mouse_y < y + height && control.scroll < last {
                control.scroll += 1;
            }
        }
        if held && (on_bar || (bar - 12..=bar + 24).contains(&mouse_x) && control.dragging) {
            if mouse_y > y + 12 && mouse_y < y + height - 12 {
                control.dragging = true;
                control.scroll = ((mouse_y - y - 12 - handle / 2) * lines / (height - 24)).clamp(0, last);
            }
        } else {
            control.dragging = false;
        }
        let top = (height - 27 - handle) * control.scroll / last + y + 14;
        surface.draw_box_edge(bar, y, 12, height, 0);
        surface.draw_sprite(bar + 1, y + 1, PICTURES);
        surface.draw_sprite(bar + 1, y + height - 12, PICTURES + 1);
        surface.draw_line_horizontal(bar, y + 13, 12, 0);
        surface.draw_line_horizontal(bar, y + height - 13, 12, 0);
        surface.draw_gradient(bar + 1, y + 14, 11, height - 27, rgb(114, 114, 176), rgb(14, 14, 62));
        surface.draw_box(bar + 3, top, 7, handle, rgb(96, 129, 184));
        surface.draw_line_vertical(bar + 2, top, handle, rgb(200, 208, 232));
        surface.draw_line_vertical(bar + 10, top, handle, rgb(53, 95, 115));
    }

    fn draw_log(&mut self, surface: &mut Surface, at: usize, squeeze: i32) {
        let line_height = surface.text_height(self.controls[at].font);
        let control = &mut self.controls[at];
        let fit = control.height / line_height;
        let lines = control.lines.len() as i32;
        control.scroll = control.scroll.min(lines - fit).max(0);
        if fit < lines {
            self.scroll_bar(surface, at, fit);
        }
        let control = &self.controls[at];
        let mut y = control.y + line_height * 5 / 6 + (control.height - fit * line_height) / 2;
        for line in control.lines.iter().skip(control.scroll as usize) {
            surface.draw_string(line, control.x + 2, y, control.font, control.colour());
            y += line_height - squeeze;
            if y >= control.y + control.height {
                return;
            }
        }
    }

    fn draw_list(&mut self, surface: &mut Surface, at: usize) {
        let line_height = surface.text_height(self.controls[at].font);
        let fit = self.controls[at].height / line_height;
        if fit < self.controls[at].lines.len() as i32 {
            self.scroll_bar(surface, at, fit);
        } else {
            self.controls[at].scroll = 0;
        }
        let control = &mut self.controls[at];
        control.hovered = None;
        let mut y = control.y + line_height * 5 / 6 + (control.height - fit * line_height) / 2;
        for (i, line) in control.lines.iter().enumerate().skip(control.scroll as usize) {
            let mut colour = control.colour();
            let right = control.x + 2 + surface.text_width(line, control.font);
            if (control.x + 2..=right).contains(&self.mouse_x)
                && self.mouse_y - 2 <= y
                && self.mouse_y - 2 > y - line_height
            {
                colour = if control.white { 0x808080 } else { 0xffffff };
                control.hovered = Some(i);
                if self.pressed == 1 {
                    control.selected = Some(i);
                    control.clicked = true;
                }
            }
            if control.selected == Some(i) {
                colour = 0xff0000;
            }
            surface.draw_string(line, control.x + 2, y, control.font, colour);
            y += line_height;
            if y >= control.y + control.height {
                return;
            }
        }
    }
}

fn draw_background(surface: &mut Surface, x: i32, y: i32, width: i32, height: i32) {
    let (light, light_inner) = (rgb(135, 146, 179), rgb(97, 112, 151));
    let (dark, dark_inner) = (rgb(84, 93, 120), rgb(88, 102, 136));
    surface.set_bounds(x, y, x + width, y + height);
    surface.draw_gradient(x, y, width, height, dark, light);
    for (inset, light) in [(0, light), (1, light), (2, light_inner)] {
        surface.draw_line_horizontal(x + inset, y + inset, width - inset * 2, light);
        surface.draw_line_vertical(x + inset, y + inset, height - inset * 2, light);
    }
    for (inset, dark) in [(0, dark), (1, dark), (2, dark_inner)] {
        surface.draw_line_horizontal(x + inset, y + height - 1 - inset, width - inset * 2, dark);
        surface.draw_line_vertical(x + width - 1 - inset, y + inset, height - inset * 2, dark);
    }
    surface.reset_bounds();
}

fn draw_rounded_box(surface: &mut Surface, x: i32, y: i32, width: i32, height: i32) {
    surface.draw_box(x, y, width, height, 0);
    for (inset, colour) in [(0, rgb(117, 142, 171)), (1, rgb(98, 122, 158)), (2, rgb(86, 100, 136))] {
        surface.draw_box_edge(x + inset, y + inset, width - inset * 2, height - inset * 2, colour);
    }
    let corners = [(x, y), (x + width - 7, y), (x, y + height - 7), (x + width - 7, y + height - 7)];
    for (i, (x, y)) in corners.into_iter().enumerate() {
        surface.draw_sprite(x, y, PICTURES + 2 + i);
    }
}
