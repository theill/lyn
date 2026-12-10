//! `lyn-host`: keeps shells running while Lyn's window comes and goes.
//!
//! Lyn starts the host on demand and opens one connection per pane over a private Unix
//! socket in its support folder. The host owns each pane's PTY and shell. Over the
//! connection it hands Lyn a duplicate of the PTY's master descriptor (for input,
//! resizes and asking which program is in the foreground), then streams the shell's
//! output: first the last few megabytes it kept, then everything new.
//!
//! When Lyn quits, crashes or is rebuilt, the connection just closes and the shell keeps
//! running. The next Lyn attaches by the pane's id and replays the kept output, so the
//! scrollback and the running programs come back. Closing a pane sends `kill`. A shell
//! nobody attaches to for [`GRACE`] is ended, and the host leaves once it has no shells.

use crate::settings::Settings;
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    io::{BufRead, BufReader, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{
            fs::PermissionsExt,
            net::{UnixListener, UnixStream},
        },
    },
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

/// Bumped when the conversation between Lyn and the host changes. Since 2, Lyn reads
/// the terminal itself while attached and sends the host a copy of what it read; a
/// host from before that relays the output instead, and listens on its own socket.
pub const PROTOCOL: u32 = 2;
const RELAY_PROTOCOL: u32 = 1;
/// A copy of output Lyn read from the terminal: this byte, its length as four
/// big-endian bytes, then the bytes.
pub const FRAME_OUTPUT: u8 = b'O';
/// Ends the shell.
pub const FRAME_KILL: u8 = b'K';
/// How long a shell outlives a Lyn that doesn't come back for it.
pub const GRACE: Duration = Duration::from_secs(600);
/// How much of each shell's output the host keeps for replay.
const REPLAY: usize = 4 << 20;

/// The host's socket: in Lyn's support folder, or, where that path is longer than a
/// socket address allows (104 bytes on macOS), in the private temporary folder under
/// a name derived from the support folder, so separate homes never share a host.
pub fn socket_path() -> PathBuf {
    socket_named("host2")
}

/// Where a host from before protocol 2 listens. A Lyn that replaced an older one
/// finds the shells that older host still keeps there.
fn relay_socket_path() -> PathBuf {
    socket_named("host")
}

fn socket_named(name: &str) -> PathBuf {
    let dir = Settings::directory();
    let path = dir.join(format!("{name}.sock"));
    if path.as_os_str().len() < 100 {
        return path;
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in dir.as_os_str().as_encoded_bytes() {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    std::env::temp_dir().join(format!("lyn-{name}-{hash:016x}.sock"))
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Request {
    Spawn {
        protocol: u32,
        id: String,
        program: String,
        args: Vec<String>,
        cwd: String,
        env: Vec<(String, String)>,
        rows: u16,
        cols: u16,
    },
    Attach {
        protocol: u32,
        id: String,
    },
}

#[derive(Serialize, Deserialize, Debug, Default, PartialEq)]
pub struct Reply {
    pub error: Option<String>,
    /// The shell's process id, for asking the kernel for its folder.
    pub pid: i32,
    /// The size the kept output was written at.
    pub rows: u16,
    pub cols: u16,
    /// How many bytes of kept output come before live output.
    pub replay: u64,
}

/// A pane's connection to its shell in the host.
pub struct Attached {
    /// Kept output comes first. After it, when `direct`, Lyn reads the terminal from
    /// `master` and writes frames here; otherwise live output follows and the line
    /// `kill` ends the shell.
    pub stream: UnixStream,
    /// False for a host from before protocol 2, which relays the output.
    pub direct: bool,
    /// A duplicate of the PTY's master: write input to it, resize it, ask it for the
    /// foreground process group.
    pub master: OwnedFd,
    pub reply: Reply,
}

/// Starts a shell in the host.
pub fn spawn(request: Request) -> Result<Attached, String> {
    turned_on()?;
    exchange(connect()?, &request, true)
}

/// Reconnects to a shell the host is still keeping.
pub fn attach(id: &str) -> Result<Attached, String> {
    turned_on()?;
    let current = UnixStream::connect(socket_path())
        .map_err(|e| e.to_string())
        .and_then(|stream| {
            let request = Request::Attach {
                protocol: PROTOCOL,
                id: id.to_owned(),
            };
            exchange(stream, &request, true)
        });
    if current.is_ok() {
        return current;
    }
    // The shell may live in the host of the Lyn this one replaced.
    let Ok(stream) = UnixStream::connect(relay_socket_path()) else {
        return current;
    };
    let request = Request::Attach {
        protocol: RELAY_PROTOCOL,
        id: id.to_owned(),
    };
    exchange(stream, &request, false).or(current)
}

fn turned_on() -> Result<(), String> {
    if std::env::var_os("LYN_NO_HOST").is_some() {
        return Err("the host is turned off (LYN_NO_HOST)".into());
    }
    Ok(())
}

fn exchange(mut stream: UnixStream, request: &Request, direct: bool) -> Result<Attached, String> {
    let mut line = serde_json::to_vec(request).map_err(|e| e.to_string())?;
    line.push(b'\n');
    stream.write_all(&line).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    let mut length = [0u8; 4];
    let master = recv_with_fd(&stream, &mut length)?;
    let mut json = vec![0u8; u32::from_be_bytes(length) as usize];
    stream.read_exact(&mut json).map_err(|e| e.to_string())?;
    let reply: Reply = serde_json::from_slice(&json).map_err(|e| e.to_string())?;
    if let Some(error) = reply.error {
        return Err(error);
    }
    stream.set_read_timeout(None).map_err(|e| e.to_string())?;
    let master = master.ok_or("the host sent no terminal")?;
    Ok(Attached {
        stream,
        direct,
        master,
        reply,
    })
}

/// Connects to the host, starting it first if it isn't running.
fn connect() -> Result<UnixStream, String> {
    let path = socket_path();
    if let Ok(stream) = UnixStream::connect(&path) {
        return Ok(stream);
    }
    let host = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("lyn-host");
    if !host.exists() {
        return Err(format!("{} is missing", host.display()));
    }
    let mut command = std::process::Command::new(&host);
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // Its own session, so it outlives Lyn and Lyn's terminal signals never reach it.
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    command
        .spawn()
        .map_err(|e| format!("can't start the host: {e}"))?;
    for _ in 0..100 {
        if let Ok(stream) = UnixStream::connect(&path) {
            return Ok(stream);
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err("the host didn't start".into())
}

struct Shell {
    /// Kept open for the life of the shell; `fd` is its descriptor.
    master: parking_lot::Mutex<Box<dyn MasterPty + Send>>,
    fd: i32,
    killer: parking_lot::Mutex<Box<dyn ChildKiller + Send + Sync>>,
    pid: i32,
    /// Kept output, and the attached connection with its number, under one lock so a
    /// new connection gets the kept output and then exactly the bytes after it.
    output: parking_lot::Mutex<Output>,
    /// Signalled when the attached Lyn lets go, so the host reads the terminal again.
    resume: parking_lot::Condvar,
}

struct Output {
    kept: VecDeque<u8>,
    /// The attached Lyn. While there is one, it reads the terminal and the host
    /// only keeps the copies it sends.
    client: Option<(u64, UnixStream)>,
    detached_since: Option<Instant>,
}

impl Output {
    fn keep(&mut self, bytes: &[u8]) {
        self.kept.extend(bytes);
        let excess = self.kept.len().saturating_sub(REPLAY);
        self.kept.drain(..excess);
    }
}

/// Waits until `fd` has something to read (or has ended); `timeout` as for `poll`.
pub(crate) fn readable(fd: i32, timeout: i32) -> bool {
    loop {
        let mut fds = [libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        }];
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), 1, timeout) };
        if ready < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return false;
        }
        return ready > 0;
    }
}

impl Shell {
    fn hang_up(&self) {
        let group = unsafe { libc::tcgetpgrp(self.fd) };
        if group > 0 {
            unsafe { libc::kill(-group, libc::SIGHUP) };
        }
        let _ = self.killer.lock().kill();
    }
}

type Shells = Arc<parking_lot::Mutex<HashMap<String, Arc<Shell>>>>;

/// Runs the host until it has had no shells for a while.
pub fn serve() -> Result<(), String> {
    let path = socket_path();
    if UnixStream::connect(&path).is_ok() {
        return Err("another host is already running".into());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
        .map_err(|e| e.to_string())?;
    let shells: Shells = Arc::default();
    let connections = Arc::new(AtomicU64::new(0));
    {
        let shells = shells.clone();
        let path = path.clone();
        thread::spawn(move || reap(&shells, &path));
    }
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let shells = shells.clone();
        let number = connections.fetch_add(1, Ordering::Relaxed) + 1;
        thread::spawn(move || {
            if let Err(error) = handle(stream, &shells, number) {
                eprintln!("lyn-host: {error}");
            }
        });
    }
    Ok(())
}

/// Ends shells left alone past the grace period, and the host once it has none.
fn reap(shells: &Shells, path: &std::path::Path) {
    let mut empty_since = Instant::now();
    loop {
        thread::sleep(Duration::from_secs(5));
        let map = shells.lock();
        for shell in map.values() {
            let output = shell.output.lock();
            if output
                .detached_since
                .is_some_and(|since| since.elapsed() > GRACE)
            {
                drop(output);
                shell.hang_up();
            }
        }
        if map.is_empty() {
            if empty_since.elapsed() > Duration::from_secs(30) {
                let _ = std::fs::remove_file(path);
                std::process::exit(0);
            }
        } else {
            empty_since = Instant::now();
        }
    }
}

fn handle(stream: UnixStream, shells: &Shells, number: u64) -> Result<(), String> {
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    // Shells started here run with Lyn's macOS privacy permissions, so only Lyn itself
    // may ask for them. Checked once the request has arrived, against the process that
    // connected.
    if !trusted_peer(&stream) {
        return Err("refused a connection from a program that isn't Lyn".into());
    }
    let request: Request = serde_json::from_str(&line).map_err(|e| e.to_string())?;
    let (id, shell) = match request {
        Request::Spawn {
            protocol,
            id,
            program,
            args,
            cwd,
            env,
            rows,
            cols,
        } => {
            if protocol != PROTOCOL {
                return refuse(&stream, "Lyn and its host are different versions");
            }
            match start(&program, &args, &cwd, &env, rows, cols, shells, &id) {
                Ok(shell) => (id, shell),
                Err(error) => return refuse(&stream, &error),
            }
        }
        Request::Attach { protocol, id } => {
            if protocol != PROTOCOL {
                return refuse(&stream, "Lyn and its host are different versions");
            }
            let Some(shell) = shells.lock().get(&id).cloned() else {
                return refuse(&stream, "that shell has ended");
            };
            (id, shell)
        }
    };
    let raw = shell.fd;
    let size = shell.master.lock().get_size().unwrap_or(PtySize {
        rows: 30,
        cols: 100,
        pixel_width: 0,
        pixel_height: 0,
    });
    {
        let mut output = shell.output.lock();
        let reply = Reply {
            error: None,
            pid: shell.pid,
            rows: size.rows,
            cols: size.cols,
            replay: output.kept.len() as u64,
        };
        let json = serde_json::to_vec(&reply).map_err(|e| e.to_string())?;
        send_with_fd(&stream, &(json.len() as u32).to_be_bytes(), raw)?;
        let mut writer = stream.try_clone().map_err(|e| e.to_string())?;
        writer.write_all(&json).map_err(|e| e.to_string())?;
        let (front, back) = output.kept.as_slices();
        writer.write_all(front).map_err(|e| e.to_string())?;
        writer.write_all(back).map_err(|e| e.to_string())?;
        // A newer window takes over from an older one still attached. From here the
        // attached Lyn reads the terminal; the host's own reader waits.
        if let Some((_, old)) = output.client.replace((number, writer)) {
            let _ = old.shutdown(std::net::Shutdown::Both);
        }
        output.detached_since = None;
    }
    // Lyn sends copies of the output it read, or asks for the shell to end; the
    // connection closing just detaches.
    let mut copy = Vec::new();
    loop {
        let mut tag = [0u8; 1];
        if reader.read_exact(&mut tag).is_err() {
            break;
        }
        match tag[0] {
            FRAME_OUTPUT => {
                let mut length = [0u8; 4];
                if reader.read_exact(&mut length).is_err() {
                    break;
                }
                let length = u32::from_be_bytes(length) as usize;
                if length > REPLAY {
                    break;
                }
                copy.resize(length, 0);
                if reader.read_exact(&mut copy).is_err() {
                    break;
                }
                let mut output = shell.output.lock();
                // Copies from a Lyn another one took over from would land out of order.
                if output.client.as_ref().is_some_and(|(n, _)| *n == number) {
                    output.keep(&copy);
                }
            }
            FRAME_KILL => {
                shell.hang_up();
                shells.lock().remove(&id);
                break;
            }
            _ => break,
        }
    }
    let mut output = shell.output.lock();
    if output.client.as_ref().is_some_and(|(n, _)| *n == number) {
        output.client = None;
        output.detached_since = Some(Instant::now());
        // The host reads the terminal again; if the shell has ended, it finds out.
        shell.resume.notify_all();
    }
    Ok(())
}

/// Whether the other end of `stream` is this user's Lyn.
///
/// A release host is signed with Lyn's Developer ID: then the connecting process itself,
/// named by its audit token rather than its process id (which an exec keeps), must be
/// signed by the same team as Lyn's app, so no other program can pass, even by turning
/// into Lyn after connecting. A development build isn't team-signed: there the peer
/// must be the Lyn executable beside the host.
fn trusted_peer(stream: &UnixStream) -> bool {
    let fd = stream.as_raw_fd();
    let (mut uid, mut gid) = (0, 0);
    if unsafe { libc::getpeereid(fd, &mut uid, &mut gid) } != 0 || uid != unsafe { libc::geteuid() }
    {
        return false;
    }
    match signing::own_team() {
        Some(team) => signing::peer_meets(fd, &signing::lyn_requirement(&team)),
        None => peer_is_beside_host(fd),
    }
}

/// Development builds: the peer's executable is the Lyn next to this host.
fn peer_is_beside_host(fd: i32) -> bool {
    let mut pid: libc::pid_t = 0;
    let mut length = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
    let asked = unsafe {
        libc::getsockopt(
            fd,
            libc::SOL_LOCAL,
            libc::LOCAL_PEERPID,
            (&mut pid as *mut libc::pid_t).cast(),
            &mut length,
        )
    };
    if asked != 0 || pid <= 0 {
        return false;
    }
    let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let read = unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    if read <= 0 {
        return false;
    }
    buffer.truncate(read as usize);
    let peer = PathBuf::from(String::from_utf8_lossy(&buffer).into_owned());
    let Ok(host) = std::env::current_exe() else {
        return false;
    };
    let canonical = |p: &std::path::Path| std::fs::canonicalize(p).ok();
    let peer = canonical(&peer);
    ["Lyn", "lyn"]
        .iter()
        .any(|name| peer.is_some() && canonical(&host.with_file_name(name)) == peer)
}

/// Code-signing checks through Security.framework.
mod signing {
    use std::ffi::c_void;

    type CfRef = *const c_void;
    const UTF8: u32 = 0x0800_0100;
    /// Lyn's bundle id, which its main executable is signed under.
    const BUNDLE_ID: &str = "dk.lyn.terminal";

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFTypeDictionaryKeyCallBacks: u8;
        static kCFTypeDictionaryValueCallBacks: u8;
        fn CFDataCreate(allocator: CfRef, bytes: *const u8, length: isize) -> CfRef;
        fn CFStringCreateWithBytes(
            allocator: CfRef,
            bytes: *const u8,
            length: isize,
            encoding: u32,
            external: u8,
        ) -> CfRef;
        fn CFDictionaryCreate(
            allocator: CfRef,
            keys: *const CfRef,
            values: *const CfRef,
            count: isize,
            key_callbacks: *const c_void,
            value_callbacks: *const c_void,
        ) -> CfRef;
        fn CFRelease(object: CfRef);
    }
    #[link(name = "Security", kind = "framework")]
    unsafe extern "C" {
        static kSecGuestAttributeAudit: CfRef;
        fn SecCodeCopySelf(flags: u32, code: *mut CfRef) -> i32;
        fn SecCodeCopyGuestWithAttributes(
            host: CfRef,
            attributes: CfRef,
            flags: u32,
            guest: *mut CfRef,
        ) -> i32;
        fn SecRequirementCreateWithString(text: CfRef, flags: u32, requirement: *mut CfRef) -> i32;
        fn SecCodeCheckValidity(code: CfRef, flags: u32, requirement: CfRef) -> i32;
    }

    /// Releases a Core Foundation object when dropped.
    struct Owned(CfRef);
    impl Drop for Owned {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    fn requirement(text: &str) -> Option<Owned> {
        let string = Owned(unsafe {
            CFStringCreateWithBytes(
                std::ptr::null(),
                text.as_ptr(),
                text.len() as isize,
                UTF8,
                0,
            )
        });
        if string.0.is_null() {
            return None;
        }
        let mut requirement = std::ptr::null();
        let status = unsafe { SecRequirementCreateWithString(string.0, 0, &mut requirement) };
        (status == 0).then(|| Owned(requirement))
    }

    /// Lyn's app, signed by `team`.
    pub fn lyn_requirement(team: &str) -> String {
        format!(
            "anchor apple generic and identifier \"{BUNDLE_ID}\" and certificate leaf[subject.OU] = \"{team}\""
        )
    }

    /// The Developer ID team this host is signed by, or `None` for a development build.
    pub fn own_team() -> Option<String> {
        static TEAM: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        TEAM.get_or_init(|| {
            let team = env!("LYN_TEAM_ID");
            if team.is_empty() {
                return None;
            }
            let mut code = std::ptr::null();
            if unsafe { SecCodeCopySelf(0, &mut code) } != 0 {
                return None;
            }
            let code = Owned(code);
            let signed_by_team = requirement(&format!(
                "anchor apple generic and certificate leaf[subject.OU] = \"{team}\""
            ))
            .is_some_and(|r| unsafe { SecCodeCheckValidity(code.0, 0, r.0) } == 0);
            signed_by_team.then(|| team.to_owned())
        })
        .clone()
    }

    /// Whether the process at the other end of the socket `fd`, named by the audit token
    /// the kernel recorded when it connected, meets `text`.
    pub fn peer_meets(fd: i32, text: &str) -> bool {
        let mut token = [0u8; 32];
        let mut length = token.len() as libc::socklen_t;
        let asked = unsafe {
            libc::getsockopt(
                fd,
                libc::SOL_LOCAL,
                libc::LOCAL_PEERTOKEN,
                token.as_mut_ptr().cast(),
                &mut length,
            )
        };
        if asked != 0 || length as usize != token.len() {
            return false;
        }
        let data = Owned(unsafe { CFDataCreate(std::ptr::null(), token.as_ptr(), 32) });
        let Some(requirement) = requirement(text) else {
            return false;
        };
        unsafe {
            let keys = [kSecGuestAttributeAudit];
            let values = [data.0];
            let attributes = Owned(CFDictionaryCreate(
                std::ptr::null(),
                keys.as_ptr(),
                values.as_ptr(),
                1,
                (&raw const kCFTypeDictionaryKeyCallBacks).cast(),
                (&raw const kCFTypeDictionaryValueCallBacks).cast(),
            ));
            let mut guest = std::ptr::null();
            if SecCodeCopyGuestWithAttributes(std::ptr::null(), attributes.0, 0, &mut guest) != 0 {
                return false;
            }
            let guest = Owned(guest);
            SecCodeCheckValidity(guest.0, 0, requirement.0) == 0
        }
    }
}

fn refuse(stream: &UnixStream, error: &str) -> Result<(), String> {
    let reply = Reply {
        error: Some(error.to_owned()),
        ..Default::default()
    };
    let json = serde_json::to_vec(&reply).map_err(|e| e.to_string())?;
    let mut stream = stream.try_clone().map_err(|e| e.to_string())?;
    stream
        .write_all(&(json.len() as u32).to_be_bytes())
        .and_then(|()| stream.write_all(&json))
        .map_err(|e| e.to_string())
}

#[allow(clippy::too_many_arguments)]
fn start(
    program: &str,
    args: &[String],
    cwd: &str,
    env: &[(String, String)],
    rows: u16,
    cols: u16,
    shells: &Shells,
    id: &str,
) -> Result<Arc<Shell>, String> {
    if shells.lock().contains_key(id) {
        return Err("a shell with that id is already running".into());
    }
    let pair = native_pty_system()
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| e.to_string())?;
    let mut command = CommandBuilder::new(program);
    command.args(args);
    command.cwd(cwd);
    for (key, value) in env {
        command.env(key, value);
    }
    let mut child = pair
        .slave
        .spawn_command(command)
        .map_err(|e| format!("Cannot start {program}: {e}"))?;
    drop(pair.slave);
    let pid = child.process_id().unwrap_or(0) as i32;
    let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
    let fd = pair
        .master
        .as_raw_fd()
        .ok_or("the terminal has no descriptor")?;
    let shell = Arc::new(Shell {
        killer: parking_lot::Mutex::new(child.clone_killer()),
        master: parking_lot::Mutex::new(pair.master),
        fd,
        pid,
        output: parking_lot::Mutex::new(Output {
            kept: VecDeque::new(),
            client: None,
            detached_since: Some(Instant::now()),
        }),
        resume: parking_lot::Condvar::new(),
    });
    shells.lock().insert(id.to_owned(), shell.clone());
    thread::spawn(move || {
        let _ = child.wait();
    });
    let reading = shell.clone();
    let reading_shells = shells.clone();
    let reading_id = id.to_owned();
    thread::spawn(move || {
        let mut buffer = [0u8; 65536];
        loop {
            // With no Lyn attached, the host reads the terminal so the shell never
            // stalls on a full terminal, and keeps what it read for the next Lyn.
            if !readable(fd, -1) {
                break;
            }
            let mut output = reading.output.lock();
            while output.client.is_some() {
                reading.resume.wait(&mut output);
            }
            // The Lyn that just let go may have read what was there.
            if !readable(fd, 0) {
                continue;
            }
            // Read with the lock held: an attaching Lyn then gets exactly the bytes
            // read so far as kept output, and reads every later one itself.
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => output.keep(&buffer[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        // The shell is gone: its connection closes, so Lyn sees it exit.
        let mut output = reading.output.lock();
        if let Some((_, client)) = output.client.take() {
            let _ = client.shutdown(std::net::Shutdown::Both);
        }
        drop(output);
        reading_shells.lock().remove(&reading_id);
    });
    Ok(shell)
}

/// Sends `data` with a file descriptor attached (SCM_RIGHTS).
fn send_with_fd(stream: &UnixStream, data: &[u8], fd: i32) -> Result<(), String> {
    unsafe {
        let mut iov = libc::iovec {
            iov_base: data.as_ptr() as *mut libc::c_void,
            iov_len: data.len(),
        };
        let space = libc::CMSG_SPACE(std::mem::size_of::<i32>() as u32) as usize;
        let mut control = vec![0u8; space];
        let mut message: libc::msghdr = std::mem::zeroed();
        message.msg_iov = &mut iov;
        message.msg_iovlen = 1;
        message.msg_control = control.as_mut_ptr().cast();
        message.msg_controllen = space as _;
        let header = libc::CMSG_FIRSTHDR(&message);
        (*header).cmsg_level = libc::SOL_SOCKET;
        (*header).cmsg_type = libc::SCM_RIGHTS;
        (*header).cmsg_len = libc::CMSG_LEN(std::mem::size_of::<i32>() as u32) as _;
        std::ptr::write_unaligned(libc::CMSG_DATA(header).cast::<i32>(), fd);
        if libc::sendmsg(stream.as_raw_fd(), &message, 0) != data.len() as isize {
            return Err(std::io::Error::last_os_error().to_string());
        }
    }
    Ok(())
}

/// Fills `data` exactly, taking the file descriptor sent with it, if any.
fn recv_with_fd(stream: &UnixStream, data: &mut [u8]) -> Result<Option<OwnedFd>, String> {
    let mut fd = None;
    let mut filled = 0;
    while filled < data.len() {
        unsafe {
            let mut iov = libc::iovec {
                iov_base: data[filled..].as_mut_ptr().cast(),
                iov_len: data.len() - filled,
            };
            let space = libc::CMSG_SPACE(std::mem::size_of::<i32>() as u32) as usize;
            let mut control = vec![0u8; space];
            let mut message: libc::msghdr = std::mem::zeroed();
            message.msg_iov = &mut iov;
            message.msg_iovlen = 1;
            message.msg_control = control.as_mut_ptr().cast();
            message.msg_controllen = space as _;
            let read = libc::recvmsg(stream.as_raw_fd(), &mut message, 0);
            if read <= 0 {
                return Err(if read == 0 {
                    "the host closed the connection".into()
                } else {
                    std::io::Error::last_os_error().to_string()
                });
            }
            filled += read as usize;
            let header = libc::CMSG_FIRSTHDR(&message);
            if !header.is_null()
                && (*header).cmsg_level == libc::SOL_SOCKET
                && (*header).cmsg_type == libc::SCM_RIGHTS
            {
                let raw = std::ptr::read_unaligned(libc::CMSG_DATA(header).cast::<i32>());
                fd = Some(OwnedFd::from_raw_fd(raw));
            }
        }
    }
    Ok(fd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_round_trip_as_json_lines() {
        let request = Request::Spawn {
            protocol: PROTOCOL,
            id: "a1".into(),
            program: "/bin/zsh".into(),
            args: vec!["-l".into()],
            cwd: "/tmp".into(),
            env: vec![("TERM".into(), "xterm-256color".into())],
            rows: 30,
            cols: 100,
        };
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.starts_with("{\"op\":\"spawn\""));
        assert_eq!(serde_json::from_str::<Request>(&json).unwrap(), request);
    }

    #[test]
    fn a_descriptor_travels_with_its_bytes() {
        let (a, b) = UnixStream::pair().unwrap();
        let (pipe_read, mut pipe_write) = {
            let mut fds = [0; 2];
            assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0);
            unsafe {
                (
                    std::fs::File::from_raw_fd(fds[0]),
                    std::fs::File::from_raw_fd(fds[1]),
                )
            }
        };
        send_with_fd(&a, b"lyn!", pipe_read.as_raw_fd()).unwrap();
        let mut data = [0u8; 4];
        let fd = recv_with_fd(&b, &mut data).unwrap().unwrap();
        assert_eq!(&data, b"lyn!");
        pipe_write.write_all(b"ok").unwrap();
        drop(pipe_write);
        let mut received = String::new();
        std::fs::File::from(fd)
            .read_to_string(&mut received)
            .unwrap();
        assert_eq!(received, "ok");
    }
}
