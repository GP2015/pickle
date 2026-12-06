mod state;

use crate::front::app::state::State;

use mini::exec::Executor;
use tracing::error;
use winit::{
    application::ApplicationHandler, event::WindowEvent, event_loop::ActiveEventLoop,
    window::WindowId,
};

#[cfg(target_arch = "wasm32")]
use crate::front::app::state::renderer::Renderer;
#[cfg(target_arch = "wasm32")]
use anyhow::Result;
#[cfg(target_arch = "wasm32")]
use winit::event_loop::{EventLoop, EventLoopProxy};

pub struct App<'a> {
    executor: Executor<'a>,
    state: Option<State>,

    #[cfg(target_arch = "wasm32")]
    proxy: EventLoopProxy<Result<Renderer>>,
}

impl<'a> App<'a> {
    #[cfg(not(target_arch = "wasm32"))]
    pub const fn new(executor: Executor<'a>) -> Self {
        Self {
            executor,
            state: None,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn new(executor: Executor<'a>, event_loop: &EventLoop<Result<Renderer>>) -> Self {
        Self {
            executor,
            state: None,
            proxy: event_loop.create_proxy(),
        }
    }
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(not(target_arch = "wasm32"))]
        let state_res = State::new(event_loop);
        #[cfg(target_arch = "wasm32")]
        let state_res = State::new(event_loop, &self.proxy);

        self.state = Some(match state_res {
            Ok(s) => s,
            Err(e) => {
                error!("{e}");
                event_loop.exit();
                return;
            }
        });

        self.executor.start();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = &mut self.state else {
            return;
        };

        match event {
            WindowEvent::Resized(size) => state.resize(size),

            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::RedrawRequested => {
                self.executor.update();

                if let Err(e) = state.render() {
                    error!("{e}");
                }
            }

            _ => (),
        }
    }
}
