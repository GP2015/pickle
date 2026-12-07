use crate::app::renderer::Renderer;
use anyhow::Result;

#[derive(Debug)]
pub enum ProxyEvent {
    CreatedRenderer(Result<Renderer>),
}
