mod canvas;
mod controls;
mod settings;
mod theme;
mod window;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_F1;

use crate::logic::app::{App, CHEAT_COUNT, Lang, cheat_name};
use crate::logic::error::{Error, Result};
use canvas::{Area, Canvas};
use controls::{Key, Zone, zone_at};
use window::{Event, GdiPlus, Window};

pub fn run() {
    if let Err(error) = start() {
        window::alert(&error.to_string());
    }
}

fn start() -> Result<()> {
    if window::focus_existing() {
        return Ok(());
    }
    let _graphics = GdiPlus::start()?;
    let window = Window::create("PvZ Trainer")?;
    let mut trainer = Trainer::new();
    window.run(50, |event| match event {
        Event::Tick => {
            if trainer.update(window.is_active(trainer.game())) {
                window.redraw();
            }
        }
        Event::Paint => window.paint(|canvas| trainer.draw(canvas)),
        Event::Move(x, y) => {
            if trainer.point(zone_at(x, y)) {
                window.redraw();
            }
        }
        Event::Leave => {
            if trainer.point(None) {
                window.redraw();
            }
        }
        Event::Click(x, y) => match zone_at(x, y) {
            Some(Zone::Minimize) => {
                trainer.point(None);
                window.redraw();
                window.minimize();
            }
            Some(Zone::Close) => window.close(),
            Some(Zone::Language) => {
                trainer.switch_language();
                window.redraw();
            }
            Some(Zone::Row(index)) => trainer.toggle(index),
            None => {}
        },
    });
    Ok(())
}

#[derive(Default, PartialEq)]
struct View {
    enabled: [bool; CHEAT_COUNT],
    status: &'static str,
    problem: Option<String>,
}

struct Trainer {
    app: Option<App>,
    keys: [Key; CHEAT_COUNT],
    hover: Option<Zone>,
    view: View,
    notice: Option<String>,
    offline: Error,
    wait: u8,
    lang: Lang,
}

impl Trainer {
    fn new() -> Self {
        Self {
            app: None,
            keys: std::array::from_fn(|index| Key::new(VK_F1 + index as u16)),
            hover: None,
            view: View::default(),
            notice: None,
            offline: Error::ProcessNotFound,
            wait: 0,
            lang: settings::load(),
        }
    }

    fn switch_language(&mut self) {
        self.lang = if self.lang == Lang::Id { Lang::En } else { Lang::Id };
        self.notice = None;
        settings::save(self.lang);
        self.view = self.refresh();
    }

    fn game(&self) -> Option<u32> {
        self.app.as_ref().map(App::pid)
    }

    fn point(&mut self, zone: Option<Zone>) -> bool {
        let changed = self.hover != zone;
        self.hover = zone;
        changed
    }

    fn toggle(&mut self, index: usize) {
        let lang = self.lang;
        if let Some(app) = &mut self.app {
            self.notice = app
                .toggle(index)
                .err()
                .map(|error| format!("{}: {error}", cheat_name(index, lang)));
        }
    }

    fn update(&mut self, active: bool) -> bool {
        for index in 0..CHEAT_COUNT {
            if self.keys[index].pressed() && active {
                self.toggle(index);
            }
        }
        self.connect();
        let view = self.refresh();
        let changed = view != self.view;
        self.view = view;
        changed
    }

    fn connect(&mut self) {
        if self.app.as_ref().is_some_and(|app| !app.is_running()) {
            self.app = None;
            self.notice = None;
            self.offline = Error::ProcessNotFound;
        }
        if self.app.is_some() {
            return;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.wait = 20;
        match App::connect() {
            Ok(app) => self.app = Some(app),
            Err(error) => self.offline = error,
        }
    }

    fn text(&self, id: &'static str, en: &'static str) -> &'static str {
        if self.lang == Lang::Id { id } else { en }
    }

    fn refresh(&self) -> View {
        let Some(app) = &self.app else {
            let missing = matches!(self.offline, Error::ProcessNotFound);
            return View {
                status: self.text("Game belum terhubung", "Game not connected"),
                problem: (!missing).then(|| self.offline.to_string()),
                ..View::default()
            };
        };
        let tick = app.tick().err().map(|error| error.to_string());
        View {
            enabled: std::array::from_fn(|index| app.is_enabled(index)),
            status: self.text("Terhubung", "Connected"),
            problem: self.notice.clone().or(tick),
        }
    }

    fn draw(&self, canvas: &Canvas) {
        let theme = theme::current();
        canvas.fill(Area::new(0, 0, controls::WIDTH, controls::HEIGHT), theme.background);
        controls::header(canvas, theme, self.lang, self.view.status, self.hover);
        for (index, &on) in self.view.enabled.iter().enumerate() {
            let hovered = self.hover == Some(Zone::Row(index));
            controls::feature(canvas, theme, index, self.lang, on, hovered);
        }
        let hint = self.text("Tekan F1 sampai F6 di dalam game", "Press F1 to F6 in game");
        controls::footer(canvas, self.view.problem.as_deref().unwrap_or(hint));
    }
}