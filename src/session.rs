use crate::{settings::Settings, theme};
use alacritty_terminal::{
    Term,
    event::{Event, EventListener, WindowSize},
    grid::{Dimensions, Scroll},
    vte::ansi,
};
use eframe::egui;
use parking_lot::Mutex;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::os::{
    fd::{AsRawFd, FromRawFd, OwnedFd},
    unix::{ffi::OsStrExt, net::UnixStream},
};
use std::{
    collections::VecDeque,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub columns: usize,
    pub rows: usize,
}
impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows
    }
    fn screen_lines(&self) -> usize {
        self.rows
    }
    fn columns(&self) -> usize {
        self.columns
    }
}
/// One terminal cell in device pixels. Zero until the pane is first laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellPixels {
    pub width: u16,
    pub height: u16,
}
#[derive(Clone, Debug)]
pub struct CommandRecord {
    pub command: String,
    pub cwd: String,
    pub started: Instant,
    pub duration: Option<Duration>,
    pub exit_code: Option<i32>,
    pub output: Arc<Vec<u8>>,
    pub output_truncated: bool,
}
#[derive(Default)]
pub struct Metadata {
    pub revision: u64,
    pub title: String,
    pub cwd: String,
    pub commands: VecDeque<CommandRecord>,
    pub integrated: bool,
    pub error: Option<String>,
    /// A program rang the bell (BEL) since the UI last looked.
    pub bell: bool,
}
/// Bounded OSC observer. Parsing state survives arbitrary PTY read boundaries.
#[derive(Default)]
pub struct ShellObserver {
    state: u8,
    data: Vec<u8>,
    output: Vec<u8>,
    recording: bool,
    output_truncated: bool,
}
impl ShellObserver {
    pub fn advance(&mut self, bytes: &[u8], meta: &mut Metadata) {
        let mut index = 0;
        while index < bytes.len() {
            // Ordinary output contains no shell metadata. Once capture is full,
            // SIMD-scan directly to the next escape instead of visiting each byte.
            if self.state == 0 && (!self.recording || self.output_truncated) {
                let Some(offset) = memchr::memchr(0x1b, &bytes[index..]) else {
                    break;
                };
                index += offset;
            }
            let byte = bytes[index];
            index += 1;
            if self.recording {
                if self.output.len() < 32_768 {
                    self.output.push(byte);
                } else {
                    self.output_truncated = true;
                }
            }
            match (self.state, byte) {
                (0, 0x1b) => self.state = 1,
                (1, b']') => {
                    self.data.clear();
                    self.state = 2;
                }
                (1, 0x1b) => {}
                (1, _) => self.state = 0,
                (2, 0x07) | (3, b'\\') => {
                    self.finish(meta);
                    self.state = 0;
                }
                (2, 0x1b) => self.state = 3,
                (2, _) => {
                    if self.data.len() < 16_384 {
                        self.data.push(byte);
                    } else {
                        self.state = 4;
                        self.data.clear();
                    }
                }
                (3, _) => {
                    self.data.clear();
                    self.state = 0;
                }
                (4, 0x07) => self.state = 0,
                (4, 0x1b) => self.state = 5,
                (5, b'\\') => self.state = 0,
                (5, _) => self.state = 4,
                _ => {}
            }
        }
    }
    fn finish(&mut self, meta: &mut Metadata) {
        let Ok(text) = std::str::from_utf8(&self.data) else {
            return;
        };
        let Some(payload) = text.strip_prefix("777;") else {
            return;
        };
        let Some((kind, value)) = payload.split_once(';') else {
            return;
        };
        meta.revision = meta.revision.wrapping_add(1);
        match kind {
            "cwd" => {
                meta.cwd = value.to_owned();
                meta.integrated = true;
            }
            "command" => {
                self.output.clear();
                self.output_truncated = false;
                self.recording = true;
                if meta.commands.len() == 500 {
                    meta.commands.pop_front();
                }
                meta.commands.push_back(CommandRecord {
                    command: value.to_owned(),
                    cwd: meta.cwd.clone(),
                    started: Instant::now(),
                    duration: None,
                    exit_code: None,
                    output: Arc::default(),
                    output_truncated: false,
                });
            }
            "done" => {
                self.recording = false;
                if let Some(last) = meta.commands.back_mut().filter(|c| c.duration.is_none()) {
                    last.duration = Some(last.started.elapsed());
                    last.exit_code = value.parse().ok();
                    last.output = Arc::new(std::mem::take(&mut self.output));
                    last.output_truncated = self.output_truncated;
                }
            }
            _ => {}
        }
    }
}
#[derive(Clone)]
pub struct Listener {
    tx: SyncSender<Vec<u8>>,
    meta: Arc<Mutex<Metadata>>,
    size: Arc<Mutex<Size>>,
    cell: Arc<Mutex<CellPixels>>,
    ctx: egui::Context,
}
impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        let response = match event {
            Event::Title(title) => {
                self.meta.lock().title = title;
                None
            }
            Event::ResetTitle => {
                self.meta.lock().title.clear();
                None
            }
            Event::Bell => {
                self.meta.lock().bell = true;
                self.ctx.request_repaint();
                None
            }
            Event::PtyWrite(text) => Some(text),
            Event::TextAreaSizeRequest(format) => {
                let size = *self.size.lock();
                let cell = *self.cell.lock();
                Some(format(WindowSize {
                    num_lines: size.rows as u16,
                    num_cols: size.columns as u16,
                    cell_width: cell.width,
                    cell_height: cell.height,
                }))
            }
            Event::ColorRequest(i, format) => {
                let c = if i < 256 {
                    theme::indexed(i)
                } else if i == 257 {
                    theme::p().background
                } else {
                    theme::p().text
                };
                Some(format(ansi::Rgb {
                    r: c.r(),
                    g: c.g(),
                    b: c.b(),
                }))
            }
            // An application cannot read or overwrite the system clipboard through OSC 52.
            _ => None,
        };
        if let Some(text) = response {
            let _ = self.tx.try_send(text.into_bytes());
        }
    }
}
pub struct Session {
    pub terminal: Arc<Mutex<Term<Listener>>>,
    pub metadata: Arc<Mutex<Metadata>>,
    pub generation: Arc<AtomicU64>,
    pub exited: Arc<AtomicBool>,
    pub bytes_read: Arc<AtomicU64>,
    tx: Option<SyncSender<Vec<u8>>>,
    master: Box<dyn MasterPty + Send>,
    child: Option<Box<dyn Child + Send + Sync>>,
    stop_reader: UnixStream,
    size: Arc<Mutex<Size>>,
    cell: Arc<Mutex<CellPixels>>,
}
impl Session {
    pub fn spawn(settings: &Settings, cwd: &Path, ctx: egui::Context) -> Result<Self, String> {
        Self::spawn_with(settings, cwd, ctx, None)
    }
    /// Runs `script` through the user's login shell (so its PATH applies) instead of an
    /// interactive shell. No shell integration: the pane hosts one program.
    pub fn spawn_script(
        settings: &Settings,
        cwd: &Path,
        ctx: egui::Context,
        script: &str,
    ) -> Result<Self, String> {
        Self::spawn_with(settings, cwd, ctx, Some(script))
    }
    fn spawn_with(
        settings: &Settings,
        cwd: &Path,
        ctx: egui::Context,
        script: Option<&str>,
    ) -> Result<Self, String> {
        let size = Size {
            columns: 100,
            rows: 30,
        };
        let pair = native_pty_system()
            .openpty(pty_size(size, CellPixels::default()))
            .map_err(|e| e.to_string())?;
        let mut command = CommandBuilder::new(&settings.shell);
        command.arg("-l");
        if let Some(script) = script {
            command.args(["-c", script]);
        }
        command.cwd(cwd);
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        command.env("TERM_PROGRAM", "Lyn");
        command.env("TERM_PROGRAM_VERSION", env!("CARGO_PKG_VERSION"));
        if script.is_none()
            && Path::new(&settings.shell)
                .file_name()
                .is_some_and(|s| s == "zsh")
        {
            let dir = install_shell()?;
            command.env("LYN_SHELL_DIR", &dir);
            command.env(
                "LYN_USER_ZDOTDIR",
                std::env::var_os("ZDOTDIR").unwrap_or_default(),
            );
            command.env("ZDOTDIR", dir);
        }
        let child = pair
            .slave
            .spawn_command(command)
            .map_err(|e| format!("Cannot start {}: {e}", settings.shell))?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let mut writer = pair.master.take_writer().map_err(|e| e.to_string())?;
        let raw_fd = pair
            .master
            .as_raw_fd()
            .ok_or("PTY has no file descriptor")?;
        // Own the descriptor used by poll, so closing the view cannot race fd reuse.
        let fd = unsafe { libc::dup(raw_fd) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let poll_fd = unsafe { OwnedFd::from_raw_fd(fd) };
        let (stop_reader, cancel) = UnixStream::pair().map_err(|e| e.to_string())?;
        // A stalled child cannot consume unbounded memory or block the UI thread.
        let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(128);
        let metadata = Arc::new(Mutex::new(Metadata {
            cwd: cwd.display().to_string(),
            ..Default::default()
        }));
        let shared_size = Arc::new(Mutex::new(size));
        let shared_cell = Arc::new(Mutex::new(CellPixels::default()));
        let listener = Listener {
            tx: tx.clone(),
            meta: metadata.clone(),
            size: shared_size.clone(),
            cell: shared_cell.clone(),
            ctx: ctx.clone(),
        };
        let config = alacritty_terminal::term::Config {
            scrolling_history: settings.scrollback,
            osc52: alacritty_terminal::term::Osc52::Disabled,
            ..Default::default()
        };
        let terminal = Arc::new(Mutex::new(Term::new(config, &size, listener)));
        let generation = Arc::new(AtomicU64::new(1));
        let exited = Arc::new(AtomicBool::new(false));
        let bytes_read = Arc::new(AtomicU64::new(0));
        let stop = exited.clone();
        let write_meta = metadata.clone();
        let write_ctx = ctx.clone();
        thread::Builder::new()
            .name("lyn-input".into())
            .spawn(move || {
                while let Ok(bytes) = rx.recv() {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    if let Err(e) = writer.write_all(&bytes) {
                        write_meta.lock().error = Some(format!("PTY input: {e}"));
                        write_ctx.request_repaint();
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let term = terminal.clone();
        let meta = metadata.clone();
        let gen_counter = generation.clone();
        let done = exited.clone();
        let count = bytes_read.clone();
        thread::Builder::new()
            .name("lyn-output".into())
            .spawn(move || {
                let mut parser: ansi::Processor = ansi::Processor::new();
                let mut observer = ShellObserver::default();
                let mut buffer = [0u8; 65536];
                loop {
                    let timeout = parser
                        .sync_timeout()
                        .sync_timeout()
                        .map(|deadline| {
                            deadline
                                .saturating_duration_since(Instant::now())
                                .as_millis()
                                .min(i32::MAX as u128) as i32
                        })
                        .unwrap_or(-1);
                    let mut fds = [
                        libc::pollfd {
                            fd: poll_fd.as_raw_fd(),
                            events: libc::POLLIN,
                            revents: 0,
                        },
                        libc::pollfd {
                            fd: cancel.as_raw_fd(),
                            events: libc::POLLIN,
                            revents: 0,
                        },
                    ];
                    // Blocks indefinitely when idle; only synchronized updates have a deadline.
                    let ready = unsafe { libc::poll(fds.as_mut_ptr(), 2, timeout) };
                    if ready < 0 {
                        if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
                        {
                            continue;
                        }
                        break;
                    }
                    if fds[1].revents != 0 {
                        break;
                    }
                    if ready == 0 {
                        parser.stop_sync(&mut *term.lock());
                        gen_counter.fetch_add(1, Ordering::Release);
                        ctx.request_repaint();
                        continue;
                    }
                    match reader.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(n) => {
                            // Release the terminal lock between bounded chunks so rendering stays responsive.
                            for chunk in buffer[..n].chunks(8192) {
                                parser.advance(&mut *term.lock(), chunk);
                            }
                            observer.advance(&buffer[..n], &mut meta.lock());
                            count.fetch_add(n as u64, Ordering::Relaxed);
                            gen_counter.fetch_add(1, Ordering::Release);
                            ctx.request_repaint();
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
                done.store(true, Ordering::Release);
                ctx.request_repaint();
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            terminal,
            metadata,
            generation,
            exited,
            bytes_read,
            tx: Some(tx),
            master: pair.master,
            child: Some(child),
            stop_reader,
            size: shared_size,
            cell: shared_cell,
        })
    }
    /// The shell's working folder as the kernel reports it. Unlike `metadata.cwd`, which
    /// comes from an escape sequence any program's output can forge, this can't be spoofed,
    /// so use it wherever the folder decides what runs.
    pub fn shell_cwd(&self) -> Option<PathBuf> {
        let pid = self.child.as_ref()?.process_id()? as libc::c_int;
        let mut info: libc::proc_vnodepathinfo = unsafe { std::mem::zeroed() };
        let size = std::mem::size_of::<libc::proc_vnodepathinfo>() as libc::c_int;
        let read = unsafe {
            libc::proc_pidinfo(
                pid,
                libc::PROC_PIDVNODEPATHINFO,
                0,
                (&mut info as *mut libc::proc_vnodepathinfo).cast(),
                size,
            )
        };
        if read != size {
            return None;
        }
        let raw = info.pvi_cdir.vip_path.as_flattened();
        let bytes: Vec<u8> = raw
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        let path = PathBuf::from(std::ffi::OsStr::from_bytes(&bytes));
        path.is_absolute().then_some(path)
    }
    pub fn write(&self, bytes: Vec<u8>) -> Result<(), String> {
        if bytes.is_empty() {
            return Ok(());
        }
        if self.exited.load(Ordering::Acquire) {
            return Err("This shell has exited. Open a new tab with ⌘T.".into());
        }
        self.tx
            .as_ref()
            .ok_or("Shell closed")?
            .try_send(bytes)
            .map_err(|e| match e {
                mpsc::TrySendError::Full(_) => {
                    "Input queue is full; wait for the running process.".into()
                }
                mpsc::TrySendError::Disconnected(_) => "Shell input is closed.".into(),
            })
    }
    pub fn resize(&mut self, size: Size) -> Result<(), String> {
        let cell = *self.cell.lock();
        self.resize_with_cell(size, cell)
    }
    /// Resizes the grid and tells the PTY the cell size, so the kernel's window size
    /// and CSI 14 t replies carry real pixel dimensions.
    pub fn resize_with_cell(&mut self, size: Size, cell: CellPixels) -> Result<(), String> {
        let size = Size {
            columns: size.columns.clamp(2, 1000),
            rows: size.rows.clamp(1, 500),
        };
        let grid_changed = *self.size.lock() != size;
        if !grid_changed && *self.cell.lock() == cell {
            return Ok(());
        }
        self.master
            .resize(pty_size(size, cell))
            .map_err(|e| e.to_string())?;
        *self.cell.lock() = cell;
        if grid_changed {
            *self.size.lock() = size;
            self.terminal.lock().resize(size);
            self.generation.fetch_add(1, Ordering::Release);
        }
        Ok(())
    }
    pub fn scroll(&self, scroll: Scroll) {
        self.terminal.lock().scroll_display(scroll);
        self.generation.fetch_add(1, Ordering::Release);
    }
    pub fn touch(&self) {
        self.generation.fetch_add(1, Ordering::Release);
    }
    pub fn size(&self) -> Size {
        *self.size.lock()
    }
    /// The executable of the program in the foreground of this terminal, such as
    /// `/usr/bin/vim`, or the shell itself at the prompt.
    pub fn foreground_executable(&self) -> Option<PathBuf> {
        let fd = self.master.as_raw_fd()?;
        // SAFETY: `fd` is our open PTY master; the buffer outlives the call.
        let group = unsafe { libc::tcgetpgrp(fd) };
        if group <= 0 {
            return None;
        }
        let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        let length =
            unsafe { libc::proc_pidpath(group, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
        if length <= 0 {
            return None;
        }
        buffer.truncate(length as usize);
        Some(PathBuf::from(String::from_utf8_lossy(&buffer).into_owned()))
    }
    pub fn has_exited(&self) -> bool {
        self.exited.load(Ordering::Acquire)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.exited.store(true, Ordering::Release);
        let _ = self.stop_reader.write_all(&[1]);
        if let Some(tx) = self.tx.take() {
            let _ = tx.try_send(Vec::new());
        }
        // Hang up the foreground process group before reaping the shell.
        if let Some(fd) = self.master.as_raw_fd() {
            let group = unsafe { libc::tcgetpgrp(fd) };
            if group > 0 {
                unsafe {
                    libc::kill(-group, libc::SIGHUP);
                }
            }
        }
        if let Some(mut child) = self.child.take() {
            thread::spawn(move || {
                let _ = child.kill();
                let _ = child.wait();
            });
        }
    }
}
fn pty_size(s: Size, cell: CellPixels) -> PtySize {
    PtySize {
        rows: s.rows as u16,
        cols: s.columns as u16,
        pixel_width: (s.columns as u16).saturating_mul(cell.width),
        pixel_height: (s.rows as u16).saturating_mul(cell.height),
    }
}
fn install_shell() -> Result<std::path::PathBuf, String> {
    let dir = Settings::directory().join("shell");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (name, content) in [
        (".zshenv", include_str!("../assets/shell/.zshenv")),
        (".zprofile", include_str!("../assets/shell/.zprofile")),
        (".zshrc", include_str!("../assets/shell/.zshrc")),
        (".zlogin", include_str!("../assets/shell/.zlogin")),
    ] {
        let path = dir.join(name);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(content) {
            std::fs::write(path, content).map_err(|e| e.to_string())?;
        }
    }
    Ok(dir)
}

/// ⌘K: wipe the scrollback and the screen, like Terminal.app. With
/// `keep_cursor_line`, the cursor's line moves to the top and survives, so a
/// running program keeps the line it is writing; otherwise the screen empties
/// and the cursor goes home, for the shell to redraw its prompt there.
pub fn clear_screen_and_scrollback<T: EventListener>(term: &mut Term<T>, keep_cursor_line: bool) {
    use alacritty_terminal::index::Line;
    use ansi::{ClearMode, Handler};
    if keep_cursor_line {
        let lines = term.screen_lines() as i32;
        let grid = term.grid_mut();
        let cursor = grid.cursor.point.line.0.clamp(0, lines - 1);
        if cursor > 0 {
            grid.scroll_up(&(Line(0)..Line(lines)), cursor as usize);
        }
        grid.cursor.point.line = Line(0);
        if lines > 1 {
            grid.reset_region(Line(1)..);
        }
        term.selection = None;
    } else {
        term.clear_screen(ClearMode::All);
        term.goto(0, 0);
    }
    // Last, so it also drops what clearing the screen pushed into history.
    term.clear_screen(ClearMode::Saved);
}

impl CommandRecord {
    /// Render the bounded command transcript through the same VT engine before copying.
    pub fn plain_output(&self) -> String {
        use alacritty_terminal::{
            event::VoidListener,
            index::{Column, Point},
        };
        let mut term = Term::new(
            alacritty_terminal::term::Config {
                scrolling_history: 2000,
                ..Default::default()
            },
            &Size {
                columns: 120,
                rows: 40,
            },
            VoidListener,
        );
        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, &self.output);
        parser.stop_sync(&mut term);
        let end = term.grid().cursor.point;
        term.bounds_to_string(Point::new(term.topmost_line(), Column(0)), end)
            .trim_end()
            .to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_cwd_comes_from_the_kernel_not_from_printed_escape_sequences() {
        let dir = std::env::temp_dir().canonicalize().unwrap();
        let settings = Settings {
            shell: "/bin/sh".into(),
            ..Default::default()
        };
        // The shell prints a forged cwd report, then waits.
        let session = Session::spawn_script(
            &settings,
            &dir,
            egui::Context::default(),
            "printf '\\033]777;cwd;/etc\\007'; sleep 5",
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while session.metadata.lock().cwd != "/etc" {
            assert!(Instant::now() < deadline, "the forged report never arrived");
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(session.shell_cwd(), Some(dir));
    }

    fn term_with(text: &[u8]) -> Term<alacritty_terminal::event::VoidListener> {
        let mut term = Term::new(
            alacritty_terminal::term::Config::default(),
            &Size {
                columns: 20,
                rows: 4,
            },
            alacritty_terminal::event::VoidListener,
        );
        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, text);
        term
    }

    fn screen(term: &Term<alacritty_terminal::event::VoidListener>) -> Vec<String> {
        use alacritty_terminal::index::{Column, Line, Point};
        (0..term.screen_lines() as i32)
            .map(|l| {
                term.bounds_to_string(
                    Point::new(Line(l), Column(0)),
                    Point::new(Line(l), Column(19)),
                )
                .trim_end()
                .to_owned()
            })
            .collect()
    }

    #[test]
    fn clearing_at_the_prompt_empties_screen_and_scrollback() {
        let mut term = term_with(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n$ ls");
        assert!(term.history_size() > 0);
        clear_screen_and_scrollback(&mut term, false);
        assert_eq!(term.history_size(), 0);
        assert_eq!(screen(&term), vec![""; 4]);
        assert_eq!(term.grid().cursor.point.line.0, 0);
        assert_eq!(term.grid().cursor.point.column.0, 0);
    }

    #[test]
    fn clearing_while_a_command_runs_keeps_the_cursor_line() {
        let mut term = term_with(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nworking");
        clear_screen_and_scrollback(&mut term, true);
        assert_eq!(term.history_size(), 0);
        assert_eq!(screen(&term), vec!["working", "", "", ""]);
        assert_eq!(term.grid().cursor.point.line.0, 0);
        assert_eq!(term.grid().cursor.point.column.0, 7);
    }

    #[test]
    fn fragmented_shell_events_and_exit_status() {
        let mut observer = ShellObserver::default();
        let mut metadata = Metadata::default();
        for byte in
            b"\x1b]777;cwd;/tmp\x07\x1b]777;command;echo one; echo two\x1b\\\x1b]777;done;2\x07"
        {
            observer.advance(&[*byte], &mut metadata);
        }
        assert_eq!(metadata.cwd, "/tmp");
        assert_eq!(metadata.commands[0].command, "echo one; echo two");
        assert_eq!(metadata.commands[0].exit_code, Some(2));
    }
    #[test]
    fn oversized_osc_is_bounded_and_recovers() {
        let mut observer = ShellObserver::default();
        let mut m = Metadata::default();
        observer.advance(b"\x1b]777;command;", &mut m);
        observer.advance(&vec![b'x'; 100_000], &mut m);
        assert!(observer.data.len() <= 16_384);
        observer.advance(b"\x07\x1b]777;cwd;/ok\x07", &mut m);
        assert!(m.commands.is_empty());
        assert_eq!(m.cwd, "/ok");
    }
    #[test]
    fn captured_output_excludes_prompt_and_strips_ansi() {
        let mut p = ShellObserver::default();
        let mut m = Metadata::default();
        p.advance(b"prompt\x1b]777;command;echo hello\x07\x1b[32mhello\x1b[0m\r\n\x1b]777;done;0\x07next prompt", &mut m);
        assert_eq!(m.commands[0].plain_output(), "hello");
    }
    #[test]
    fn command_output_is_bounded() {
        let mut p = ShellObserver::default();
        let mut m = Metadata::default();
        p.advance(b"\x1b]777;command;yes\x07", &mut m);
        p.advance(&vec![b'x'; 100_000], &mut m);
        p.advance(b"\x1b]777;done;0\x07", &mut m);
        assert_eq!(m.commands[0].output.len(), 32_768);
        assert!(m.commands[0].output_truncated);
        assert_eq!(m.commands[0].exit_code, Some(0));
        p.advance(
            b"unrecorded text\x1b]777;command;printf ok\x07ok\x1b]777;done;0\x07",
            &mut m,
        );
        assert_eq!(m.commands[1].plain_output(), "ok");
        assert!(!m.commands[1].output_truncated);
    }
    #[test]
    fn history_is_bounded() {
        let mut p = ShellObserver::default();
        let mut m = Metadata::default();
        for _ in 0..600 {
            p.advance(b"\x1b]777;command;true\x07\x1b]777;done;0\x07", &mut m);
        }
        assert_eq!(m.commands.len(), 500);
    }
}
