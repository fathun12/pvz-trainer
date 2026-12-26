use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

use super::canvas::{Area, Canvas, Font, Picture};
use super::theme::Theme;
use crate::logic::app::{CHEAT_COUNT, Lang, cheat_name};

pub const WIDTH: i32 = 420;
pub const HEIGHT: i32 = TOP + CHEAT_COUNT as i32 * STEP + 52;
pub const TITLE_HEIGHT: i32 = 44;

const TOP: i32 = 132;
const STEP: i32 = 44;
const LANGUAGE: Area = Area::new(16, 10, 64, 24);
const BUTTONS: [(Zone, Area, &str); 2] = [
    (Zone::Minimize, Area::new(WIDTH - 92, 0, 46, TITLE_HEIGHT), "\u{E921}"),
    (Zone::Close, Area::new(WIDTH - 46, 0, 46, TITLE_HEIGHT), "\u{E8BB}"),
];

thread_local! {
    static HEADER: Picture = Picture::load(include_bytes!("../../assets/header.jpg"));
    static FOOTER: Picture = Picture::load(include_bytes!("../../assets/footer.jpg"));
}

#[derive(Clone, Copy, PartialEq)]
pub enum Zone {
    Language,
    Minimize,
    Close,
    Row(usize),
}

fn row(index: usize) -> Area {
    Area::new(16, TOP + index as i32 * STEP, WIDTH - 32, STEP - 2)
}

pub fn zone_at(x: i32, y: i32) -> Option<Zone> {
    if LANGUAGE.contains(x, y) {
        return Some(Zone::Language);
    }
    BUTTONS
        .iter()
        .find(|(_, area, _)| area.contains(x, y))
        .map(|(zone, ..)| *zone)
        .or_else(|| (0..CHEAT_COUNT).find(|&index| row(index).contains(x, y)).map(Zone::Row))
}

pub fn header(canvas: &Canvas, theme: &Theme, lang: Lang, status: &str, hover: Option<Zone>) {
    let area = Area::new(0, 0, WIDTH, TOP);
    HEADER.with(|picture| canvas.image(area, picture));
    canvas.shade(area, 0x50);
    canvas.text(Area::new(29, 49, 240, 36), "PvZ GOTY", Font::Title, 0x000000, false);
    canvas.text(Area::new(28, 48, 240, 36), "PvZ GOTY", Font::Title, 0xFFFFFF, false);

    let pill = Area::new(28, 92, 160, 26);
    canvas.round(pill, 8, theme.surface);
    canvas.text(pill, status, Font::Small, theme.muted, true);

    canvas.shade(LANGUAGE, if hover == Some(Zone::Language) { 0xC0 } else { 0x80 });
    for (index, (value, label)) in [(Lang::Id, "ID"), (Lang::En, "EN")].into_iter().enumerate() {
        let half = Area::new(LANGUAGE.x + index as i32 * 32, LANGUAGE.y, 32, LANGUAGE.h);
        if value == lang {
            canvas.round(half, 6, theme.accent);
        }
        canvas.text(half, label, Font::Small, 0xFFFFFF, true);
    }
    for (zone, area, glyph) in BUTTONS {
        if hover == Some(zone) {
            if zone == Zone::Close {
                canvas.fill(area, 0xC42B1C);
            } else {
                canvas.shade(area, 0x80);
            }
        }
        canvas.text(area, glyph, Font::Icon, 0xFFFFFF, true);
    }
}

pub fn feature(
    canvas: &Canvas,
    theme: &Theme,
    index: usize,
    lang: Lang,
    on: bool,
    hovered: bool,
) {
    let area = row(index);
    if hovered {
        canvas.round(area, 10, theme.hover);
    }
    let key = format!("F{}", index + 1);
    canvas.text(Area::new(28, area.y, 36, area.h), &key, Font::Small, theme.muted, false);
    let name = cheat_name(index, lang);
    canvas.text(Area::new(68, area.y, 240, area.h), name, Font::Body, theme.text, false);

    let track = Area::new(WIDTH - 68, area.y + 11, 36, 20);
    canvas.round(track, 10, if on { theme.accent } else { theme.track });
    let knob = track.x + if on { 19 } else { 3 };
    canvas.round(Area::new(knob, track.y + 3, 14, 14), 7, 0xFFFFFF);
}

pub fn footer(canvas: &Canvas, text: &str) {
    let area = Area::new(0, HEIGHT - 52, WIDTH, 52);
    FOOTER.with(|picture| canvas.image(area, picture));
    canvas.shade(area, 0x80);
    canvas.text(Area::new(8, HEIGHT - 38, WIDTH - 16, 24), text, Font::Small, 0xFFFFFF, true);
}

pub struct Key {
    code: u16,
    down: bool,
}

impl Key {
    pub fn new(code: u16) -> Self {
        Self { code, down: false }
    }

    pub fn pressed(&mut self) -> bool {
        let down = unsafe { GetAsyncKeyState(self.code.into()) } < 0;
        let pressed = down && !self.down;
        self.down = down;
        pressed
    }
}