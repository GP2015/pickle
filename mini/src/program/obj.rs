use crate::program::instr::Instr;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Object {
    pub start_fn: Vec<Instr>,
    pub update_fn: Vec<Instr>,
}

impl Default for Object {
    fn default() -> Self {
        Self::new()
    }
}

impl Object {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            start_fn: Vec::new(),
            update_fn: Vec::new(),
        }
    }
}
