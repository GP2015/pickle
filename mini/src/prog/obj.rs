use crate::prog::instr::Instruction;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Object {
    x: f64,
    y: f64,
    instrs: Vec<Instruction>,
    exe_ptr: usize,
}

impl Object {
    pub fn execute_step(&mut self) {
        let Some(instr) = self.instrs.get(self.exe_ptr) else {
            return;
        };

        match *instr {
            Instruction::SetX(x) => self.x = x,
            Instruction::SetY(y) => self.y = y,
        }
    }
}
