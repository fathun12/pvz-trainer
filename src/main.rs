#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logic;
mod ui;

const _: () = assert!(usize::BITS == 32, "trainer wajib dibuild 32-bit");

fn main() {
    ui::run();
}