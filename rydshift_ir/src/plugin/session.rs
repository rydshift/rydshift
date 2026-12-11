//! Persistent framed plugin worker (`--serve`) and client session: keeps the back end process,
//! its interned type pools, and any per-process caches alive across multiple requests in a build.

use std::io::{BufReader, BufWriter, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::thread::JoinHandle;

use crate::backend::Codegen;

use super::{Answer, Envelope, Options, answer};

/// A long-lived plugin child process answering length-prefixed binary frames over stdio.
pub struct PluginSession {
    path: PathBuf,
    child: Child,
    stdin: Option<BufWriter<ChildStdin>>,
    stdout: BufReader<ChildStdout>,
    stderr: Option<JoinHandle<Vec<u8>>>,
}

impl PluginSession {
    /// Starts the plugin at `path` in persistent `--serve` mode.
    pub fn spawn(path: &Path) -> Result<Self, String> {
        let mut child = Command::new(path)
            .arg("--serve")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| {
                format!(
                    "rydshift: cannot run the back end at {}: {error}",
                    path.display()
                )
            })?;
        let stdin = child
            .stdin
            .take()
            .ok_or("rydshift: the back end's input was not opened")?;
        let stdout = child
            .stdout
            .take()
            .ok_or("rydshift: the back end's input was not opened")?;
        let mut child_stderr = child
            .stderr
            .take()
            .ok_or("rydshift: the back end's input was not opened")?;
        let stderr = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Err(error) = child_stderr.read_to_end(&mut bytes) {
                eprintln!("rydshift: failed reading back end stderr: {error}");
            }
            bytes
        });
        Ok(Self {
            path: path.to_path_buf(),
            child,
            stdin: Some(BufWriter::new(stdin)),
            stdout: BufReader::new(stdout),
            stderr: Some(stderr),
        })
    }

    /// Sends one request envelope to the live plugin worker and reads its framed answer. Neither
    /// the request nor its bytes are kept while the plugin answers, which a crate's are large.
    pub fn ask(&mut self, envelope: Envelope) -> Result<Answer, String> {
        let bytes = crate::shared::sharing(|| crate::wire::to_vec(&envelope))
            .map_err(|error| format!("cannot write the request to the back end: {error}"))?;
        drop(envelope);
        let len = u64::try_from(bytes.len())
            .map_err(|error| format!("cannot write the request to the back end: {error}"))?;
        let Some(stdin) = self.stdin.as_mut() else {
            return Err("rydshift: the back end's input was not opened".to_owned());
        };
        if let Err(error) = stdin
            .write_all(&len.to_le_bytes())
            .and_then(|()| stdin.write_all(&bytes))
            .and_then(|()| stdin.flush())
        {
            return Err(
                self.failed_or(format!("cannot write the request to the back end: {error}"))
            );
        }
        drop(bytes);
        let mut header = [0u8; 8];
        if let Err(error) = self.stdout.read_exact(&mut header) {
            return Err(self.failed_or(format!(
                "rydshift: the back end at {} answered what is not an answer: {error}",
                self.path.display()
            )));
        }
        let answer_len = usize::try_from(u64::from_le_bytes(header)).map_err(|error| {
            format!(
                "rydshift: the back end at {} answered what is not an answer: {error}",
                self.path.display()
            )
        })?;
        let mut reply = vec![0u8; answer_len];
        if let Err(error) = self.stdout.read_exact(&mut reply) {
            return Err(self.failed_or(format!(
                "rydshift: the back end at {} answered what is not an answer: {error}",
                self.path.display()
            )));
        }
        match crate::wire::from_slice(&reply) {
            Ok(Answer::Failed(message)) => Err(message),
            Ok(answered) => Ok(answered),
            Err(error) => Err(format!(
                "rydshift: the back end at {} answered what is not an answer: {error}",
                self.path.display()
            )),
        }
    }

    fn failed_or(&mut self, fallback: String) -> String {
        self.stdin = None;
        let stderr = self
            .stderr
            .take()
            .and_then(|handle| handle.join().ok())
            .unwrap_or_default();
        match self.child.wait() {
            Ok(status) if !status.success() => format!(
                "rydshift: the back end at {} failed ({}): {}",
                self.path.display(),
                status,
                String::from_utf8_lossy(&stderr).trim()
            ),
            _ => fallback,
        }
    }
}

impl Drop for PluginSession {
    fn drop(&mut self) {
        self.stdin = None;
        if let Err(error) = self.child.wait() {
            eprintln!("rydshift: failed waiting for back end: {error}");
        }
        if let Some(handle) = self.stderr.take()
            && let Err(payload) = handle.join()
        {
            drop(payload);
        }
    }
}

/// Runs the framed `--serve` loop inside the plugin process until standard input reaches EOF.
pub(super) fn serve_loop<B: Codegen>(make: impl Fn(Options) -> B) -> ExitCode {
    let mut input = BufReader::new(std::io::stdin().lock());
    let mut output = BufWriter::new(std::io::stdout().lock());
    let mut cached: Option<(Options, B)> = None;
    let mut buffer = Vec::new();
    let mut header = [0u8; 8];
    loop {
        match read_frame_header(&mut input, &mut header) {
            Ok(true) => {}
            Ok(false) => return ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: cannot read the request: {error}");
                return ExitCode::FAILURE;
            }
        }
        let Ok(len) = usize::try_from(u64::from_le_bytes(header)) else {
            eprintln!("error: cannot read the request: frame length exceeds platform size");
            return ExitCode::FAILURE;
        };
        buffer.resize(len, 0);
        if let Err(error) = input.read_exact(&mut buffer) {
            eprintln!("error: cannot read the request: {error}");
            return ExitCode::FAILURE;
        }
        let envelope = match crate::shared::sharing(|| crate::wire::from_slice::<Envelope>(&buffer))
        {
            Ok(envelope) => envelope,
            Err(error) => {
                eprintln!("error: cannot read the request: {error}");
                return ExitCode::FAILURE;
            }
        };
        // A crate's request is large, and is not kept while it is answered.
        buffer.clear();
        buffer.shrink_to_fit();
        let back_end = match &cached {
            Some((options, _)) if *options == envelope.options => None,
            _ => Some((envelope.options, make(envelope.options))),
        };
        if let Some(fresh) = back_end {
            cached = Some(fresh);
        }
        let Some((_, back_end)) = cached.as_ref() else {
            return ExitCode::FAILURE;
        };
        let answered = answer(back_end, envelope.request).unwrap_or_else(Answer::Failed);
        let reply = match crate::wire::to_vec(&answered) {
            Ok(reply) => reply,
            Err(error) => {
                eprintln!("error: cannot write the answer: {error}");
                return ExitCode::FAILURE;
            }
        };
        let Ok(reply_len) = u64::try_from(reply.len()) else {
            eprintln!("error: cannot write the answer: reply exceeds u64 length");
            return ExitCode::FAILURE;
        };
        let written = output
            .write_all(&reply_len.to_le_bytes())
            .and_then(|()| output.write_all(&reply))
            .and_then(|()| output.flush());
        if let Err(error) = written {
            eprintln!("error: cannot write the answer: {error}");
            return ExitCode::FAILURE;
        }
    }
}

/// Reads an 8-byte length prefix, returning `Ok(false)` on a clean EOF at a frame boundary.
fn read_frame_header(reader: &mut impl Read, header: &mut [u8; 8]) -> std::io::Result<bool> {
    let mut read = 0usize;
    while read < header.len() {
        let Some(slice) = header.get_mut(read..) else {
            break;
        };
        match reader.read(slice) {
            Ok(0) if read == 0 => return Ok(false),
            Ok(0) => {
                return Err(std::io::Error::new(
                    ErrorKind::UnexpectedEof,
                    "truncated request frame header",
                ));
            }
            Ok(bytes_read) => read = read.saturating_add(bytes_read),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(true)
}
