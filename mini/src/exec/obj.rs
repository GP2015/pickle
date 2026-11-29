use crate::program::instr::{Instr, MotionVar};

#[derive(Debug, Clone, PartialEq)]
pub struct ObjState {
    pub x: f64,
    pub y: f64,
    pub dir: f64,
}

impl Default for ObjState {
    fn default() -> Self {
        Self::new()
    }
}

impl ObjState {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            dir: 90.0,
        }
    }

    pub fn execute_instr(&mut self, instr: &Instr) {
        match instr {
            Instr::SetMotion(var, value) => match var {
                MotionVar::X => self.x = *value,
                MotionVar::Y => self.y = *value,
                MotionVar::Dir => self.dir = *value,
            },
            Instr::ChangeMotion(var, value) => match var {
                MotionVar::X => self.x += *value,
                MotionVar::Y => self.y += *value,
                MotionVar::Dir => self.dir = (self.dir + *value).rem_euclid(360.0),
            },
        }
    }
}
