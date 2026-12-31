#![allow(dead_code)]

mod data;
mod editor;
mod highlight;
mod persist;
mod preview;
mod search;
mod templates;
mod theme;

mod app;

fn main() {
    app::run();
}
