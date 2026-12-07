mod event;
mod renderer;

use crate::{
    app::{event::ProxyEvent, renderer::Renderer},
    exec::Executor,
};
use alloc::sync::Arc;
use anyhow::{Result, anyhow, bail};
use tracing::error;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    platform::web::WindowAttributesExtWebSys,
    window::{Window, WindowId},
};

fn poll_for_renderer(window: Arc<Window>, proxy: EventLoopProxy<ProxyEvent>) {
    wasm_bindgen_futures::spawn_local(async move {
        let renderer_res = Renderer::new(window).await;
        _ = proxy.send_event(ProxyEvent::CreatedRenderer(renderer_res));
    });
}

pub struct App {
    executor: Executor,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    proxy: EventLoopProxy<ProxyEvent>,
}

impl App {
    pub fn new(executor: Executor, event_loop: &EventLoop<ProxyEvent>) -> Self {
        Self {
            executor,
            window: None,
            renderer: None,
            proxy: event_loop.create_proxy(),
        }
    }

    fn initialise(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let window_attributes = Window::default_attributes()
            .with_title("Pickle Mini")
            .with_append(true);

        let raw_window = event_loop
            .create_window(window_attributes)
            .map_err(|e| anyhow!("Window creation failed: {e}"))?;

        let window = Arc::new(raw_window);
        self.window = Some(window.clone());

        poll_for_renderer(window, self.proxy.clone());

        self.executor.start();

        Ok(())
    }

    fn receive_renderer(&mut self, res: Result<Renderer>) -> Result<()> {
        match res {
            Ok(mut renderer) => {
                if let Some(window) = &self.window {
                    let size = window.inner_size();

                    renderer.resize(size.width, size.height);
                    self.renderer = Some(renderer);

                    window.request_redraw();
                }
            }
            Err(e) => {
                bail!("Renderer creation failed: {e}");
            }
        }

        Ok(())
    }
}

impl ApplicationHandler<ProxyEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        if let Err(e) = self.initialise(event_loop) {
            error!("{e}");
            event_loop.exit();
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: ProxyEvent) {
        match event {
            ProxyEvent::CreatedRenderer(r) => {
                if let Err(e) = self.receive_renderer(r) {
                    error!("{e}");
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }

            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::RedrawRequested => {
                let Some(renderer) = &self.renderer else {
                    return;
                };

                self.executor.update();

                if let Err(e) = renderer.render() {
                    error!("Render failed: {e}");
                }
            }

            _ => (),
        }
    }
}
