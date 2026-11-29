use crate::front::renderer::Renderer;
use alloc::sync::Arc;
use mini::exec::Executor;
use tracing::error;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

pub struct App<'a> {
    executor: Executor<'a>,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
}

impl<'a> App<'a> {
    pub const fn new(executor: Executor<'a>) -> Self {
        Self {
            executor,
            window: None,
            renderer: None,
        }
    }
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window_attrs = Window::default_attributes().with_title("Pickle Mini");

            let window = match event_loop.create_window(window_attrs) {
                Ok(w) => Arc::new(w),
                Err(e) => {
                    error!("Window creation failed: {e}");
                    event_loop.exit();
                    return;
                }
            };

            let renderer = match Renderer::new(window.clone()) {
                Ok(r) => r,
                Err(e) => {
                    error!("Window creation failed: {e}");
                    event_loop.exit();
                    return;
                }
            };

            self.window = Some(window);
            self.renderer = Some(renderer);

            self.executor.start();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(renderer) = &mut self.renderer else {
            return;
        };

        match event {
            WindowEvent::Resized(size) => renderer.resize(size.width, size.height),

            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::RedrawRequested => {
                self.executor.update();

                match renderer.render() {
                    Ok(()) => (),
                    Err(e) => error!("{e}"),
                }
            }

            _ => (),
        }
    }
}
