#![no_std]
extern crate alloc;

mod front;

use crate::front::window::App;
use mini::{
    exec::Executor,
    program::{
        Program,
        instr::{Instr, MotionVar},
        obj::Object,
    },
};
use winit::event_loop::{ControlFlow, EventLoop};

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

fn main() {
    let program = test_program();
    let executor = Executor::new(&program);

    let mut app = App::new(executor);
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    event_loop.run_app(&mut app).unwrap();
}
