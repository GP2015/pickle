mod app;

use crate::front::app::App;
use mini::exec::Executor;
use tracing::error;
use winit::event_loop::{ControlFlow, EventLoop};

#[cfg(not(target_arch = "wasm32"))]
pub fn run(executor: Executor) {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = App::new(executor);

    if let Err(e) = event_loop.run_app(&mut app) {
        error!("{e}");
    }
}

#[cfg(target_arch = "wasm32")]
pub fn run(executor: Executor) {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = App::new(executor);

    run_app
}
