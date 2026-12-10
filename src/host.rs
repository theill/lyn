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

/// Bumped when the conversation between Lyn and the host changes.
pub const PROTOCOL: u32 = 1;
/// How long a shell outlives a Lyn that doesn't come back for it.
pub const GRACE: Duration = Duration::from_secs(600);
/// How much of each shell's output the host keeps for replay.
const REPLAY: usize = 4 << 20;

/// The host's socket: in Lyn's support folder, or, where that path is longer than a
/// socket address allows (104 bytes on macOS), in the private temporary folder under
/// a name derived from the support folder, so separate homes never share a host.
pub fn socket_path() -> PathBuf {
    let dir = Settings::directory();
    let path = dir.join("host.sock");
    if path.as_os_str().len() < 100 {
        return path;
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in dir.as_os_str().as_encoded_bytes() {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    std::env::temp_dir().join(format!("lyn-host-{hash:016x}.sock"))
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
    /// Kept output, then live output; `kill` written to it ends the shell.
    pub stream: UnixStream,
    /// A duplicate of the PTY's master: write input to it, resize it, ask it for the
    /// foreground process group.
    pub master: OwnedFd,
    pub reply: Reply,
}

/// Starts a shell in the host.
pub fn spawn(request: Request) -> Result<Attached, String> {
    exchange(&request)
}

/// Reconnects to a shell the host is still keeping.
pub fn attach(id: &str) -> Result<Attached, String> {
    exchange(&Request::Attach {
        protocol: PROTOCOL,
        id: id.to_owned(),
    })
}

fn exchange(request: &Request) -> Result<Attached, String> {
    if std::env::var_os("LYN_NO_HOST").is_some() {
        return Err("the host is turned off (LYN_NO_HOST)".into());
    }
    let mut stream = connect()?;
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
}

struct Output {
    kept: VecDeque<u8>,
    client: Option<(u64, UnixStream)>,
    detached_since: Option<Instant>,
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
        let _ = writer.set_write_timeout(Some(Duration::from_secs(5)));
        // A newer window takes over from an older one still attached.
        if let Some((_, old)) = output.client.replace((number, writer)) {
            let _ = old.shutdown(std::net::Shutdown::Both);
        }
        output.detached_since = None;
    }
    // Lyn writes `kill` to end the shell; the connection closing just detaches.
    let mut command = String::new();
    loop {
        command.clear();
        match reader.read_line(&mut command) {
            Ok(0) | Err(_) => break,
            Ok(_) if command.trim() == "kill" => {
                shell.hang_up();
                shells.lock().remove(&id);
                break;
            }
            Ok(_) => {}
        }
    }
    let mut output = shell.output.lock();
    if output.client.as_ref().is_some_and(|(n, _)| *n == number) {
        output.client = None;
        output.detached_since = Some(Instant::now());
    }
    Ok(())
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
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    let mut output = reading.output.lock();
                    output.kept.extend(&buffer[..n]);
                    let excess = output.kept.len().saturating_sub(REPLAY);
                    output.kept.drain(..excess);
                    let failed = output
                        .client
                        .as_mut()
                        .is_some_and(|(_, client)| client.write_all(&buffer[..n]).is_err());
                    if failed {
                        output.client = None;
                        output.detached_since = Some(Instant::now());
                    }
                }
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
