//! Runs one child process to its end: feeds its input, collects its output and enforces the
//! limits. Everything specific to an operating system is in the `platform` module.

use super::platform::Scope;
use super::{ProcessCause, ProcessDiagnostic, ProcessReport};
use std::io::{self, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// Bytes a stream thread reads at once.
const CHUNK: usize = 8 * 1024;
/// Chunks waiting between the stream threads and the supervisor. A child that writes faster
/// than that is slowed down by its full pipe.
const QUEUE: usize = 16;
/// Longest pause between two looks at the child's exit status, which has no event.
const MAX_PAUSE: Duration = Duration::from_millis(20);
/// Time for output that is already in the pipes to arrive after the child was stopped. A
/// process that inherited a pipe can keep it open for longer.
const DRAIN_GRACE: Duration = Duration::from_millis(200);
/// Time for stopped processes to disappear.
const CLEANUP_GRACE: Duration = Duration::from_secs(1);

/// The result of a child process: a report, or the reason why there is no regular result.
pub(super) type Outcome = Result<ProcessReport, (ProcessCause, ProcessReport)>;

enum Event {
    Output(Stream, Vec<u8>),
    Eof(Stream),
    Failed(&'static str, io::Error),
    /// Nothing but a reason to look at the cancellation flag.
    Wake,
}

#[derive(Debug, Clone, Copy)]
enum Stream {
    Stdout,
    Stderr,
}

#[derive(Default)]
struct Capture {
    bytes: Vec<u8>,
    complete: bool,
}

/// Asks a running supervisor to stop its child.
#[derive(Clone)]
pub(super) struct Canceller {
    requested: Arc<AtomicBool>,
    events: SyncSender<Event>,
}

impl Canceller {
    pub(super) fn cancel(&self) {
        self.requested.store(true, Ordering::Release);
        // A full queue means the supervisor is awake anyway.
        let _ = self.events.try_send(Event::Wake);
    }
}

pub(super) struct Supervisor {
    child: Child,
    scope: Scope,
    program: String,
    limit: usize,
    canceller: Canceller,
    events: Receiver<Event>,
    stdout: Capture,
    stderr: Capture,
    /// `Some(None)` when the child is gone but its exit status is unknown.
    exit: Option<Option<ExitStatus>>,
    cause: Option<ProcessCause>,
    diagnostics: Vec<ProcessDiagnostic>,
}

impl Supervisor {
    /// Start `command` and the threads that serve its pipes.
    pub(super) fn start(
        mut command: Command,
        program: &str,
        managed: bool,
        stdin: Option<Vec<u8>>,
        limit: usize,
    ) -> io::Result<Self> {
        let stdin = stdin.filter(|input| !input.is_empty());
        command
            .stdin(if stdin.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let (child, scope) = Scope::spawn(&mut command, managed)?;
        let (sender, events) = sync_channel(QUEUE);
        // From here on, an early return drops `this`, which stops the child.
        let mut this = Self {
            child,
            scope,
            program: program.to_owned(),
            limit,
            canceller: Canceller {
                requested: Arc::new(AtomicBool::new(false)),
                events: sender.clone(),
            },
            events,
            stdout: Capture::default(),
            stderr: Capture::default(),
            exit: None,
            cause: None,
            diagnostics: Vec::new(),
        };
        if let Some(pipe) = this.child.stdout.take() {
            read_stream(pipe, Stream::Stdout, sender.clone())?;
        }
        if let Some(pipe) = this.child.stderr.take() {
            read_stream(pipe, Stream::Stderr, sender.clone())?;
        }
        if let (Some(pipe), Some(input)) = (this.child.stdin.take(), stdin) {
            write_stream(pipe, input, sender)?;
        }
        Ok(this)
    }

    pub(super) fn id(&self) -> u32 {
        self.child.id()
    }

    pub(super) fn canceller(&self) -> Canceller {
        self.canceller.clone()
    }

    /// Serve the child until it has ended, its output is collected and its scope is closed.
    pub(super) fn finish(mut self, deadline: Option<Instant>) -> Outcome {
        let mut timed_out = false;
        let mut stopped_at = None;
        let mut gone_at = None;
        let mut pause = Duration::from_millis(1);

        loop {
            let wait = match deadline {
                Some(at) if stopped_at.is_none() => {
                    pause.min(at.saturating_duration_since(Instant::now()))
                }
                _ => pause,
            };
            match self.events.recv_timeout(wait) {
                Ok(event) => {
                    self.handle(event);
                    pause = Duration::from_millis(1);
                    // Look at output before the deadline, so that too much output is reported
                    // as such, but not for so long that the output can postpone the deadline.
                    for event in self.events.try_iter().take(QUEUE).collect::<Vec<_>>() {
                        self.handle(event);
                    }
                }
                Err(RecvTimeoutError::Timeout) => pause = (pause * 2).min(MAX_PAUSE),
                // Not reachable while `self.canceller` holds a sender.
                Err(RecvTimeoutError::Disconnected) => thread::sleep(wait),
            }

            if self.exit.is_none() {
                match self.scope.try_wait(&mut self.child) {
                    Ok(None) => {}
                    Ok(status) => self.exit = Some(status),
                    // For example, a host that ignores `SIGCHLD` never sees an exit status.
                    Err(e) => {
                        self.diagnostics.push(ProcessDiagnostic::new(
                            "reap child",
                            Some(e.kind()),
                            "the child's exit status was lost",
                        ));
                        if !timed_out {
                            self.fail("wait for process", &e);
                        }
                        self.exit = Some(None);
                    }
                }
            }
            let now = Instant::now();
            let captured = self.stdout.complete && self.stderr.complete;
            if self.exit.is_some() {
                gone_at.get_or_insert(now);
            }

            if stopped_at.is_none() && !(captured && self.exit.is_some()) {
                if self.cause.is_none() && !self.cancelled() {
                    timed_out = deadline.map_or(false, |at| now >= at);
                }
                if timed_out || self.cause.is_some() || self.cancelled() {
                    stopped_at = Some(now);
                    if self.exit.is_none() {
                        if let Err(e) = self.scope.kill(&mut self.child) {
                            self.diagnostics.push(ProcessDiagnostic::new(
                                "terminate child",
                                Some(e.kind()),
                                e.to_string(),
                            ));
                        }
                    }
                }
            }

            let since = |at: Option<Instant>| at.map_or(Duration::ZERO, |at| now - at);
            if self.exit.is_none() {
                if since(stopped_at) >= CLEANUP_GRACE {
                    self.abandon();
                    break;
                }
                continue;
            }
            if !captured && since(stopped_at) < DRAIN_GRACE {
                continue;
            }
            if self.scope.is_closed() {
                break;
            }
            if since(gone_at) >= CLEANUP_GRACE {
                self.diagnostics.push(ProcessDiagnostic::new(
                    "close process scope",
                    None,
                    "processes of the managed scope were stopped but have not disappeared yet",
                ));
                break;
            }
        }
        self.outcome(timed_out)
    }

    fn cancelled(&self) -> bool {
        self.canceller.requested.load(Ordering::Acquire)
    }

    fn fail(&mut self, op: &'static str, error: &io::Error) {
        // The first cause wins; later failures are consequences.
        if self.cause.is_none() {
            self.cause = Some(ProcessCause::Io {
                op,
                target: self.program.clone(),
                kind: error.kind(),
                message: error.to_string(),
            });
        }
    }

    fn handle(&mut self, event: Event) {
        let (stream, bytes) = match event {
            Event::Output(stream, bytes) => (stream, bytes),
            Event::Eof(Stream::Stdout) => return self.stdout.complete = true,
            Event::Eof(Stream::Stderr) => return self.stderr.complete = true,
            Event::Failed(op, error) => return self.fail(op, &error),
            Event::Wake => return,
        };
        let capture = match stream {
            Stream::Stdout => &mut self.stdout,
            Stream::Stderr => &mut self.stderr,
        };
        let keep = bytes.len().min(self.limit - capture.bytes.len());
        capture.bytes.extend_from_slice(&bytes[..keep]);
        if keep < bytes.len() && self.cause.is_none() {
            self.cause = Some(ProcessCause::OutputLimit(format!(
                "{} of `{}` exceeded {} bytes",
                match stream {
                    Stream::Stdout => "stdout",
                    Stream::Stderr => "stderr",
                },
                self.program,
                self.limit
            )));
        }
    }

    /// Give up on a child that cannot be stopped. A thread collects its exit status later.
    fn abandon(&mut self) {
        self.diagnostics.push(ProcessDiagnostic::new(
            "reap child",
            None,
            "the child is still running after it was told to stop",
        ));
        self.fail(
            "terminate child",
            &io::Error::new(io::ErrorKind::TimedOut, "the child does not stop"),
        );
    }

    fn outcome(mut self, timed_out: bool) -> Outcome {
        let exit = self.exit.flatten().map(super::platform::exit_of);
        let report = ProcessReport::new(
            std::mem::take(&mut self.stdout.bytes),
            std::mem::take(&mut self.stderr.bytes),
            self.stdout.complete,
            self.stderr.complete,
            exit,
            timed_out,
            std::mem::take(&mut self.diagnostics),
        );
        match self.cause.take() {
            Some(cause) => Err((cause, report)),
            None => Ok(report),
        }
    }
}

impl Drop for Supervisor {
    /// Stop a child that is still running, because setting up its supervision failed or
    /// because it was abandoned, and collect its exit status without blocking.
    fn drop(&mut self) {
        if self.exit.is_none() {
            let _ = self.scope.kill(&mut self.child);
            if let Ok(None) = self.scope.try_wait(&mut self.child) {
                super::platform::reap_later(&mut self.child);
            }
        }
    }
}

fn read_stream(
    mut pipe: impl Read + Send + 'static,
    stream: Stream,
    events: SyncSender<Event>,
) -> io::Result<()> {
    thread::Builder::new()
        .name("rhai-sys-read".into())
        .spawn(move || loop {
            let mut buffer = vec![0; CHUNK];
            let event = match pipe.read(&mut buffer) {
                Ok(0) => Event::Eof(stream),
                Ok(n) => {
                    buffer.truncate(n);
                    Event::Output(stream, buffer)
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => Event::Failed("read process output", e),
            };
            let last = !matches!(event, Event::Output(..));
            // Sending fails once the supervisor has finished.
            if events.send(event).is_err() || last {
                return;
            }
        })
        .map(|_| ())
}

fn write_stream(
    mut pipe: impl Write + Send + 'static,
    input: Vec<u8>,
    events: SyncSender<Event>,
) -> io::Result<()> {
    thread::Builder::new()
        .name("rhai-sys-write".into())
        .spawn(move || match pipe.write_all(&input) {
            // A child may exit or close its input without reading all of it.
            Err(e) if e.kind() != io::ErrorKind::BrokenPipe => {
                let _ = events.send(Event::Failed("write process stdin", e));
            }
            _ => {}
        })
        .map(|_| ())
}
