#![allow(dead_code)]

mod attachments;
mod data;
mod editor;
mod fuzzy_search;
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
