//! A program called within its bounds.
//!
//! One call runs one program as a process group of its own, with no input,
//! and keeps what it wrote on both pipes while the two together stay within
//! the output limit. Crossing the limit or reaching the deadline kills and
//! reaps the whole group before the call returns.

use nix::fcntl::{fcntl, FcntlArg, OFlag};
use nix::sys::signal::{killpg, Signal};
use nix::unistd::Pid;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::generated::{Bounds, Program};

/// What a called program returned: how it ended, and what it wrote.
#[derive(Debug)]
pub struct Returned {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Why a call returned nothing. Except for `Bounds` and `Spawn`, the program
/// ran, in part or whole.
#[derive(Debug)]
pub enum Unreturned {
    /// The bounds name no moment to end at, or no output to keep.
    Bounds,
    Spawn(std::io::Error),
    Pipe(std::io::Error),
    Wait(std::io::Error),
    Deadline,
    OutputLimit,
}

impl std::fmt::Display for Unreturned {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for Unreturned {}

/// The bounds of one call, as the moment it ends at and the bytes it keeps.
pub trait Bounding {
    /// The moment a call beginning now ends at: `None` when the timeout is
    /// not positive or reaches past what the clock can name.
    fn deadline(&self) -> Option<Instant>;

    /// The bytes of output kept: `None` when the limit is not positive.
    fn output_limit(&self) -> Option<usize>;
}

impl Bounding for Bounds {
    fn deadline(&self) -> Option<Instant> {
        let timeout = Duration::from_millis(u64::try_from(self.timeout.0).ok()?);
        if timeout.is_zero() {
            return None;
        }
        Instant::now().checked_add(timeout)
    }

    fn output_limit(&self) -> Option<usize> {
        usize::try_from(self.output_limit.0)
            .ok()
            .filter(|limit| *limit > 0)
    }
}

/// What can be called: a program, with its arguments, within its bounds.
pub trait Callable {
    /// Runs the program with `arguments`, within `bounds`, and hands back
    /// what it returned.
    fn call(&self, arguments: &[String], bounds: &Bounds) -> Result<Returned, Unreturned>;
}

impl Callable for Program {
    fn call(&self, arguments: &[String], bounds: &Bounds) -> Result<Returned, Unreturned> {
        let (Some(deadline), Some(output_limit)) = (bounds.deadline(), bounds.output_limit())
        else {
            return Err(Unreturned::Bounds);
        };
        let mut command = Command::new(&self.0);
        command
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        let mut child = command.spawn().map_err(Unreturned::Spawn)?;
        let Some(mut stdout) = child.stdout.take() else {
            terminate(&mut child);
            return Err(Unreturned::Pipe(std::io::Error::other(
                "stdout pipe was not created",
            )));
        };
        let Some(mut stderr) = child.stderr.take() else {
            terminate(&mut child);
            return Err(Unreturned::Pipe(std::io::Error::other(
                "stderr pipe was not created",
            )));
        };
        if let Err(error) = nonblocking(&stdout).and_then(|()| nonblocking(&stderr)) {
            terminate(&mut child);
            return Err(error);
        }

        let mut out = Vec::new();
        let mut err = Vec::new();
        let mut out_open = true;
        let mut err_open = true;
        let mut exited = None;
        let mut buffer = [0_u8; 8192];
        loop {
            let mut progressed = false;
            if out_open {
                match stdout.read(&mut buffer) {
                    Ok(0) => out_open = false,
                    Ok(length) => {
                        progressed = true;
                        if !retain(&mut out, &buffer[..length], err.len(), output_limit) {
                            terminate(&mut child);
                            return Err(Unreturned::OutputLimit);
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        terminate(&mut child);
                        return Err(Unreturned::Pipe(error));
                    }
                }
            }
            if err_open {
                match stderr.read(&mut buffer) {
                    Ok(0) => err_open = false,
                    Ok(length) => {
                        progressed = true;
                        if !retain(&mut err, &buffer[..length], out.len(), output_limit) {
                            terminate(&mut child);
                            return Err(Unreturned::OutputLimit);
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        terminate(&mut child);
                        return Err(Unreturned::Pipe(error));
                    }
                }
            }
            if exited.is_none() {
                match child.try_wait() {
                    Ok(status) => exited = status,
                    Err(error) => {
                        terminate(&mut child);
                        return Err(Unreturned::Wait(error));
                    }
                }
            }
            if let Some(status) = exited {
                if !out_open && !err_open {
                    return Ok(Returned {
                        status,
                        stdout: out,
                        stderr: err,
                    });
                }
            }
            if Instant::now() >= deadline {
                terminate(&mut child);
                return Err(Unreturned::Deadline);
            }
            if !progressed {
                let remaining = deadline.saturating_duration_since(Instant::now());
                wait_for_output(&stdout, &stderr, out_open, err_open, remaining)
                    .map_err(Unreturned::Pipe)?;
            }
        }
    }
}

fn wait_for_output(
    stdout: &impl std::os::fd::AsRawFd,
    stderr: &impl std::os::fd::AsRawFd,
    stdout_open: bool,
    stderr_open: bool,
    remaining: Duration,
) -> std::io::Result<()> {
    let mut descriptors = [
        libc::pollfd {
            fd: stdout.as_raw_fd(),
            events: if stdout_open { libc::POLLIN | libc::POLLHUP } else { 0 },
            revents: 0,
        },
        libc::pollfd {
            fd: stderr.as_raw_fd(),
            events: if stderr_open { libc::POLLIN | libc::POLLHUP } else { 0 },
            revents: 0,
        },
    ];
    let milliseconds = remaining.as_millis().min(i32::MAX as u128) as i32;
    // SAFETY: `descriptors` is a valid mutable array for the duration of this call.
    let result = unsafe { libc::poll(descriptors.as_mut_ptr(), descriptors.len() as _, milliseconds) };
    if result < 0 {
        let error = std::io::Error::last_os_error();
        // A child exit may interrupt poll before its pipe hangup is observed.
        // Returning to the outer loop preserves the same absolute deadline and
        // lets it drain both pipes and reap the child.
        if error.kind() == std::io::ErrorKind::Interrupted {
            Ok(())
        } else {
            Err(error)
        }
    } else {
        Ok(())
    }
}

fn nonblocking(pipe: &impl std::os::fd::AsFd) -> Result<(), Unreturned> {
    let current = fcntl(pipe, FcntlArg::F_GETFL).map_err(nix_pipe_error)?;
    let flags = OFlag::from_bits_truncate(current);
    fcntl(pipe, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK)).map_err(nix_pipe_error)?;
    Ok(())
}

fn nix_pipe_error(error: nix::errno::Errno) -> Unreturned {
    Unreturned::Pipe(std::io::Error::from_raw_os_error(error as i32))
}

fn retain(target: &mut Vec<u8>, bytes: &[u8], other: usize, limit: usize) -> bool {
    let Some(total) = target
        .len()
        .checked_add(other)
        .and_then(|held| held.checked_add(bytes.len()))
    else {
        return false;
    };
    if total > limit {
        return false;
    }
    target.extend_from_slice(bytes);
    true
}

fn terminate(child: &mut Child) {
    let _ = killpg(Pid::from_raw(child.id() as i32), Signal::SIGKILL);
    let _ = child.wait();
}
