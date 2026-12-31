use std::mem::MaybeUninit;

/// A fixed stack that does not initialise slots it has not used.
struct Stack<const N: usize> {
    slots: [MaybeUninit<String>; N],
    len: usize, // invariant: len <= N, and slots[..len] are initialised
}

impl<const N: usize> Stack<N> {
    fn new() -> Self {
        Stack { slots: [const { MaybeUninit::uninit() }; N], len: 0 }
    }

    fn push(&mut self, value: String) -> Result<(), String> {
        if self.len == N {
            return Err(value);
        }
        self.slots[self.len].write(value);
        self.len += 1;
        Ok(())
    }

    fn pop(&mut self) -> Option<String> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: the slot was below the old `len`, so it was written,
        // and lowering `len` first means it will not be read again.
        Some(unsafe { self.slots[self.len].assume_init_read() })
    }
}

impl<const N: usize> Drop for Stack<N> {
    fn drop(&mut self) {
        while let Some(text) = self.pop() {
            println!("dropping {text}");
        }
    }
}

fn main() {
    let mut stack: Stack<2> = Stack::new();
    println!("{:?}", stack.push("a".into()));
    println!("{:?}", stack.push("b".into()));
    println!("{:?}", stack.push("c".into()));
    println!("{:?}", stack.pop());
}
