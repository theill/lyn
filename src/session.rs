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
        atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering},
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
    /// Notifications programs asked for (OSC 9, OSC 777 notify, OSC 99) since the UI
    /// last looked.
    pub notices: Vec<Notice>,
    /// A command that finished since the UI last looked, for telling you about long ones.
    pub finished: Option<CommandRecord>,
    /// Inline images (iTerm2's OSC 1337 File), anchored to lines of the scrollback.
    pub images: Vec<PlacedImage>,
    next_image: u64,
}
/// An image a program showed in the terminal, and the cells it covers.
#[derive(Clone, Debug)]
pub struct PlacedImage {
    pub id: u64,
    /// Its top line, counted from the start of the scrollback (history lines plus the
    /// screen line), so it scrolls with the text around it.
    pub line: i64,
    pub column: usize,
    pub columns: usize,
    pub rows: usize,
    /// The image's own size in pixels, and its encoded bytes (PNG, JPEG, GIF…).
    pub width: u32,
    pub height: u32,
    pub data: Arc<Vec<u8>>,
}
/// At most this many images, and this many bytes of them, are kept per pane; the
/// oldest go first. One image may be at most `MAX_IMAGE_BYTES` once decoded from base64.
const MAX_IMAGES: usize = 64;
const MAX_IMAGE_TOTAL: usize = 64 << 20;
const MAX_IMAGE_BYTES: usize = 16 << 20;
/// A notification a program asked the terminal to show.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub title: String,
    pub body: String,
}
/// Text from a program's output, made safe and short enough for a notification.
fn notice_text(text: &str, limit: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(limit)
        .collect::<String>()
        .trim()
        .to_owned()
}
/// Bounded OSC observer. Parsing state survives arbitrary PTY read boundaries.
#[derive(Default)]
pub struct ShellObserver {
    state: u8,
    data: Vec<u8>,
    output: Vec<u8>,
    recording: bool,
    output_truncated: bool,
    /// The shell's prompt came back since this was last cleared.
    pub prompt_returned: bool,
    /// Inline images that ended in the bytes last given to `advance`: where each ended
    /// in them, its arguments and its decoded bytes.
    pub images: Vec<(usize, String, Vec<u8>)>,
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
                    self.finish(meta, index);
                    self.state = 0;
                }
                (2, 0x1b) => self.state = 3,
                (2, _) => {
                    // Inline images may be megabytes of base64; everything else is small.
                    let limit = if self.data.starts_with(b"1337;File=") {
                        // Base64 of the largest image kept, plus its arguments.
                        MAX_IMAGE_BYTES / 3 * 4 + 4096
                    } else {
                        16_384
                    };
                    if self.data.len() < limit {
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
    fn finish(&mut self, meta: &mut Metadata, end: usize) {
        let data = std::mem::take(&mut self.data);
        if let Some(rest) = data.strip_prefix(b"1337;File=") {
            if let Some(colon) = rest.iter().position(|&b| b == b':')
                && let Some(bytes) = base64_decode(&rest[colon + 1..])
            {
                let args = String::from_utf8_lossy(&rest[..colon]).into_owned();
                self.images.push((end, args, bytes));
            }
            return;
        }
        let Ok(text) = std::str::from_utf8(&data) else {
            return;
        };
        // Notifications: iTerm2's OSC 9 (but not ConEmu's OSC 9;4 progress), Kitty's OSC 99
        // and the OSC 777 notify that urxvt and Ghostty use.
        let notice = if let Some(body) = text.strip_prefix("9;") {
            (!body.starts_with("4;")).then(|| Notice {
                title: String::new(),
                body: notice_text(body, 300),
            })
        } else if let Some(rest) = text.strip_prefix("99;") {
            rest.split_once(';').map(|(_, body)| Notice {
                title: String::new(),
                body: notice_text(body, 300),
            })
        } else if let Some(rest) = text.strip_prefix("777;notify;") {
            let (title, body) = rest.split_once(';').unwrap_or((rest, ""));
            Some(Notice {
                title: notice_text(title, 120),
                body: notice_text(body, 300),
            })
        } else {
            None
        };
        if let Some(notice) = notice {
            if (!notice.title.is_empty() || !notice.body.is_empty()) && meta.notices.len() < 8 {
                meta.notices.push(notice);
            }
            return;
        }
        // The standard marks other shells and tools send: OSC 7 for the folder, and
        // OSC 133 (FinalTerm) for prompt and command. Lyn's own zsh hooks (OSC 777) win
        // where both arrive, so a command isn't recorded twice.
        if let Some(url) = text.strip_prefix("7;") {
            if !meta.integrated
                && let Some(path) = file_url_path(url)
            {
                meta.revision = meta.revision.wrapping_add(1);
                meta.cwd = path;
            }
            return;
        }
        if let Some(mark) = text.strip_prefix("133;") {
            if meta.integrated {
                return;
            }
            let mut parts = mark.split(';');
            match parts.next() {
                Some("C") => {
                    // Kitty's extension carries the command line; otherwise the pane is
                    // named after the program in the foreground.
                    let command = parts
                        .find_map(|p| p.strip_prefix("cmdline="))
                        .map(percent_decode)
                        .unwrap_or_default();
                    meta.revision = meta.revision.wrapping_add(1);
                    self.command_started(&command, meta);
                }
                Some("D") => {
                    meta.revision = meta.revision.wrapping_add(1);
                    self.command_done(parts.next().unwrap_or(""), meta);
                }
                _ => {}
            }
            return;
        }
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
            "command" => self.command_started(value, meta),
            "done" => self.command_done(value, meta),
            _ => {}
        }
    }
    fn command_started(&mut self, command: &str, meta: &mut Metadata) {
        self.output.clear();
        self.output_truncated = false;
        self.recording = true;
        if meta.commands.len() == 500 {
            meta.commands.pop_front();
        }
        meta.commands.push_back(CommandRecord {
            command: command.to_owned(),
            cwd: meta.cwd.clone(),
            started: Instant::now(),
            duration: None,
            exit_code: None,
            output: Arc::default(),
            output_truncated: false,
        });
    }
    fn command_done(&mut self, exit_code: &str, meta: &mut Metadata) {
        self.recording = false;
        self.prompt_returned = true;
        if let Some(last) = meta.commands.back_mut().filter(|c| c.duration.is_none()) {
            last.duration = Some(last.started.elapsed());
            last.exit_code = exit_code.parse().ok();
            last.output = Arc::new(std::mem::take(&mut self.output));
            last.output_truncated = self.output_truncated;
            let finished = last.clone();
            meta.finished = Some(finished);
        }
    }
}
/// Places an inline image at the cursor and returns how many rows to move down past it.
fn place_image(
    term: &Mutex<Term<Listener>>,
    meta: &Mutex<Metadata>,
    size: Size,
    cell: CellPixels,
    args: &str,
    bytes: Vec<u8>,
) -> usize {
    let arg = |key: &str| {
        args.split(';')
            .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
    };
    if arg("inline") != Some("1") {
        return 0;
    }
    let Some((width, height)) = image_dimensions(&bytes) else {
        return 0;
    };
    // Before the first layout the cell size is unknown; assume Menlo at 14 points.
    let (cell_w, cell_h) = if cell.width > 0 && cell.height > 0 {
        (f64::from(cell.width), f64::from(cell.height))
    } else {
        (17.0, 34.0)
    };
    let (screen_w, screen_h) = (size.columns as f64 * cell_w, size.rows as f64 * cell_h);
    let length = |value: Option<&str>, cell: f64, whole: f64| -> Option<f64> {
        let value = value.filter(|v| *v != "auto")?;
        if let Some(px) = value.strip_suffix("px") {
            px.parse().ok()
        } else if let Some(percent) = value.strip_suffix('%') {
            percent.parse::<f64>().ok().map(|p| whole * p / 100.0)
        } else {
            value.parse::<f64>().ok().map(|n| n * cell)
        }
    };
    let (natural_w, natural_h) = (f64::from(width), f64::from(height));
    let keep_aspect = arg("preserveAspectRatio") != Some("0");
    let (mut w, mut h) = match (
        length(arg("width"), cell_w, screen_w),
        length(arg("height"), cell_h, screen_h),
    ) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) => (
            w,
            if keep_aspect {
                w * natural_h / natural_w
            } else {
                natural_h
            },
        ),
        (None, Some(h)) => (
            if keep_aspect {
                h * natural_w / natural_h
            } else {
                natural_w
            },
            h,
        ),
        (None, None) => (natural_w, natural_h),
    };
    // Never wider than the terminal, never taller than the screen.
    let fit = (screen_w / w).min(screen_h / h).min(1.0);
    w *= fit;
    h *= fit;
    let columns = (w / cell_w).ceil().max(1.0) as usize;
    let rows = (h / cell_h).ceil().max(1.0) as usize;
    let (line, column) = {
        let term = term.lock();
        let grid = term.grid();
        (
            grid.history_size() as i64 + i64::from(grid.cursor.point.line.0),
            grid.cursor.point.column.0,
        )
    };
    let mut meta = meta.lock();
    let id = meta.next_image;
    meta.next_image += 1;
    let mut total: usize = meta.images.iter().map(|i| i.data.len()).sum::<usize>() + bytes.len();
    while !meta.images.is_empty() && (meta.images.len() >= MAX_IMAGES || total > MAX_IMAGE_TOTAL) {
        total -= meta.images.remove(0).data.len();
    }
    meta.images.push(PlacedImage {
        id,
        line,
        column,
        columns,
        rows,
        width,
        height,
        data: Arc::new(bytes),
    });
    rows
}
/// The pixel size of a PNG, GIF or JPEG, read from its header.
fn image_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let be16 = |at: usize| Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let be32 = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some((be32(16)?, be32(20)?)).filter(|(w, h)| *w > 0 && *h > 0);
    }
    if bytes.starts_with(b"GIF8") {
        let le16 = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
        return Some((u32::from(le16(6)?), u32::from(le16(8)?)));
    }
    if bytes.starts_with(&[0xff, 0xd8]) {
        let mut at = 2;
        while at + 9 < bytes.len() {
            if bytes[at] != 0xff {
                return None;
            }
            let marker = bytes[at + 1];
            let length = usize::from(be16(at + 2)?);
            // Start of frame (baseline, progressive…), but not DHT, JPG or DAC.
            if matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
                return Some((u32::from(be16(at + 7)?), u32::from(be16(at + 5)?)));
            }
            at += 2 + length;
        }
    }
    None
}
fn base64_decode(text: &[u8]) -> Option<Vec<u8>> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0u32, 0);
    for &c in text {
        if c == b'=' || c.is_ascii_whitespace() {
            continue;
        }
        buffer = (buffer << 6) | u32::from(value(c)?);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    Some(out)
}
/// The local path in an OSC 7 `file://host/path` URL.
fn file_url_path(url: &str) -> Option<String> {
    let rest = url.strip_prefix("file://")?;
    let path = &rest[rest.find('/')?..];
    let path = percent_decode(path);
    path.starts_with('/').then_some(path)
}
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(byte) = text
                .get(i + 1..i + 3)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
#[derive(Clone)]
pub struct Listener {
    tx: SyncSender<Vec<u8>>,
    /// How many writes wait in `tx` or are being written.
    queued: Arc<AtomicUsize>,
    /// Answers to what the output asked, written by the output thread itself as soon
    /// as the question is parsed.
    answers: Arc<Mutex<Vec<u8>>>,

    /// Set while kept output from the host is replayed: its questions were answered
    /// when it first ran, and its bells already rang.
    replaying: Arc<AtomicBool>,
    meta: Arc<Mutex<Metadata>>,
    size: Arc<Mutex<Size>>,
    cell: Arc<Mutex<CellPixels>>,
    ctx: egui::Context,
}
impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        if self.replaying.load(Ordering::Relaxed) {
            if let Event::Title(title) = event {
                self.meta.lock().title = title;
            }
            return;
        }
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
            // A session's output threads only ever feed their own terminal.
            if OUTPUT_THREAD.get() {
                self.answers.lock().extend_from_slice(text.as_bytes());
            } else {
                let _ = queue(&self.tx, &self.queued, text.into_bytes());
            }
        }
    }
}
thread_local! {
    /// Set in the threads that feed a terminal its output: only their answers may
    /// skip the input thread.
    static OUTPUT_THREAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Marks this thread as one that feeds a terminal, and as work the user is waiting on.
fn output_thread() {
    OUTPUT_THREAD.set(true);
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0);
    }
}
/// Hands `bytes` to the input thread, counting it as waiting until it is written.
fn queue(
    tx: &SyncSender<Vec<u8>>,
    queued: &AtomicUsize,
    bytes: Vec<u8>,
) -> Result<(), mpsc::TrySendError<Vec<u8>>> {
    queued.fetch_add(1, Ordering::AcqRel);
    tx.try_send(bytes).inspect_err(|_| {
        queued.fetch_sub(1, Ordering::AcqRel);
    })
}
/// The output thread's way to answer the terminal's questions (cursor position,
/// colours, sizes) without waking another thread first.
struct Answers {
    pending: Arc<Mutex<Vec<u8>>>,
    queued: Arc<AtomicUsize>,
    tx: SyncSender<Vec<u8>>,
    /// The terminal, for writing.
    fd: OwnedFd,
}
impl Answers {
    fn flush(&self) {
        let bytes = {
            let mut pending = self.pending.lock();
            if pending.is_empty() {
                return;
            }
            std::mem::take(&mut *pending)
        };
        let mut rest = &bytes[..];
        // Straight to the terminal when it is short, nothing typed waits in line before
        // it and the terminal takes input now. Anything else goes to the input thread,
        // which may block: this thread must keep reading output.
        if bytes.len() <= 64 && self.queued.load(Ordering::Acquire) == 0 && self.writable() {
            let wrote =
                unsafe { libc::write(self.fd.as_raw_fd(), bytes.as_ptr().cast(), bytes.len()) };
            if wrote > 0 {
                rest = &bytes[wrote as usize..];
            }
        }
        if !rest.is_empty() {
            let _ = queue(&self.tx, &self.queued, rest.to_vec());
        }
    }
    fn writable(&self) -> bool {
        let mut fds = [libc::pollfd {
            fd: self.fd.as_raw_fd(),
            events: libc::POLLOUT,
            revents: 0,
        }];
        unsafe { libc::poll(fds.as_mut_ptr(), 1, 0) > 0 && fds[0].revents & libc::POLLOUT != 0 }
    }
}
/// Where a session's output comes from.
enum Input {
    /// A terminal of this process, or the relayed stream of a host from before
    /// protocol 2; `poll_fd` is the same thing, for waiting on.
    Stream {
        reader: Box<dyn Read + Send>,
        poll_fd: OwnedFd,
    },
    /// A shell in the host: its kept output from `stream`, then the terminal itself.
    /// Reading it here, not through the host, saves a hop on every byte; the host
    /// gets a copy of what was read, to replay to the next Lyn.
    Direct {
        stream: UnixStream,
        master: std::fs::File,
        control: Arc<Mutex<UnixStream>>,
    },
}
/// Sends the host the output gathered in `copy` (after its five header bytes).
fn send_copy(control: &Mutex<UnixStream>, copy: &mut Vec<u8>) {
    if copy.len() <= 5 {
        return;
    }
    let length = (copy.len() - 5) as u32;
    copy[1..5].copy_from_slice(&length.to_be_bytes());
    let _ = control.lock().write_all(copy);
    copy.truncate(5);
}
/// How long the output thread keeps reading a burst before it lets the screen catch up.
const BURST: Duration = Duration::from_millis(4);
/// The most one read of a terminal returns on macOS.
const FULL_READ: usize = 1024;
/// The longest pause between two reads of a burst; see `Pace`.
const SLOWEST_PACE: Duration = Duration::from_micros(12);

/// How long to leave the terminal alone between two reads of a burst.
///
/// The kernel keeps about a kilobyte of a program's output and takes one lock for the
/// program's writes and for our reads. Reading the instant anything arrives means a
/// read per line the program prints, each in the way of its next write; waiting ten
/// microseconds lets several hundred bytes gather for one read, and the program
/// prints about a third faster. Waiting too long fills the kernel's buffer and puts
/// the program to sleep, which costs more than it saved. So the pause follows what
/// the reads return: longer while they come back small, shorter as soon as one comes
/// back full.
struct Pace(Duration);
impl Pace {
    fn after(&mut self, read: usize) -> Duration {
        if read >= FULL_READ {
            self.0 = self.0.saturating_sub(Duration::from_micros(2));
            return Duration::ZERO;
        }
        if read < FULL_READ * 5 / 8 {
            self.0 = (self.0 + Duration::from_nanos(500)).min(SLOWEST_PACE);
        }
        self.0
    }
}

/// Turns output into terminal state: the parser and everything it reports to.
struct Pump {
    parser: ansi::Processor,
    observer: ShellObserver,
    /// Kept output from the host still to come, fed with its questions and bells muted.
    replay_left: u64,
    replaying: Arc<AtomicBool>,
    term: Arc<Mutex<Term<Listener>>>,
    meta: Arc<Mutex<Metadata>>,
    size: Arc<Mutex<Size>>,
    cell: Arc<Mutex<CellPixels>>,
    answers: Answers,
}
impl Pump {
    /// Feeds the terminal and answers what the output asked right away.
    fn feed(&mut self, bytes: &[u8]) {
        self.parser.advance(&mut *self.term.lock(), bytes);
        self.answers.flush();
    }
    fn process(&mut self, bytes: &[u8]) {
        // Kept output first, with its questions and bells muted.
        let split = (self.replay_left.min(bytes.len() as u64)) as usize;
        for part in [&bytes[..split], &bytes[split..]] {
            if part.is_empty() {
                continue;
            }
            self.observer.advance(part, &mut self.meta.lock());
            // Inline images take their place where they ended in the stream; the text
            // before them goes in first.
            let mut start = 0;
            for (end, args, image) in std::mem::take(&mut self.observer.images) {
                // Release the terminal lock between bounded chunks so rendering stays responsive.
                for chunk in part[start..end.min(part.len())].chunks(8192) {
                    self.feed(chunk);
                }
                start = end.min(part.len());
                let room = place_image(
                    &self.term,
                    &self.meta,
                    *self.size.lock(),
                    *self.cell.lock(),
                    &args,
                    image,
                );
                if room > 0 {
                    self.feed("\r\n".repeat(room).as_bytes());
                }
            }
            for chunk in part[start..].chunks(8192) {
                self.feed(chunk);
            }
            if self.replay_left > 0 {
                // Old notifications and commands, already told about.
                let mut meta = self.meta.lock();
                meta.notices.clear();
                meta.finished = None;
            }
            // Back at the prompt, a program that turned on the Kitty keyboard protocol
            // and died without turning it off must not leave Ctrl-C and friends
            // encoded for the shell. Done on the terminal itself, not by writing the
            // escape sequence into the output: this part can end in the middle of
            // another sequence (an inline image spans many parts), which written
            // bytes would cut short, spilling the rest of it on screen as text.
            if std::mem::take(&mut self.observer.prompt_returned) {
                ansi::Handler::pop_keyboard_modes(&mut *self.term.lock(), 99);
            }
            if self.replay_left > 0 {
                self.replay_left -= part.len() as u64;
                if self.replay_left == 0 {
                    self.replaying.store(false, Ordering::Relaxed);
                }
            }
        }
    }
    /// When a synchronized update that never ended must be shown anyway.
    fn sync_deadline(&self) -> Option<Instant> {
        self.parser.sync_timeout().sync_timeout()
    }
}
pub struct Session {
    pub terminal: Arc<Mutex<Term<Listener>>>,
    /// The scrollback this terminal started with; Settings changes it for new ones only.
    scrollback: usize,
    pub metadata: Arc<Mutex<Metadata>>,
    pub generation: Arc<AtomicU64>,
    pub exited: Arc<AtomicBool>,
    pub bytes_read: Arc<AtomicU64>,
    /// How many writes wait for the input thread; see `Answers`.
    queued: Arc<AtomicUsize>,
    tx: Option<SyncSender<Vec<u8>>>,
    pty: Pty,
    /// After attaching, the first resize also tells the foreground program to redraw,
    /// even when the size didn't change.
    winch_pending: AtomicBool,
    stop_reader: UnixStream,
    /// The thread that reads the output, to wait for when the session ends.
    output: Option<thread::JoinHandle<()>>,
    size: Arc<Mutex<Size>>,
    cell: Arc<Mutex<CellPixels>>,
    /// Absolute scrollback line (`history_size + cursor.line`) where Enter was last
    /// pressed in this pane, or `-1` before any submission. Used to extract the latest
    /// turn's output for cross-pane handoff.
    last_submit_line: AtomicI64,
    /// Draft text being typed/pasted before Enter, and the last submitted prompt.
    prompt_draft: Mutex<String>,
    last_prompt: Mutex<String>,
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
        let spec = command_spec(settings, script)?;
        let size = Size {
            columns: 100,
            rows: 30,
        };
        let pair = native_pty_system()
            .openpty(pty_size(size, CellPixels::default()))
            .map_err(|e| e.to_string())?;
        let mut command = CommandBuilder::new(&spec.program);
        command.args(&spec.args);
        command.cwd(cwd);
        for (key, value) in &spec.env {
            command.env(key, value);
        }
        let child = pair
            .slave
            .spawn_command(command)
            .map_err(|e| format!("Cannot start {}: {e}", settings.shell))?;
        drop(pair.slave);
        let reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
        let raw_fd = pair
            .master
            .as_raw_fd()
            .ok_or("PTY has no file descriptor")?;
        // Own the descriptor used by poll, so closing the view cannot race fd reuse.
        let poll_fd = duplicate(raw_fd)?;
        let answer_fd = duplicate(raw_fd)?;
        Self::start(
            settings,
            &cwd.display().to_string(),
            ctx,
            size,
            Pty::Local {
                master: pair.master,
                child: Some(child),
            },
            Input::Stream { reader, poll_fd },
            writer,
            answer_fd,
            0,
        )
    }
    /// Starts the shell in `lyn-host`, so it outlives this window, under the pane's
    /// `id`. Without a host it runs here, as before.
    pub fn spawn_hosted(
        settings: &Settings,
        cwd: &Path,
        ctx: egui::Context,
        id: &str,
    ) -> Result<Self, String> {
        let spec = command_spec(settings, None)?;
        let request = crate::host::Request::Spawn {
            protocol: crate::host::PROTOCOL,
            id: id.to_owned(),
            program: spec.program,
            args: spec.args,
            cwd: cwd.display().to_string(),
            env: spec.env,
            rows: 30,
            cols: 100,
        };
        match crate::host::spawn(request) {
            Ok(attached) => {
                Self::from_attached(settings, &cwd.display().to_string(), ctx, id, attached)
            }
            Err(error) => {
                eprintln!("Lyn: running a shell without the host: {error}");
                Self::spawn(settings, cwd, ctx)
            }
        }
    }
    /// Reconnects to the shell the host kept for pane `id`, replaying its output.
    pub fn attach(
        settings: &Settings,
        cwd: &str,
        ctx: egui::Context,
        id: &str,
    ) -> Result<Self, String> {
        let attached = crate::host::attach(id)?;
        Self::from_attached(settings, cwd, ctx, id, attached)
    }
    fn from_attached(
        settings: &Settings,
        cwd: &str,
        ctx: egui::Context,
        id: &str,
        attached: crate::host::Attached,
    ) -> Result<Self, String> {
        let size = Size {
            columns: usize::from(attached.reply.cols.max(2)),
            rows: usize::from(attached.reply.rows.max(1)),
        };
        let stream = attached.stream.try_clone().map_err(|e| e.to_string())?;
        let control = Arc::new(Mutex::new(attached.stream));
        let input = if attached.direct {
            Input::Direct {
                stream,
                master: std::fs::File::from(duplicate(attached.master.as_raw_fd())?),
                control: control.clone(),
            }
        } else {
            Input::Stream {
                poll_fd: OwnedFd::from(stream.try_clone().map_err(|e| e.to_string())?),
                reader: Box::new(stream),
            }
        };
        let writer = std::fs::File::from(duplicate(attached.master.as_raw_fd())?);
        let answer_fd = duplicate(attached.master.as_raw_fd())?;
        let replay = attached.reply.replay;
        let session = Self::start(
            settings,
            cwd,
            ctx,
            size,
            Pty::Hosted {
                id: id.to_owned(),
                master: attached.master,
                pid: attached.reply.pid,
                control,
                direct: attached.direct,
                detached: AtomicBool::new(false),
            },
            input,
            Box::new(writer),
            answer_fd,
            replay,
        )?;
        session.winch_pending.store(true, Ordering::Relaxed);
        Ok(session)
    }
    #[allow(clippy::too_many_arguments)]
    fn start(
        settings: &Settings,
        cwd: &str,
        ctx: egui::Context,
        size: Size,
        pty: Pty,
        mut input: Input,
        mut writer: Box<dyn Write + Send>,
        answer_fd: OwnedFd,
        replay: u64,
    ) -> Result<Self, String> {
        let (stop_reader, cancel) = UnixStream::pair().map_err(|e| e.to_string())?;
        // A stalled child cannot consume unbounded memory or block the UI thread.
        let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(128);
        let metadata = Arc::new(Mutex::new(Metadata {
            cwd: cwd.to_owned(),
            ..Default::default()
        }));
        let shared_size = Arc::new(Mutex::new(size));
        let shared_cell = Arc::new(Mutex::new(CellPixels::default()));
        let replaying = Arc::new(AtomicBool::new(replay > 0));
        let queued = Arc::new(AtomicUsize::new(0));
        let answers = Answers {
            pending: Arc::default(),
            queued: queued.clone(),
            tx: tx.clone(),
            fd: answer_fd,
        };
        let listener = Listener {
            tx: tx.clone(),
            queued: queued.clone(),
            answers: answers.pending.clone(),
            replaying: replaying.clone(),
            meta: metadata.clone(),
            size: shared_size.clone(),
            cell: shared_cell.clone(),
            ctx: ctx.clone(),
        };
        let config = term_config(settings);
        let terminal = Arc::new(Mutex::new(Term::new(config, &size, listener)));
        let generation = Arc::new(AtomicU64::new(1));
        let exited = Arc::new(AtomicBool::new(false));
        let bytes_read = Arc::new(AtomicU64::new(0));
        let stop = exited.clone();
        let write_meta = metadata.clone();
        let write_ctx = ctx.clone();
        let written = queued.clone();
        thread::Builder::new()
            .name("lyn-input".into())
            .spawn(move || {
                while let Ok(bytes) = rx.recv() {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let result = writer.write_all(&bytes);
                    written.fetch_sub(1, Ordering::AcqRel);
                    if let Err(e) = result {
                        write_meta.lock().error = Some(format!("PTY input: {e}"));
                        write_ctx.request_repaint();
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let mut pump = Pump {
            parser: ansi::Processor::new(),
            observer: ShellObserver::default(),
            replay_left: replay,
            replaying,
            term: terminal.clone(),
            meta: metadata.clone(),
            size: shared_size.clone(),
            cell: shared_cell.clone(),
            answers,
        };
        let gen_counter = generation.clone();
        let done = exited.clone();
        let count = bytes_read.clone();
        let output = thread::Builder::new()
            .name("lyn-output".into())
            .spawn(move || {
                output_thread();
                let mut buffer = [0u8; 65536];
                // Kept output still to read from the host before the terminal itself.
                let mut kept_left = replay;
                // Output read from a hosted shell's terminal, gathered for the host.
                let mut copy = vec![crate::host::FRAME_OUTPUT, 0, 0, 0, 0];
                let mut pace = Pace(Duration::from_micros(8));
                let mut ended = false;
                while !ended {
                    // Only synchronized updates have a deadline.
                    let timeout = pump.sync_deadline().map_or(-1, |deadline| {
                        deadline
                            .saturating_duration_since(Instant::now())
                            .as_millis()
                            .min(i32::MAX as u128) as i32
                    });
                    // Kept output comes from the host; live output from the terminal
                    // itself, while the host's connection only tells when it is gone.
                    let (data_fd, host_fd) = match &input {
                        Input::Stream { poll_fd, .. } => (poll_fd.as_raw_fd(), -1),
                        Input::Direct { stream, .. } if kept_left > 0 => (stream.as_raw_fd(), -1),
                        Input::Direct { stream, master, .. } => {
                            (master.as_raw_fd(), stream.as_raw_fd())
                        }
                    };
                    let waiting = |fd| libc::pollfd {
                        fd,
                        events: libc::POLLIN,
                        revents: 0,
                    };
                    let mut fds = [
                        waiting(data_fd),
                        waiting(cancel.as_raw_fd()),
                        waiting(host_fd),
                    ];
                    // Blocks indefinitely when idle.
                    let ready = unsafe { libc::poll(fds.as_mut_ptr(), 3, timeout) };
                    if ready < 0 {
                        if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
                        {
                            continue;
                        }
                        break;
                    }
                    // The pane closed, or the host went away or gave the shell to another Lyn.
                    if fds[1].revents != 0 || fds[2].revents != 0 {
                        break;
                    }
                    if ready == 0 {
                        pump.parser.stop_sync(&mut *pump.term.lock());
                        gen_counter.fetch_add(1, Ordering::Release);
                        ctx.request_repaint();
                        continue;
                    }
                    // Read while more is waiting, so a burst of output wakes the screen
                    // once and not once per read.
                    let burst = Instant::now();
                    loop {
                        let reading_kept = kept_left > 0;
                        let read = match &mut input {
                            Input::Stream { reader, .. } => reader.read(&mut buffer),
                            Input::Direct { stream, .. } if reading_kept => {
                                let most = buffer.len().min(kept_left as usize);
                                stream.read(&mut buffer[..most])
                            }
                            Input::Direct { master, .. } => master.read(&mut buffer),
                        };
                        let n = match read {
                            Ok(0) => {
                                ended = true;
                                break;
                            }
                            Ok(n) => n,
                            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                            Err(_) => {
                                ended = true;
                                break;
                            }
                        };
                        let read_at = Instant::now();
                        let bytes = &buffer[..n];
                        kept_left = kept_left.saturating_sub(n as u64);
                        count.fetch_add(n as u64, Ordering::Relaxed);
                        // Questions in the output are answered in here, before anything else.
                        pump.process(bytes);
                        let terminal = match &input {
                            Input::Direct { control, .. } if !reading_kept => {
                                copy.extend_from_slice(bytes);
                                if copy.len() >= 32768 {
                                    send_copy(control, &mut copy);
                                }
                                true
                            }
                            // Kept output arrives over a socket, as fast as it is read.
                            Input::Direct { .. } => false,
                            Input::Stream { .. } => true,
                        };
                        // Kept output just ended (live output waits somewhere else), the
                        // screen is due a look, or the pane closed.
                        if reading_kept != (kept_left > 0)
                            || burst.elapsed() > BURST
                            || done.load(Ordering::Relaxed)
                        {
                            break;
                        }
                        // A terminal is left alone for a moment between reads (see
                        // `Pace`); feeding the bytes above was part of that moment.
                        if terminal {
                            let wait = pace.after(n);
                            while read_at.elapsed() < wait {
                                std::hint::spin_loop();
                            }
                        }
                        if !crate::host::readable(data_fd, 0) {
                            break;
                        }
                    }
                    if let Input::Direct { control, .. } = &input {
                        send_copy(control, &mut copy);
                    }
                    gen_counter.fetch_add(1, Ordering::Release);
                    ctx.request_repaint();
                }
                // The shell ended and this Lyn saw it first: letting go of the host's
                // connection tells the host, which then forgets the shell.
                if ended && let Input::Direct { stream, .. } = &input {
                    let _ = stream.shutdown(std::net::Shutdown::Both);
                }
                done.store(true, Ordering::Release);
                ctx.request_repaint();
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            scrollback: settings.scrollback,
            terminal,
            metadata,
            generation,
            exited,
            bytes_read,
            queued,
            tx: Some(tx),
            pty,
            winch_pending: AtomicBool::new(false),
            stop_reader,
            output: Some(output),
            size: shared_size,
            cell: shared_cell,
            last_submit_line: AtomicI64::new(-1),
            prompt_draft: Mutex::new(String::new()),
            last_prompt: Mutex::new(String::new()),
        })
    }
    /// The pane id the host keeps this shell under, if it runs there.
    pub fn host_id(&self) -> Option<&str> {
        match &self.pty {
            Pty::Hosted { id, .. } => Some(id),
            Pty::Local { .. } => None,
        }
    }
    /// Lets go of a hosted shell without ending it, for when Lyn quits: the next Lyn
    /// attaches to it again.
    pub fn detach(&self) {
        if let Pty::Hosted { detached, .. } = &self.pty {
            detached.store(true, Ordering::Relaxed);
        }
    }
    /// The shell's working folder as the kernel reports it. Unlike `metadata.cwd`, which
    /// comes from an escape sequence any program's output can forge, this can't be spoofed,
    /// so use it wherever the folder decides what runs.
    pub fn shell_cwd(&self) -> Option<PathBuf> {
        let pid = self.pty.pid()?;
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
            return Err(crate::i18n::t("This shell has exited. Open a new tab with ⌘T.").into());
        }
        let tx = self.tx.as_ref().ok_or(crate::i18n::t("Shell closed"))?;
        queue(tx, &self.queued, bytes).map_err(|e| match e {
            mpsc::TrySendError::Full(_) => {
                crate::i18n::t("Input queue is full; wait for the running process.").into()
            }
            mpsc::TrySendError::Disconnected(_) => crate::i18n::t("Shell input is closed.").into(),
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
        let redraw = self.winch_pending.swap(false, Ordering::Relaxed);
        if !grid_changed && *self.cell.lock() == cell && !redraw {
            return Ok(());
        }
        self.pty.resize(pty_size(size, cell))?;
        if redraw && let Some(fd) = self.pty.raw_fd() {
            let group = unsafe { libc::tcgetpgrp(fd) };
            if group > 0 {
                unsafe { libc::kill(-group, libc::SIGWINCH) };
            }
        }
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
        let fd = self.pty.raw_fd()?;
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
    /// Takes a changed cursor style from Settings; a program that resets its cursor gets it.
    pub fn apply_settings(&self, settings: &Settings) {
        let mut config = term_config(settings);
        // Scrollback applies to new terminals only, as Settings says.
        config.scrolling_history = self.scrollback;
        self.terminal.lock().set_options(config);
    }
    pub fn has_exited(&self) -> bool {
        self.exited.load(Ordering::Acquire)
    }
    /// Records typed or pasted characters toward the current prompt draft.
    pub fn record_prompt_text(&self, text: &str) {
        let mut draft = self.prompt_draft.lock();
        if draft.len() >= 16_384 {
            return;
        }
        let room = 16_384 - draft.len();
        if text.len() <= room {
            draft.push_str(text);
        } else {
            let mut end = room;
            while end > 0 && !text.is_char_boundary(end) {
                end -= 1;
            }
            draft.push_str(&text[..end]);
        }
    }
    pub fn record_prompt_backspace(&self) {
        self.prompt_draft.lock().pop();
    }
    pub fn clear_prompt_draft(&self) {
        self.prompt_draft.lock().clear();
    }
    /// Bookmarks the current cursor line and saves the submitted prompt so the next
    /// cross-pane send can isolate the agent's latest answer cleanly.
    pub fn mark_submit_line(&self) {
        {
            let mut draft = self.prompt_draft.lock();
            let submitted = draft.trim().to_owned();
            draft.clear();
            if !submitted.is_empty() {
                *self.last_prompt.lock() = submitted;
            }
        }
        let term = self.terminal.lock();
        if term
            .mode()
            .contains(alacritty_terminal::term::TermMode::ALT_SCREEN)
        {
            self.last_submit_line.store(-1, Ordering::Release);
            return;
        }
        let grid = term.grid();
        let line = grid.history_size() as i64 + i64::from(grid.cursor.point.line.0);
        self.last_submit_line.store(line, Ordering::Release);
    }
    /// Clears the saved turn bookmark (for example after ⌘K clears scrollback).
    pub fn clear_submit_line(&self) {
        self.last_submit_line.store(-1, Ordering::Release);
        self.prompt_draft.lock().clear();
        self.last_prompt.lock().clear();
    }
    /// Extracts the selected text if the user highlighted something, or otherwise the
    /// latest answer printed in this pane with TUI chrome stripped.
    pub fn capture_output(&self) -> Option<String> {
        let term = self.terminal.lock();
        if let Some(selected) = term.selection_to_string() {
            let cleaned = trim_blank_lines(&selected);
            if !cleaned.is_empty() {
                return Some(cleaned);
            }
        }
        let marked = self.last_submit_line.load(Ordering::Acquire);
        let prompt = self.last_prompt.lock().clone();
        extract_output(
            &term,
            (marked >= 0).then_some(marked),
            (!prompt.is_empty()).then_some(prompt.as_str()),
        )
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.exited.store(true, Ordering::Release);
        let _ = self.stop_reader.write_all(&[1]);
        if let Some(tx) = self.tx.take() {
            let _ = tx.try_send(Vec::new());
        }
        // A hosted shell's terminal has one reader at a time. Letting go of the host
        // below makes the host read it again, so this session's reader stops first;
        // it notices within one read.
        if let (Pty::Hosted { direct: true, .. }, Some(output)) = (&self.pty, self.output.take()) {
            let _ = output.join();
        }
        match &mut self.pty {
            Pty::Local { master, child } => {
                // Hang up the foreground process group before reaping the shell.
                if let Some(fd) = master.as_raw_fd() {
                    let group = unsafe { libc::tcgetpgrp(fd) };
                    if group > 0 {
                        unsafe {
                            libc::kill(-group, libc::SIGHUP);
                        }
                    }
                }
                if let Some(mut child) = child.take() {
                    thread::spawn(move || {
                        let _ = child.kill();
                        let _ = child.wait();
                    });
                }
            }
            Pty::Hosted {
                control,
                direct,
                detached,
                ..
            } => {
                // Closing a pane ends its shell; quitting Lyn only lets go of it. The
                // output thread may be mid-way through sending the host a copy: wait
                // for it briefly, so the request doesn't land inside that copy.
                let held = control.try_lock_for(Duration::from_millis(250));
                // A socket takes writes from any thread; only their order needs the lock.
                let mut stream: &UnixStream = match &held {
                    Some(stream) => stream,
                    None => unsafe { &*control.data_ptr() },
                };
                if !detached.load(Ordering::Relaxed) {
                    let _ = if *direct {
                        stream.write_all(&[crate::host::FRAME_KILL])
                    } else {
                        stream.write_all(b"kill\n")
                    };
                }
                let _ = stream.shutdown(std::net::Shutdown::Both);
            }
        }
    }
}
/// Where a pane's shell runs: in this process, or in `lyn-host` so it survives Lyn.
enum Pty {
    Local {
        master: Box<dyn MasterPty + Send>,
        child: Option<Box<dyn Child + Send + Sync>>,
    },
    Hosted {
        id: String,
        master: OwnedFd,
        pid: i32,
        /// The host's connection, for ending the shell; shared with the output
        /// thread, which sends the host copies of what it read when `direct`.
        control: Arc<Mutex<UnixStream>>,
        /// Whether this Lyn reads the terminal itself (protocol 2) or the host relays.
        direct: bool,
        detached: AtomicBool,
    },
}
impl Pty {
    fn raw_fd(&self) -> Option<i32> {
        match self {
            Pty::Local { master, .. } => master.as_raw_fd(),
            Pty::Hosted { master, .. } => Some(master.as_raw_fd()),
        }
    }
    fn pid(&self) -> Option<i32> {
        match self {
            Pty::Local { child, .. } => Some(child.as_ref()?.process_id()? as i32),
            Pty::Hosted { pid, .. } => (*pid > 0).then_some(*pid),
        }
    }
    fn resize(&self, size: PtySize) -> Result<(), String> {
        match self {
            Pty::Local { master, .. } => master.resize(size).map_err(|e| e.to_string()),
            Pty::Hosted { master, .. } => {
                let window = libc::winsize {
                    ws_row: size.rows,
                    ws_col: size.cols,
                    ws_xpixel: size.pixel_width,
                    ws_ypixel: size.pixel_height,
                };
                if unsafe { libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ, &window) } != 0 {
                    return Err(std::io::Error::last_os_error().to_string());
                }
                Ok(())
            }
        }
    }
}
fn duplicate(fd: i32) -> Result<OwnedFd, String> {
    let copy = unsafe { libc::dup(fd) };
    if copy < 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(unsafe { OwnedFd::from_raw_fd(copy) })
}
/// What runs in a pane: the login shell, with Lyn's zsh integration when it's zsh.
struct Spec {
    program: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
}
/// The terminal's options from Settings: scrollback, the default cursor and the protocols Lyn
/// turns on.
pub fn term_config(settings: &Settings) -> alacritty_terminal::term::Config {
    use crate::settings::CursorStyle;
    alacritty_terminal::term::Config {
        scrolling_history: settings.scrollback,
        osc52: alacritty_terminal::term::Osc52::Disabled,
        // Programs such as Claude Code, Neovim and Helix ask for the Kitty keyboard
        // protocol to tell keys apart that legacy encodings merge (Shift-Return, Ctrl-I).
        kitty_keyboard: true,
        default_cursor_style: ansi::CursorStyle {
            shape: match settings.cursor_style {
                CursorStyle::Block => ansi::CursorShape::Block,
                CursorStyle::Bar => ansi::CursorShape::Beam,
                CursorStyle::Underline => ansi::CursorShape::Underline,
            },
            blinking: settings.cursor_blink,
        },
        ..Default::default()
    }
}

fn command_spec(settings: &Settings, script: Option<&str>) -> Result<Spec, String> {
    let mut args = vec!["-l".to_owned()];
    if let Some(script) = script {
        args.extend(["-c".to_owned(), script.to_owned()]);
    }
    let mut env = vec![
        ("TERM".to_owned(), "xterm-256color".to_owned()),
        ("COLORTERM".to_owned(), "truecolor".to_owned()),
        ("TERM_PROGRAM".to_owned(), "Lyn".to_owned()),
        (
            "TERM_PROGRAM_VERSION".to_owned(),
            env!("CARGO_PKG_VERSION").to_owned(),
        ),
    ];
    // Written for every shell: zsh uses them directly, bash users source lyn.bash.
    let dir = install_shell()?;
    if script.is_none()
        && Path::new(&settings.shell)
            .file_name()
            .is_some_and(|s| s == "zsh")
    {
        env.push(("LYN_SHELL_DIR".to_owned(), dir.display().to_string()));
        env.push((
            "LYN_USER_ZDOTDIR".to_owned(),
            std::env::var("ZDOTDIR").unwrap_or_default(),
        ));
        env.push(("ZDOTDIR".to_owned(), dir.display().to_string()));
    }
    Ok(Spec {
        program: settings.shell.clone(),
        args,
        env,
    })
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
        ("lyn.bash", include_str!("../assets/shell/lyn.bash")),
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

const MAX_CAPTURE_BYTES: usize = 512 * 1024;

/// Removes leading and trailing blank lines while keeping indentation on content lines.
fn trim_blank_lines(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    let Some(first) = lines.iter().position(|line| !line.is_empty()) else {
        return String::new();
    };
    let last = lines
        .iter()
        .rposition(|line| !line.is_empty())
        .unwrap_or(first);
    let mut joined = lines[first..=last].join("\n");
    if joined.len() > MAX_CAPTURE_BYTES {
        let mut end = MAX_CAPTURE_BYTES;
        while end > 0 && !joined.is_char_boundary(end) {
            end -= 1;
        }
        joined.truncate(end);
    }
    joined
}

/// Extracts clean, unwrapped text from `term` isolating the latest answer:
/// strips bottom TUI input boxes/footers, slices after the latest user prompt (matching
/// `last_prompt` when known, or prompt chrome / `start_abs_line` otherwise), removes
/// trailing timing footers and right-aligned timestamps, and dedents common left padding.
pub fn extract_output<T: EventListener>(
    term: &Term<T>,
    start_abs_line: Option<i64>,
    last_prompt: Option<&str>,
) -> Option<String> {
    use alacritty_terminal::term::TermMode;
    if term.columns() == 0 {
        return None;
    }
    let top = term.topmost_line().0;
    let bottom = term.bottommost_line().0;
    let history = term.grid().history_size() as i64;
    let alt = term.mode().contains(TermMode::ALT_SCREEN);

    // Read enough recent context to locate both the latest user prompt and the full reply
    // (capped to the last 400 rows so large scrollbacks stay fast).
    let scan_top = if alt {
        0.clamp(top, bottom)
    } else {
        let mark_line = start_abs_line
            .map(|abs| (abs - history).clamp(i64::from(top), i64::from(bottom)) as i32)
            .unwrap_or(0.clamp(top, bottom));
        mark_line.min(bottom.saturating_sub(400)).max(top)
    };
    let full_raw = grid_range_to_string(term, scan_top, bottom);
    let all_lines: Vec<String> = full_raw.lines().map(|l| l.trim_end().to_owned()).collect();
    if all_lines.iter().all(|l| l.is_empty()) {
        return None;
    }

    // 1. Cut off the bottom TUI input box and status/shortcut footer.
    let body_end = strip_bottom_input_chrome(&all_lines);
    let body = &all_lines[..body_end];

    // 2. Try to isolate everything after the latest submitted user prompt inside `body`.
    if let Some(prompt_end) = find_last_prompt_end(body, last_prompt) {
        let cleaned = clean_answer_lines(&body[prompt_end..]);
        if !cleaned.is_empty() {
            return Some(cleaned);
        }
    }

    // 3. Otherwise, in normal screen use `start_abs_line` (when set) above the input box.
    if !alt && let Some(abs) = start_abs_line {
        let start = abs - history + 1;
        if start <= i64::from(bottom) {
            let start = start.clamp(i64::from(top), i64::from(bottom)) as i32;
            let raw = grid_range_to_string(term, start, bottom);
            let lines: Vec<String> = raw.lines().map(|l| l.trim_end().to_owned()).collect();
            let cut = strip_bottom_input_chrome(&lines);
            let cleaned = clean_answer_lines(&lines[..cut]);
            if !cleaned.is_empty() {
                return Some(cleaned);
            }
        }
    }

    // 4. Fallback: visible screen above the bottom input box, minus any top TUI header bar.
    let visible_raw = grid_range_to_string(term, 0.clamp(top, bottom), bottom);
    let visible: Vec<String> = visible_raw
        .lines()
        .map(|l| l.trim_end().to_owned())
        .collect();
    let cut = strip_bottom_input_chrome(&visible);
    let cleaned = clean_answer_lines(&visible[..cut]);
    (!cleaned.is_empty()).then_some(cleaned)
}

/// Reads grid rows `start..=end` as visual text, joining soft-wrapped lines (`WRAPLINE`)
/// and rendering control cells (such as `\t` written by TUI cursor-movement optimizations)
/// as single spaces so they match the grid's exact columns.
fn grid_range_to_string<T: EventListener>(term: &Term<T>, start: i32, end: i32) -> String {
    use alacritty_terminal::{
        index::{Column, Line, Point},
        term::cell::Flags,
    };
    let cols = term.columns();
    if start > end || cols == 0 {
        return String::new();
    }
    let grid = term.grid();
    let mut out = String::new();
    for line in start..=end {
        let mut row = String::with_capacity(cols);
        for col in 0..cols {
            let cell = &grid[Point::new(Line(line), Column(col))];
            if cell
                .flags
                .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
            {
                continue;
            }
            row.push(if cell.c.is_control() { ' ' } else { cell.c });
            if let Some(zw) = cell.zerowidth() {
                row.extend(zw);
            }
        }
        let wrapped = grid[Point::new(Line(line), Column(cols - 1))]
            .flags
            .contains(Flags::WRAPLINE);
        if wrapped {
            out.push_str(&row);
        } else {
            out.push_str(row.trim_end_matches(' '));
            if line < end {
                out.push('\n');
            }
        }
    }
    out
}

fn is_box_rule(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.len() < 3 {
        return false;
    }
    let mut border_chars = 0usize;
    let mut total_chars = 0usize;
    for ch in trimmed.chars() {
        total_chars += 1;
        if matches!(
            ch,
            '─' | '━'
                | '═'
                | '┌'
                | '┐'
                | '└'
                | '┘'
                | '╭'
                | '╮'
                | '╰'
                | '╯'
                | '├'
                | '┤'
                | '┬'
                | '┴'
                | '┼'
                | '╔'
                | '╗'
                | '╚'
                | '╝'
                | '-'
                | '='
        ) {
            border_chars += 1;
        }
    }
    // Pure horizontal rule, or a labelled box border like `└─── Grok 4.7 (high) ──┘`.
    border_chars >= 3 && border_chars * 2 >= total_chars
}

/// Strips optional surrounding box vertical borders (`│` / `┃`) from a line.
fn strip_box_sides(line: &str) -> &str {
    let mut s = line.trim();
    if let Some(rest) = s.strip_prefix(['│', '┃', '║']) {
        s = rest;
    }
    if let Some(rest) = s.strip_suffix(['│', '┃', '║']) {
        s = rest;
    }
    s.trim()
}

/// True if `line` is an idle/empty input prompt inside a TUI or shell (e.g. `❯`, `│ ❯ │`, `>`).
fn is_empty_input_prompt(line: &str) -> bool {
    let inner = strip_box_sides(line)
        .trim_end_matches(['█', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '▯', '▢'])
        .trim();
    matches!(inner, "❯" | ">" | "›" | "»" | "✦" | "$" | "%")
        || inner
            .strip_suffix(['❯', '›', '»', '%', '$'])
            .is_some_and(|prefix| {
                // Plain shell prompt at the bottom like `~/code/lyn ❯` (no spaces after glyph).
                let p = prefix.trim();
                !p.is_empty()
                    && !p.contains("  ")
                    && p.len() <= 60
                    && line.trim_end().ends_with(['❯', '›', '»', '%', '$'])
            })
}

/// Returns the end index (exclusive) of `lines` before any bottom TUI input box / status bar.
fn strip_bottom_input_chrome(lines: &[String]) -> usize {
    let last_non_empty = match lines.iter().rposition(|l| !l.trim().is_empty()) {
        Some(idx) => idx,
        None => return 0,
    };
    let search_start = last_non_empty.saturating_sub(10);
    // Walk up from the bottom looking for an idle input prompt line.
    for i in (search_start..=last_non_empty).rev() {
        if !is_empty_input_prompt(&lines[i]) {
            continue;
        }
        // Walk upward past any immediately preceding top border of the input box (e.g. `┌───┐` or `───`).
        let mut cut = i;
        while cut > 0 {
            let prev = lines[cut - 1].trim();
            if prev.is_empty() || is_box_rule(prev) {
                cut -= 1;
            } else {
                break;
            }
        }
        // Only strip if actual content remains above the input box.
        if lines[..cut].iter().any(|l| !l.trim().is_empty()) {
            return cut;
        }
    }
    lines.len()
}

/// Strips a user-prompt prefix (`❯ `, `› `, `» `, `> `) and returns the prompt body.
fn strip_prompt_prefix(line: &str) -> Option<(char, &str)> {
    let trimmed = line.trim_start();
    let mut chars = trimmed.chars();
    let glyph = chars.next()?;
    if !matches!(glyph, '❯' | '›' | '»' | '>' | '✦') {
        return None;
    }
    let rest = chars.as_str();
    if rest.is_empty() || !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some((glyph, strip_trailing_timestamp(rest.trim())))
}

/// Normalizes whitespace for resilient prompt matching across soft/hard wraps.
fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Finds the line index immediately after the latest submitted user prompt in `lines`.
fn find_last_prompt_end(lines: &[String], last_prompt: Option<&str>) -> Option<usize> {
    if let Some(prompt) = last_prompt {
        let prompt_lines: Vec<String> = prompt
            .lines()
            .map(collapse_ws)
            .filter(|l| !l.is_empty())
            .collect();
        if let Some(first_norm) = prompt_lines.first() {
            // Take a stable prefix (up to 28 chars) so wrapped/truncated prompts still match.
            let needle: String = first_norm.chars().take(28).collect();
            for i in (0..lines.len()).rev() {
                let Some((_, body)) = strip_prompt_prefix(&lines[i]) else {
                    continue;
                };
                let body_norm = collapse_ws(body);
                if body_norm.is_empty() {
                    continue;
                }
                if body_norm.contains(&needle) || needle.starts_with(&body_norm) {
                    // Advance past any wrapped continuation lines belonging to this prompt.
                    let mut end = i + 1;
                    let remaining_norm = collapse_ws(prompt);
                    while end < lines.len() {
                        let next_trim = lines[end].trim();
                        if next_trim.is_empty() {
                            break;
                        }
                        if next_trim.starts_with(['●', '⏺']) || is_box_rule(next_trim) {
                            break;
                        }
                        let next_norm = collapse_ws(strip_trailing_timestamp(next_trim));
                        if !next_norm.is_empty() && remaining_norm.contains(&next_norm) {
                            end += 1;
                        } else {
                            break;
                        }
                    }
                    return Some(end);
                }
            }
        }
    }

    // Fallback when we don't have `last_prompt` (e.g. reattached session): look for the last
    // unambiguous TUI user-prompt line (`❯ text`, `› text`, `» text`, or `───\n> text`).
    for i in (0..lines.len()).rev() {
        let Some((glyph, body)) = strip_prompt_prefix(&lines[i]) else {
            continue;
        };
        if body.is_empty() {
            continue;
        }
        let is_unambiguous = matches!(glyph, '❯' | '›' | '»' | '✦')
            || (glyph == '>' && i > 0 && is_box_rule(&lines[i - 1]));
        if is_unambiguous {
            // Ensure there is actual answer text after this prompt line.
            if lines[i + 1..].iter().any(|l| !l.trim().is_empty()) {
                return Some(i + 1);
            }
        }
    }
    None
}

/// Strips a right-aligned timestamp (after 3+ spaces) such as `   4:19 PM` or `   16:19`.
fn strip_trailing_timestamp(line: &str) -> &str {
    let trimmed = line.trim_end();
    let Some((prefix, tail)) = split_after_wide_gap(trimmed) else {
        return trimmed;
    };
    if looks_like_timestamp(tail) {
        prefix.trim_end()
    } else {
        trimmed
    }
}

/// Splits `s` at the rightmost run of 3+ spaces into `(before, after)`.
fn split_after_wide_gap(s: &str) -> Option<(&str, &str)> {
    let bytes = s.as_bytes();
    let mut i = bytes.len();
    while i > 0 {
        if bytes[i - 1] == b' ' {
            let end = i;
            while i > 0 && bytes[i - 1] == b' ' {
                i -= 1;
            }
            if end - i >= 3 {
                return Some((&s[..i], &s[end..]));
            }
        } else {
            i -= 1;
        }
    }
    None
}

fn looks_like_timestamp(s: &str) -> bool {
    let core = s
        .strip_suffix(" AM")
        .or_else(|| s.strip_suffix(" PM"))
        .or_else(|| s.strip_suffix(" am"))
        .or_else(|| s.strip_suffix(" pm"))
        .unwrap_or(s);
    let mut parts = core.split(':');
    let (Some(h), Some(m)) = (parts.next(), parts.next()) else {
        return false;
    };
    let s_ok = match parts.next() {
        None => true,
        Some(sec) => sec.len() == 2 && sec.bytes().all(|b| b.is_ascii_digit()),
    };
    parts.next().is_none()
        && s_ok
        && (1..=2).contains(&h.len())
        && h.bytes().all(|b| b.is_ascii_digit())
        && m.len() == 2
        && m.bytes().all(|b| b.is_ascii_digit())
}

/// True for trailing agent timing lines like `Worked for 8.0s` or `✻ Cooked for 2s · done 4:19 PM`.
fn is_timing_footer(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.len() > 80 {
        return false;
    }
    let rest = trimmed
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .trim_start();
    let mut words = rest.split_whitespace();
    let (Some(verb), Some(for_word), Some(dur)) = (words.next(), words.next(), words.next()) else {
        return false;
    };
    verb.chars().all(char::is_alphabetic)
        && for_word.eq_ignore_ascii_case("for")
        && dur.chars().next().is_some_and(|c| c.is_ascii_digit())
        && (dur.ends_with("ms") || dur.ends_with('s') || dur.ends_with('m') || dur.ends_with('h'))
}

/// Cleans sliced answer lines: strips trailing timing footers, right-aligned timestamps,
/// leading Claude response bullet (`● ` / `⏺ `), and common left-margin indentation.
fn clean_answer_lines(raw: &[String]) -> String {
    let mut lines: Vec<&str> = raw
        .iter()
        .map(|l| strip_trailing_timestamp(l.as_str()))
        .collect();
    while lines.first().is_some_and(|l| l.trim().is_empty()) {
        lines.remove(0);
    }
    while let Some(&last) = lines.last() {
        if last.trim().is_empty() || is_timing_footer(last) || is_box_rule(last) {
            lines.pop();
        } else {
            break;
        }
    }
    if lines.is_empty() {
        return String::new();
    }
    // Dedent common leading spaces while keeping relative indentation intact.
    let min_indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.bytes().take_while(|&b| b == b' ').count())
        .min()
        .unwrap_or(0);
    let mut out: Vec<String> = lines
        .into_iter()
        .map(|l| {
            if l.len() >= min_indent {
                l[min_indent..].to_owned()
            } else {
                String::new()
            }
        })
        .collect();
    if let Some(first) = out.first_mut()
        && let Some(rest) = first
            .strip_prefix("● ")
            .or_else(|| first.strip_prefix("⏺ "))
    {
        *first = rest.to_owned();
    }
    trim_blank_lines(&out.join("\n"))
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
    #[test]
    fn reads_of_a_burst_are_paced_by_what_they_return() {
        let mut pace = Pace(Duration::from_micros(8));
        // Small reads: the program prints slower than we read, so wait a little longer.
        for _ in 0..100 {
            pace.after(200);
        }
        assert_eq!(pace.after(200), SLOWEST_PACE);
        // A read in the comfortable middle changes nothing.
        assert_eq!(pace.after(800), SLOWEST_PACE);
        // A full read: the kernel's buffer is filling, so read again at once and
        // wait less from now on.
        assert_eq!(pace.after(FULL_READ), Duration::ZERO);
        assert!(pace.after(800) < SLOWEST_PACE);
        for _ in 0..100 {
            pace.after(FULL_READ);
        }
        assert_eq!(pace.after(800), Duration::ZERO);
    }

    #[test]
    fn inline_images_are_captured_with_their_size() {
        // A 3×2 PNG header is enough for the size; the rest isn't read here.
        let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
        png.extend_from_slice(&3u32.to_be_bytes());
        png.extend_from_slice(&2u32.to_be_bytes());
        assert_eq!(image_dimensions(&png), Some((3, 2)));
        assert_eq!(image_dimensions(b"GIF89a\x05\x00\x07\x00"), Some((5, 7)));
        assert_eq!(image_dimensions(b"not an image"), None);
        assert_eq!(base64_decode(b"THlu\nIQ==").unwrap(), b"Lyn!");
        let mut observer = ShellObserver::default();
        let mut meta = Metadata::default();
        let stream = b"text\x1b]1337;File=inline=1;width=10:THluIQ==\x07more";
        observer.advance(stream, &mut meta);
        assert_eq!(observer.images.len(), 1);
        let (end, args, bytes) = &observer.images[0];
        assert_eq!(
            &stream[..*end],
            b"text\x1b]1337;File=inline=1;width=10:THluIQ==\x07"
        );
        assert_eq!(args, "inline=1;width=10");
        assert_eq!(bytes, b"Lyn!");
    }
    #[test]
    fn standard_marks_from_other_shells_feed_the_journal() {
        let mut observer = ShellObserver::default();
        let mut meta = Metadata::default();
        observer.advance(
            b"\x1b]7;file://mac.local/Users/me/My%20Project\x07\x1b]133;A\x07$ \x1b]133;B\x07\x1b]133;C;cmdline=cargo%20test\x07running\r\n\x1b]133;D;101\x07",
            &mut meta,
        );
        assert_eq!(meta.cwd, "/Users/me/My Project");
        assert_eq!(meta.commands[0].command, "cargo test");
        assert_eq!(meta.commands[0].cwd, "/Users/me/My Project");
        assert_eq!(meta.commands[0].exit_code, Some(101));
        assert!(meta.finished.is_some() && observer.prompt_returned);
        // Lyn's own hooks win once they've spoken.
        let mut meta = Metadata::default();
        observer.advance(
            b"\x1b]777;cwd;/tmp\x07\x1b]7;file://h/elsewhere\x07\x1b]133;C\x07",
            &mut meta,
        );
        assert_eq!(meta.cwd, "/tmp");
        assert!(meta.commands.is_empty());
    }
    #[test]
    fn notifications_programs_ask_for_are_collected() {
        let mut observer = ShellObserver::default();
        let mut meta = Metadata::default();
        observer.advance(
            b"\x1b]9;Build done\x07\x1b]777;notify;Claude Code;Waiting for you\x07\x1b]9;4;1;50\x07\x1b]99;i=1;Tests passed\x1b\\",
            &mut meta,
        );
        assert_eq!(
            meta.notices,
            vec![
                Notice {
                    title: String::new(),
                    body: "Build done".into()
                },
                Notice {
                    title: "Claude Code".into(),
                    body: "Waiting for you".into()
                },
                Notice {
                    title: String::new(),
                    body: "Tests passed".into()
                },
            ]
        );
        // Control characters can't reach the notification.
        let mut meta = Metadata::default();
        observer.advance(b"\x1b]9;a\x08b\x07", &mut meta);
        assert_eq!(meta.notices[0].body, "ab");
    }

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
    #[test]
    fn extract_output_captures_only_text_after_submit_bookmark() {
        use alacritty_terminal::event::VoidListener;
        let mut term = Term::new(
            alacritty_terminal::term::Config {
                scrolling_history: 200,
                ..Default::default()
            },
            &Size {
                columns: 40,
                rows: 6,
            },
            VoidListener,
        );
        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(
            &mut term,
            b"> first question\r\nfirst answer\r\n> second question",
        );
        let mark = term.grid().history_size() as i64 + i64::from(term.grid().cursor.point.line.0);
        parser.advance(
            &mut term,
            b"\r\nline one of answer\r\n  indented line two\r\nline three\r\nline four\r\nline five\r\n",
        );
        let captured = extract_output(&term, Some(mark), Some("second question")).unwrap();
        assert_eq!(
            captured,
            "line one of answer\n  indented line two\nline three\nline four\nline five"
        );
    }
    #[test]
    fn extract_output_rejoins_soft_wraps_and_handles_alt_screen() {
        use alacritty_terminal::event::VoidListener;
        let mut term = Term::new(
            alacritty_terminal::term::Config {
                scrolling_history: 200,
                ..Default::default()
            },
            &Size {
                columns: 10,
                rows: 6,
            },
            VoidListener,
        );
        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, b"abcdefghijklmno\r\nsecond");
        assert_eq!(
            extract_output(&term, None, None).as_deref(),
            Some("abcdefghijklmno\nsecond")
        );
        // Enter alternate screen: bookmark from normal screen is ignored and visible screen is read.
        parser.advance(&mut term, b"\x1b[?1049h\x1b[HALT OUTPUT");
        assert_eq!(
            extract_output(&term, Some(999), None).as_deref(),
            Some("ALT OUTPUT")
        );
    }
    #[test]
    fn extract_output_isolates_grok_claude_and_antigravity_answers() {
        use alacritty_terminal::event::VoidListener;
        let feed = |cols: usize, rows: usize, bytes: &[u8]| {
            let mut term = Term::new(
                alacritty_terminal::term::Config {
                    scrolling_history: 200,
                    ..Default::default()
                },
                &Size {
                    columns: cols,
                    rows,
                },
                VoidListener,
            );
            let mut parser: ansi::Processor = ansi::Processor::new();
            parser.advance(&mut term, bytes);
            term
        };

        // 1. Grok in alternate screen: top token bar, prompt + timestamp, answer + timestamp,
        //    timing footer, boxed input prompt, and shortcut footer.
        let grok = feed(
            60,
            18,
            concat!(
                "\x1b[?1049h\x1b[H",
                "/V/MARGE/code              21k / 256k | [Dashboard]\r\n\r\n",
                "  › hvad er 2+2?                            4:19 PM\r\n\r\n",
                "  2 + 2 er 4.                               4:19 PM\r\n\r\n",
                "  Worked for 8.0s\r\n\r\n\r\n",
                "┌──────────────────────────────────────────────────┐\r\n",
                "│ ›                                                │\r\n",
                "└─────────────────────────────── Grok 4.7 (high) ──┘\r\n",
                "Shift+Tab:mode   |   Ctrl+x:shortcuts"
            )
            .as_bytes(),
        );
        assert_eq!(
            extract_output(&grok, None, Some("hvad er 2+2?")).as_deref(),
            Some("2 + 2 er 4.")
        );
        // Also works without `last_prompt` (e.g. after Lyn restarts and reattaches).
        assert_eq!(
            extract_output(&grok, None, None).as_deref(),
            Some("2 + 2 er 4.")
        );

        // 2. Claude Code: banner, prompt, bulleted answer, timing footer, bottom ruled prompt.
        let claude = feed(
            60,
            16,
            concat!(
                "  Claude Code v2.1.345\r\n",
                "  Opus 5.5 with high effort\r\n\r\n",
                "❯ hvad er 2+2?\r\n",
                "● 2 + 2 = 4.\r\n",
                "✻ Cooked for 2s · done 4:19 PM\r\n\r\n",
                "──────────────────────────────────────────────\r\n",
                "❯ \r\n",
                "──────────────────────────────────────────────\r\n",
                "▸▸ auto mode on (shift+tab to cycle)"
            )
            .as_bytes(),
        );
        assert_eq!(
            extract_output(&claude, None, Some("hvad er 2+2?")).as_deref(),
            Some("2 + 2 = 4.")
        );
        assert_eq!(
            extract_output(&claude, None, None).as_deref(),
            Some("2 + 2 = 4.")
        );

        // 3. Antigravity CLI (`agy`): header, ruled `> prompt`, indented answer, bottom prompt.
        let agy = feed(
            60,
            16,
            concat!(
                "  Antigravity CLI 1.5.29\r\n\r\n",
                "──────────────────────────────────────────────\r\n",
                "> hvad er 2+2?\r\n\r\n",
                "  4\r\n\r\n",
                "──────────────────────────────────────────────\r\n",
                "> \r\n",
                "──────────────────────────────────────────────\r\n",
                "? for shortcuts     auto · Gemini 4 Neon · high"
            )
            .as_bytes(),
        );
        assert_eq!(
            extract_output(&agy, None, Some("hvad er 2+2?")).as_deref(),
            Some("4")
        );
        assert_eq!(extract_output(&agy, None, None).as_deref(), Some("4"));

        // 4. Multi-line answer containing a markdown blockquote (`> ...`) is not truncated.
        let blockquote = feed(
            60,
            16,
            concat!(
                "❯ Explain lifetimes\r\n",
                "Summary:\r\n",
                "> Lifetimes keep references valid.\r\n",
                "  code:\r\n",
                "    fn foo<'a>(x: &'a str) {}\r\n",
                "Worked for 3.2s\r\n",
                "──────────────────────────────────────────────\r\n",
                "❯ "
            )
            .as_bytes(),
        );
        assert_eq!(
            extract_output(&blockquote, None, Some("Explain lifetimes")).as_deref(),
            Some(
                "Summary:\n> Lifetimes keep references valid.\n  code:\n    fn foo<'a>(x: &'a str) {}"
            )
        );

        // 5. TUI cursor-movement `\t` optimization onto a tab stop renders/extracts as a space.
        let tab_opt = feed(
            60,
            8,
            concat!(
                "❯ Check math\r\n",
                "  \"√ betyder de\tpositive rod\"\r\n",
                "──────────────────────────────────────────────\r\n",
                "❯ "
            )
            .as_bytes(),
        );
        assert_eq!(
            extract_output(&tab_opt, None, Some("Check math")).as_deref(),
            Some("\"√ betyder de positive rod\"")
        );
    }
}
