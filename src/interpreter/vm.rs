use crate::interpreter::{
    instruction::Instruction,
    stack::{Stack, StackError, Word},
};
use assume::assume;

#[derive(Default)]
struct Vm {
    stack: Stack,
    instructions: Vec<Instruction>,
}

#[derive(thiserror::Error, Debug)]
enum ExecError {
    #[error(transparent)]
    Stack(#[from] StackError),
}

impl Vm {
    fn new(instructions: Vec<Instruction>) -> Self {
        Self {
            stack: Stack::default(),
            instructions,
        }
    }

    pub fn stack(&self) -> &Stack {
        &self.stack
    }

    fn execute(&mut self) -> Result<(), ExecError> {
        for ix in &self.instructions {
            match ix {
                Instruction::Push0 => {
                    let ok = self.stack.push(Word::ZERO);
                    if !ok {
                        return Err(StackError::StackTooDeep.into());
                    }
                }
                Instruction::Push { nbytes, imm } => {
                    // SAFETY: ensured during token parsing
                    assume!(unsafe: imm.byte_len() <= *nbytes as usize);
                    let ok = self.stack.push(*imm);
                    if !ok {
                        return Err(StackError::StackTooDeep.into());
                    }
                }
                Instruction::Add => {
                    let [first, second] =
                        self.stack.popn::<2>().ok_or(StackError::StackUnderflow)?;
                    let ok = self.stack.push(first.wrapping_add(second));
                    if !ok {
                        return Err(StackError::StackTooDeep.into());
                    }
                }
                Instruction::Stop => return Ok(()),
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpreter::instruction::Instruction;
    use crate::interpreter::stack::Word;

    #[test]
    fn add_two_values_on_stack() {
        // PUSH1 0x42
        // PUSH1 0x20
        // ADD
        // STOP
        let instructions = vec![
            Instruction::Push {
                nbytes: 1,
                imm: Word::from(0x42u64),
            },
            Instruction::Push {
                nbytes: 1,
                imm: Word::from(0x20u64),
            },
            Instruction::Add,
            Instruction::Stop,
        ];

        let mut vm = Vm::new(instructions);

        vm.execute().expect("vm execution failed");

        let stack = vm.stack();
        let values = stack.as_slice();

        assert_eq!(values.len(), 1);
        assert_eq!(values[0], Word::from(0x62u64));
    }
}
