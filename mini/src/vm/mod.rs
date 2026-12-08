mod obj;

use crate::{program::Program, vm::obj::ObjState};
use alloc::{vec, vec::Vec};
use itertools::izip;

pub struct VirtualMachine {
    program: Program,
    obj_states: Vec<ObjState>,
}

impl VirtualMachine {
    pub fn new(program: Program) -> Self {
        let obj_states = vec![ObjState::default(); program.objs.len()];

        Self {
            program,
            obj_states,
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
