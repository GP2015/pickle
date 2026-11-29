#![no_std]
extern crate alloc;

mod obj;

use crate::obj::ObjState;
use alloc::{vec, vec::Vec};
use itertools::izip;
use mini_program::Program;

pub struct Executor<'a> {
    program: &'a Program,
    obj_states: Vec<ObjState>,
}

impl<'a> Executor<'a> {
    #[must_use]
    pub fn new(program: &'a Program) -> Self {
        Self {
            program,
            obj_states: vec![ObjState::default(); program.objs.len()],
        }
    }

    pub fn start(&mut self) {
        for (obj, state) in izip!(&self.program.objs, &mut self.obj_states) {
            for instr in &obj.start_fn {
                state.execute_instr(instr);
            }
        }
    }

    pub fn update(&mut self) {
        for (obj, state) in izip!(&self.program.objs, &mut self.obj_states) {
            for instr in &obj.update_fn {
                state.execute_instr(instr);
            }
        }
    }
}
