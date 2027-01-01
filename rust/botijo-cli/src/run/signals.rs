use std::{
    io,
    os::{
        fd::{AsFd, BorrowedFd},
        unix::net::UnixStream,
    },
};

use signal_hook::{
    iterator::{backend::SignalDelivery, exfiltrator::WithOrigin},
    low_level::siginfo::Origin,
};

/// Signals that arrive while a command works. Instead of stopping us, they wait
/// until somebody looks. It has something to read each time that one arrives.
#[derive(Debug)]
pub(super) struct Signals(SignalDelivery<UnixStream, WithOrigin>);

impl Signals {
    pub(super) fn listen(signals: &[i32]) -> io::Result<Self> {
        let (reader, writer) = UnixStream::pair()?;

        SignalDelivery::with_pipe(reader, writer, WithOrigin::default(), signals).map(Self)
    }

    /// Those that have arrived since the last time, and who has sent them.
    pub(super) fn take(&mut self) -> Vec<Origin> {
        self.0.pending().collect()
    }
}

impl AsFd for Signals {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.get_read().as_fd()
    }
}

#[cfg(test)]
mod tests {
    use std::process;

    use signal_hook::{consts::SIGUSR1, low_level::raise};

    use super::*;

    #[test]
    fn should_keep_a_signal_until_somebody_looks() {
        let mut signals = Signals::listen(&[SIGUSR1]).expect("it can listen");

        assert_eq!(signals.take(), [] as [Origin; 0]);
        raise(SIGUSR1).expect("it can be raised");

        let origins = signals.take();
        let sender = origins[0].process.expect("somebody has sent it");

        assert_eq!((origins.len(), origins[0].signal), (1, SIGUSR1));
        assert_eq!(sender.pid.cast_unsigned(), process::id());
        assert_eq!(signals.take(), [] as [Origin; 0]);
    }
}
