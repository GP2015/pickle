#![no_std]
extern crate alloc;

mod prog;

use winit::event_loop::EventLoop;

fn main() {
    let event_loop = EventLoop::new().unwrap();
}
