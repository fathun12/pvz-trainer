use super::cheats::{CATALOG, Cheats};
use super::error::Result;
use super::game::PROCESS_NAME;
use super::game::signatures::APP_POINTER;
use super::process::Process;
use super::process::module;

pub const CHEAT_COUNT: usize = CATALOG.len();

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Lang {
    #[default]
    Id,
    En,
}

pub fn cheat_name(index: usize, lang: Lang) -> &'static str {
    CATALOG[index].name[lang as usize]
}

pub struct App {
    process: Process,
    app_pointer: usize,
    cheats: Cheats,
}

impl App {
    pub fn connect() -> Result<Self> {
        let process = Process::open(PROCESS_NAME)?;
        let module = module::find(process.pid, PROCESS_NAME)?;
        let image = module.image(&process);
        let app_pointer = process.read_u32(module.base + APP_POINTER.find(&image)?)? as usize;
        let cheats = Cheats::new(&process, module.base, &image);
        Ok(Self {
            process,
            app_pointer,
            cheats,
        })
    }

    pub fn pid(&self) -> u32 {
        self.process.pid
    }

    pub fn is_running(&self) -> bool {
        self.process.is_running()
    }

    pub fn is_enabled(&self, index: usize) -> bool {
        self.cheats.is_enabled(index)
    }

    pub fn toggle(&mut self, index: usize) -> Result<bool> {
        self.cheats.toggle(&self.process, index)
    }

    pub fn tick(&self) -> Result<()> {
        let app = self.process.read_pointer(self.app_pointer)?;
        self.cheats.apply(&self.process, app)
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.cheats.restore(&self.process);
    }
}