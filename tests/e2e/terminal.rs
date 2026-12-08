use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};

const TIMEOUT: Duration = Duration::from_secs(30);

const SETTLE: Duration = Duration::from_millis(200);

/// A program running in a pseudo terminal, as if a person were using it.
pub struct Terminal {
    child: Box<dyn Child + Send + Sync>,
    master: Box<dyn MasterPty + Send>,
    input: Box<dyn Write + Send>,
    output: Arc<Mutex<Vec<u8>>>,
    reader: JoinHandle<()>,
    seen: usize,
}

impl Terminal {
    pub fn start(
        program: &str,
        args: &[&str],
        variables: &[(&str, PathBuf)],
        folder: &Path,
    ) -> Self {
        let size = PtySize {
            rows: 30,
            cols: 200,
            pixel_width: 0,
            pixel_height: 0,
        };

        let pair = native_pty_system().openpty(size).unwrap();
        let mut command = CommandBuilder::new(program);
        command.args(args);
        command.cwd(folder);

        for (name, value) in variables {
            command.env(name, value);
        }

        let child = pair.slave.spawn_command(command).unwrap();
        let mut source = pair.master.try_clone_reader().unwrap();
        let mut input = pair.master.take_writer().unwrap();

        if cfg!(windows) {
            input.write_all(b"\x1b[1;1R").unwrap();
        }

        let output = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&output);

        let reader = thread::spawn(move || {
            let mut buffer = [0; 4096];

            while let Ok(length @ 1..) = source.read(&mut buffer) {
                sink.lock().unwrap().extend_from_slice(&buffer[..length]);
            }
        });

        Self {
            child,
            master: pair.master,
            input,
            output,
            reader,
            seen: 0,
        }
    }

    /// Waits for `text` to appear after the last match, ignoring spacing.
    pub fn expect(&mut self, text: &str) {
        let wanted = squeeze(text);
        let started = Instant::now();

        loop {
            let screen = visible(&self.output.lock().unwrap());

            if let Some(found) = screen[self.seen..].find(&wanted) {
                self.seen += found + wanted.len();

                return;
            }

            assert!(started.elapsed() < TIMEOUT, "no {text:?} in: {screen}");
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Types after a pause, so the program is ready to read.
    pub fn send(&mut self, keys: &str) {
        thread::sleep(SETTLE);
        self.input.write_all(keys.as_bytes()).unwrap();
        self.input.flush().unwrap();
    }

    /// Waits for the program to end, returning its success and its output without spacing.
    pub fn finish(mut self) -> (bool, String) {
        let started = Instant::now();

        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }

            if started.elapsed() >= TIMEOUT {
                self.child.kill().unwrap();
                panic!("still running: {}", visible(&self.output.lock().unwrap()));
            }

            thread::sleep(Duration::from_millis(20));
        };

        drop(self.input);
        drop(self.master);
        self.reader.join().unwrap();

        (status.success(), visible(&self.output.lock().unwrap()))
    }
}

/// The printed text without escape sequences or spacing.
fn visible(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut chars = text.chars();
    let mut plain = String::new();

    while let Some(c) = chars.next() {
        if c != '\x1b' {
            plain.push(c);

            continue;
        }

        match chars.next() {
            Some('[') => {
                chars.find(|c| ('@'..='~').contains(c));
            }
            Some(']') => {
                chars.find(|&c| c == '\x07');
            }
            _ => {}
        }
    }

    squeeze(&plain)
}

fn squeeze(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect()
}
