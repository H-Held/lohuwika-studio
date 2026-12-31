// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Engine process whose standard output is read line by line on its own
//! thread: the live stream (studio#022) and the live edit session
//! (studio#012).

use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;

use crate::Error;
use crate::live::{LiveEnd, send_lines};
use crate::report::{joined, spawn_line_reader};

pub(crate) struct LineProcess {
    child: Child,
    stdout: Option<JoinHandle<()>>,
    stderr: Option<JoinHandle<String>>,
    lines: Receiver<String>,
}

impl LineProcess {
    /// Starts `engine` with `args`.
    pub(crate) fn spawn(
        engine: PathBuf,
        args: impl IntoIterator<Item = impl AsRef<OsStr>>,
        stdin: Stdio,
    ) -> Result<Self, Error> {
        let mut child = Command::new(&engine)
            .args(args)
            .stdin(stdin)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| Error::CannotStartEngine {
                path: engine,
                reason: error.to_string(),
            })?;
        let (send, lines) = channel();
        let stdout = send_lines(child.stdout.take(), send);
        // Standard error is small (notices, the statistics table): kept whole.
        let stderr = spawn_line_reader(child.stderr.take(), channel().0);
        Ok(Self {
            child,
            stdout,
            stderr,
            lines,
        })
    }

    pub(crate) fn id(&self) -> u32 {
        self.child.id()
    }

    /// Standard input, once, when it was started with a pipe.
    pub(crate) const fn take_stdin(&mut self) -> Option<ChildStdin> {
        self.child.stdin.take()
    }

    /// Lines of standard output since the last call.
    pub(crate) fn lines(&self) -> impl Iterator<Item = String> {
        self.lines.try_iter()
    }

    /// Exit code once the process ended by itself; `None`: it runs.
    /// `Some(None)`: ended without one.
    pub(crate) fn exit_code(&mut self) -> Option<Option<i32>> {
        match self.child.try_wait() {
            Ok(None) => None,
            Ok(Some(status)) => Some(status.code()),
            Err(_) => Some(None),
        }
    }

    /// The end of a process with `exit_code` and the lines not yet read.
    pub(crate) fn finish(self, exit_code: Option<i32>) -> (LiveEnd, Vec<String>) {
        if let Some(thread) = self.stdout {
            let _ = thread.join();
        }
        let stderr = joined(self.stderr);
        // The reader ended: every line is in the channel now.
        let rest = self.lines.try_iter().collect();
        (LiveEnd { exit_code, stderr }, rest)
    }

    /// Ends the process; it is gone when this returns.
    pub(crate) fn kill(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        drop(self.lines);
        if let Some(thread) = self.stdout {
            let _ = thread.join();
        }
        let _ = joined(self.stderr);
    }
}
