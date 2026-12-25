use windows_sys::Win32::Graphics::Gdi::{
    DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

use super::canvas::Canvas;
use super::theme::*;
use crate::logic::app::CHEAT_COUNT;

#[derive(Clone, Copy, PartialEq)]
pub enum Zone {
    Minimize,
    Close,
    Row(usize),
}

pub fn zone_at(x: i32, y: i32) -> Option<Zone> {
    if y < TITLE_HEIGHT {
        return match x {
            _ if x >= CLOSE_LEFT + BUTTON_WIDTH => None,
            _ if x >= CLOSE_LEFT => Some(Zone::Close),
            _ if x >= MINIMIZE_LEFT => Some(Zone::Minimize),
            _ => None,
        };
    }
    let index = usize::try_from(y - ROW_TOP).ok()? / ROW_HEIGHT as usize;
    (y >= ROW_TOP && index < CHEAT_COUNT).then_some(Zone::Row(index))
}

pub fn title(canvas: &Canvas, hover: Option<Zone>) {
    canvas.circle(24.0, 20.0, 7.0, ACCENT);
    canvas.circle(24.0, 20.0, 2.5, BACKGROUND);
    canvas.text("PvZ Trainer", [40, 0, 180, TITLE_HEIGHT], TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    let width = BUTTON_WIDTH as f32;
    let minimize = MINIMIZE_LEFT as f32;
    let close = CLOSE_LEFT as f32;
    if hover == Some(Zone::Minimize) {
        canvas.round_rect(minimize, 4.0, width, 32.0, 6.0, HOVER);
    }
    let cross = if hover == Some(Zone::Close) {
        canvas.round_rect(close, 4.0, width, 32.0, 6.0, DANGER);
        KNOB
    } else {
        TEXT
    };
    let center = minimize + width / 2.0;
    canvas.line((center - 5.0, 20.0), (center + 5.0, 20.0), TEXT);
    let center = close + width / 2.0;
    canvas.line((center - 4.5, 15.5), (center + 4.5, 24.5), cross);
    canvas.line((center + 4.5, 15.5), (center - 4.5, 24.5), cross);
}

pub fn row(canvas: &Canvas, index: usize, name: &str, enabled: bool, hovered: bool) {
    let top = ROW_TOP + ROW_HEIGHT * index as i32;
    let bottom = top + ROW_HEIGHT;
    let y = top as f32;
    if hovered {
        canvas.round_rect(8.0, y + 1.0, (WIDTH - 16) as f32, 34.0, 8.0, HOVER);
    }
    let format = DT_VCENTER | DT_SINGLELINE;
    canvas.text(name, [20, top, 190, bottom], TEXT, DT_LEFT | format);
    canvas.text(&format!("F{}", index + 1), [190, top, 216, bottom], MUTED, DT_RIGHT | format);

    let (track, knob) = if enabled { (ACCENT, 251.0) } else { (TRACK, 237.0) };
    canvas.round_rect(228.0, y + 9.0, 32.0, 18.0, 9.0, track);
    canvas.circle(knob, y + 18.0, 7.0, KNOB);
}

pub fn status(canvas: &Canvas, text: &str, color: u32) {
    canvas.line((20.0, 264.5), ((WIDTH - 20) as f32, 264.5), BORDER);
    canvas.circle(24.0, 281.0, 3.5, color);
    canvas.text(text, [36, 272, WIDTH - 16, HEIGHT], MUTED, DT_LEFT | DT_WORDBREAK);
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