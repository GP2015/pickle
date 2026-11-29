use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub enum MotionVar {
    X,
    Y,
    Dir,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Instr {
    SetMotion(MotionVar, f64),
    ChangeMotion(MotionVar, f64),
}
