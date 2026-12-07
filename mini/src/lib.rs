#![no_std]
extern crate alloc;

mod app;
mod exec;
mod program;

use crate::{
    app::App,
    exec::Executor,
    program::{
        Program,
        instr::{Instr, MotionVar},
        obj::Object,
    },
};
use tracing::{Level, error};
use tracing_subscriber::{Layer, filter::Targets, layer::SubscriberExt, util::SubscriberInitExt};
use tracing_web::MakeWebConsoleWriter;
use wasm_bindgen::prelude::wasm_bindgen;
use winit::{
    event_loop::{ControlFlow, EventLoop},
    platform::web::EventLoopExtWebSys,
};

fn test_program() -> Program {
    let mut program = Program::new();

    let mut obj = Object::new();
    obj.start_fn.extend_from_slice(&[
        Instr::SetMotion(MotionVar::X, 1.0),
        Instr::SetMotion(MotionVar::Y, 1.0),
    ]);

    program.objs.push(obj);

    program
}

fn init_logging() {
    console_error_panic_hook::set_once();

    let filter = Targets::new()
        .with_default(Level::INFO)
        .with_target("mini", Level::DEBUG)
        .with_target("wgpu_core", Level::WARN)
        .with_target("wgpu_hal", Level::WARN)
        .with_target("naga", Level::WARN)
        .with_target("winit", Level::WARN);

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .without_time()
        .with_writer(MakeWebConsoleWriter::new())
        .with_filter(filter);

    tracing_subscriber::registry().with(fmt_layer).init();
}

#[wasm_bindgen]
#[allow(clippy::missing_panics_doc)]
pub fn run() {
    init_logging();

    let event_loop = match EventLoop::with_user_event().build() {
        Ok(ev) => ev,
        Err(e) => {
            error!("Event loop creation failed: {e}");
            return;
        }
    };

    event_loop.set_control_flow(ControlFlow::Wait);

    let executor = Executor::new(crate::test_program());

    let app = App::new(executor, &event_loop);
    event_loop.spawn_app(app);
}
