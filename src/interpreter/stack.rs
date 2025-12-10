#![allow(unused)]

use std::mem::MaybeUninit;

use ruint::aliases::U256;

#[derive(thiserror::Error, Debug)]
pub(crate) enum StackError {
    #[error("stack too deep")]
    StackTooDeep,

    #[error("stack underflow")]
    StackUnderflow,
}

pub(crate) struct Stack {
    inner: Vec<Word>,
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) type Word = U256;

impl Stack {
    const STACK_LIMIT: usize = 1024;

    pub fn new() -> Self {
        Self {
            inner: Vec::with_capacity(Self::STACK_LIMIT),
        }
    }

    pub fn push(&mut self, word: Word) -> bool {
        if self.inner.len() == Self::STACK_LIMIT {
            return false;
        }

        self.inner.push(word);
        true
    }

    fn pop_unsafe(&mut self) -> Word {
        unsafe { self.inner.pop().unwrap_unchecked() }
    }

    pub fn popn<const N: usize>(&mut self) -> Option<[Word; N]> {
        if self.inner.len() < N {
            return None;
        }

        // SAFETY: Stack length is checked above.
        Some(std::array::from_fn(|_| unsafe { self.pop_unsafe() }))
    }

    pub fn as_slice(&self) -> &[Word] {
        &self.inner
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn popn_pop_two_words() {
        let mut stack = Stack::new();
        let pushed_first = stack.push(U256::from(1));
        let pushed_second = stack.push(U256::from(2));
        assert_eq!(pushed_first, true);
        assert_eq!(pushed_second, true);

        let words = stack.popn::<2usize>();
        assert!(words.is_some());
        let words = words.unwrap();
        assert_eq!(words[0], U256::from(2));
        assert_eq!(words[1], U256::from(1));
    }
}
