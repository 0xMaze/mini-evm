use std::fmt::{Display, write};

use crate::interpreter::{
    stack::{Stack, StackError, Word},
    table::OPCODES_TABLE,
};

#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum OpCode {
    PUSH0,
    PUSH(u8),
    STOP,
    ADD,
}

impl Display for OpCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PUSH0 => write!(f, "PUSH0"),
            Self::PUSH(arg0) => f.debug_tuple("PUSH").field(arg0).finish(),
            Self::STOP => write!(f, "STOP"),
            Self::ADD => write!(f, "ADD"),
        }
    }
}

#[derive(thiserror::Error, Debug)]
enum OpCodeErr {
    #[error("opcode is invalid")]
    InvalidCode,
}

#[derive(thiserror::Error, Debug)]
enum ExecErr {
    #[error(transparent)]
    Stack(#[from] StackError),

    #[error(transparent)]
    OpCode(#[from] OpCodeErr),
}

impl OpCode {
    pub(crate) fn parse(s: &str) -> Option<Self> {
        OPCODES_TABLE.get(s).copied()
    }
}
