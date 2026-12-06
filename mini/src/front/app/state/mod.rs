pub mod renderer;

use crate::front::app::state::renderer::Renderer;
use alloc::sync::Arc;
use anyhow::{Result, anyhow};
use winit::{dpi::PhysicalSize, event_loop::ActiveEventLoop, window::Window};

#[cfg(target_arch = "wasm32")]
use winit::{event_loop::EventLoopProxy, platform::web::WindowAttributesExtWebSys};

fn create_window(event_loop: &ActiveEventLoop) -> Result<Window> {
    let window_attrs = Window::default_attributes().with_title("Pickle Mini");

    #[cfg(target_arch = "wasm32")]
    let window_attrs = window_attrs.with_append(true);

    event_loop
        .create_window(window_attrs)
        .map_err(|e| anyhow!("Window creation failed: {e}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn create_renderer(window: Arc<Window>) -> Result<Renderer> {
    pollster::block_on(Renderer::new(window)).map_err(|e| anyhow!("Renderer creation failed: {e}"))
}

#[cfg(target_arch = "wasm32")]
fn create_renderer(window: Arc<Window>, proxy: EventLoopProxy<Result<Renderer>>) {
    wasm_bindgen_futures::spawn_local(async move {
        _ = proxy.send_event(Renderer::new(window).await);
    });
}

pub struct State {
    window: Arc<Window>,
    renderer: Renderer,
}

impl State {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(event_loop: &ActiveEventLoop) -> Result<Self> {
        let window = Arc::new(create_window(event_loop)?);
        let renderer = create_renderer(window.clone())?;
        Ok(Self { window, renderer })
    }

    #[cfg(target_arch = "wasm32")]
    pub fn new(
        event_loop: &ActiveEventLoop,
        proxy: EventLoopProxy<Result<Renderer>>,
    ) -> Result<Self> {
        let window = Arc::new(create_window(event_loop)?);
        let renderer = create_renderer(window.clone(), proxy);
        Ok(Self { window, renderer })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        self.renderer.resize(size.width, size.height);
    }

    pub fn render(&self) -> Result<()> {
        self.renderer.render()
    }
}
