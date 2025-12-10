use std::path::PathBuf;

use crate::interpreter::{codes::OpCode, instruction::Instruction, stack::Word};

#[derive(thiserror::Error, Debug)]
pub enum ParseError {
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    RUint(#[from] ruint::ParseError),

    #[error("invalid opcode: {0}")]
    InvalidOpCode(String),

    #[error("immediate missing: {0}")]
    ImmediateMissing(OpCode),

    #[error("immediate out of range: {0}")]
    ImmediateOutOfRange(Word, u8),

    #[error("non-hex immediate: {0}")]
    NonHexImmediate(String),
}

fn fits_in_n_bytes(word: Word, n: u8) -> bool {
    if word.is_zero() {
        return true;
    }

    word.bit_len() <= (n as usize) * 8
}

pub fn parse_from_file(path: PathBuf) -> Result<Vec<Instruction>, ParseError> {
    let content = std::fs::read_to_string(path)?;
    parse(content)
}

fn parse_immediate(immediate: &str) -> Result<Word, ParseError> {
    let hex_imm = immediate
        .strip_prefix("0x")
        .or_else(|| immediate.strip_prefix("0X"))
        .ok_or(ParseError::NonHexImmediate(immediate.to_string()))?;

    Ok(Word::from_str_radix(hex_imm, 16)?)
}

pub fn parse(code: String) -> Result<Vec<Instruction>, ParseError> {
    let mut instructions = Vec::new();
    let mut tokens = code.split_whitespace();

    while let Some(token) = tokens.next() {
        let opcode =
            OpCode::parse(token).ok_or_else(|| ParseError::InvalidOpCode(token.to_owned()))?;

        let instruction = match opcode {
            OpCode::PUSH0 => Instruction::Push0,
            OpCode::PUSH(n) => {
                let immediate = tokens.next().ok_or(ParseError::ImmediateMissing(opcode))?;
                let word = parse_immediate(immediate)?;

                if !fits_in_n_bytes(word, n) {
                    return Err(ParseError::ImmediateOutOfRange(word, n));
                }

                Instruction::Push {
                    nbytes: n,
                    imm: word,
                }
            }
            OpCode::STOP => Instruction::Stop,
            OpCode::ADD => Instruction::Add,
        };

        instructions.push(instruction);
    }

    Ok(instructions)
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn mnemonic_parses_correctly() {
        let mnemonic = "PUSH0 PUSH1 0x01".to_string();
        let ixs = parse(mnemonic);

        let ixs = ixs.unwrap();
        assert_eq!(ixs[0], Instruction::Push0);
        assert_eq!(
            ixs[1],
            Instruction::Push {
                nbytes: 1,
                imm: Word::from(1)
            }
        );
    }
}
