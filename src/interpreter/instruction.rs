use crate::interpreter::{codes::OpCode, stack::Word};

#[derive(Debug, PartialEq)]
pub enum Instruction {
    Push0,
    Push { nbytes: u8, imm: Word },
    Add,
    Stop,
}
