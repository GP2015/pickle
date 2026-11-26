mod instr;
mod obj;

use crate::prog::obj::Object;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
struct Program {
    objs: Vec<Object>,
}

impl Program {
    pub fn tick(&mut self) {
        for obj in &mut self.objs {
            obj.execute_step();
        }
    }
}
