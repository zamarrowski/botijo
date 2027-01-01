use std::io::{self, Write};

/// More than anybody reads.
const MOST: usize = 32 * 1024 * 1024;

/// What a command has printed, for later. Of a lot, only the end.
#[derive(Debug, Default)]
pub(super) struct Kept {
    bytes: Vec<u8>,
    /// How much of the start is gone.
    lost: usize,
}

impl Kept {
    pub(super) fn add(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);

        // Half of it each time, since moving the rest is not free.
        if self.bytes.len() > MOST {
            self.lost += MOST / 2;
            self.bytes.drain(..MOST / 2);
        }
    }

    pub(super) fn print(&self, mut output: impl Write) -> io::Result<()> {
        if self.lost > 0 {
            writeln!(output, "[the first {} MB are not here]\r", self.lost / (1024 * 1024))?;
        }

        output.write_all(&self.bytes)?;
        output.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn printed(kept: &Kept) -> Vec<u8> {
        let mut output = Vec::new();

        kept.print(&mut output).expect("it writes to memory");
        output
    }

    #[test]
    fn should_give_back_what_it_keeps() {
        let mut kept = Kept::default();

        kept.add(b"one\n");
        kept.add(b"two\n");
        assert_eq!(printed(&kept), b"one\ntwo\n");
    }

    #[test]
    fn should_keep_the_end_of_a_lot_and_say_it() {
        let mut kept = Kept::default();

        for _ in 0..40 {
            kept.add(&vec![b'.'; 1024 * 1024]);
        }

        kept.add(b"the end");

        let output = printed(&kept);

        assert!(output.len() < MOST + 100);
        assert!(output.starts_with(b"[the first 16 MB are not here]"));
        assert!(output.ends_with(b"the end"));
    }
}
