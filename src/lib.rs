pub mod app;
pub mod astronomy;
pub mod bodies;
pub mod camera;
pub mod config;
pub mod core;
pub mod experiment;
pub mod information;
pub mod learning;
pub mod observer;
pub mod overlays;
pub mod persistence;
pub mod prelude;
pub mod rendering;
pub mod simulation;
pub mod ui;

pub fn run() {
    app::run();
}
