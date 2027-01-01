use std::{
    io::{self, Read},
    os::{
        fd::{AsFd, BorrowedFd},
        unix::net::UnixStream,
    },
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use signal_hook::{flag, low_level::pipe};

/// Signals that arrive while a command works. Instead of stopping us, they wait
/// until somebody looks.
#[derive(Debug)]
pub(super) struct Signals {
    /// Has something to read each time that one arrives.
    reader: UnixStream,
    seen: Vec<(i32, Arc<AtomicBool>)>,
}

impl Signals {
    pub(super) fn listen(signals: &[i32]) -> io::Result<Self> {
        let (reader, writer) = UnixStream::pair()?;
        let listen = |signal: &i32| {
            let flag = Arc::new(AtomicBool::new(false));

            flag::register(*signal, Arc::clone(&flag))?;
            pipe::register(*signal, writer.try_clone()?)?;

            Ok((*signal, flag))
        };
        let seen = signals.iter().map(listen).collect::<io::Result<_>>()?;

        reader.set_nonblocking(true)?;

        Ok(Self { reader, seen })
    }

    /// Those that have arrived since the last time.
    pub(super) fn take(&mut self) -> Vec<i32> {
        let mut bytes = [0; 64];

        while matches!(self.reader.read(&mut bytes), Ok(1..)) {}

        self.seen
            .iter()
            .filter(|(_, flag)| flag.swap(false, Ordering::Relaxed))
            .map(|(signal, _)| *signal)
            .collect()
    }
}

impl AsFd for Signals {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.reader.as_fd()
    }
}

#[cfg(test)]
mod tests {
    use signal_hook::{consts::SIGUSR1, low_level::raise};

    use super::*;

    #[test]
    fn should_keep_a_signal_until_somebody_looks() {
        let mut signals = Signals::listen(&[SIGUSR1]).expect("it can listen");

        assert_eq!(signals.take(), [] as [i32; 0]);
        raise(SIGUSR1).expect("it can be raised");
        raise(SIGUSR1).expect("it can be raised");
        assert_eq!(signals.take(), [SIGUSR1]);
        assert_eq!(signals.take(), [] as [i32; 0]);
    }
}
