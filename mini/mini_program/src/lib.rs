#![no_std]
extern crate alloc;

pub mod instr;
pub mod obj;

pub use crate::{instr::Instr, obj::Object};

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Program {
    pub objs: Vec<Object>,
}

impl Default for Program {
    fn default() -> Self {
        Self::new()
    }
}

impl Program {
    #[must_use]
    pub const fn new() -> Self {
        Self { objs: Vec::new() }
    }
}
