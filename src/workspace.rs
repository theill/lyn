use crate::{
    layout::{Layout, MAX_PANES},
    tab_style::TabStyle,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    pub version: u32,
    pub active: usize,
    pub tabs: Vec<SavedTab>,
    /// Windows beyond the first, each with its own tabs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub windows: Vec<SavedWindow>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedWindow {
    pub active: usize,
    pub tabs: Vec<SavedTab>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedTab {
    pub id: u64,
    pub style: TabStyle,
    pub active: usize,
    pub panes: Vec<SavedPane>,
    pub layout: Layout,
    /// The project workspace file this tab was opened from, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedPane {
    pub id: u64,
    pub cwd: String,
    /// The id `lyn-host` keeps this pane's shell under, to reattach to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

impl Workspace {
    fn validate(&self) -> Result<(), String> {
        let invalid =
            || lyn::i18n::t("Invalid workspace layout; the saved file has been kept.").to_owned();
        if self.version != 1 || self.tabs.len() > 256 || self.active >= self.tabs.len().max(1) {
            return Err(invalid());
        }
        let mut pane_ids = HashSet::new();
        let mut tab_ids = HashSet::new();
        for tab in &self.tabs {
            if tab.id == 0
                || tab.id > u64::MAX / 2
                || !tab_ids.insert(tab.id)
                || tab.panes.is_empty()
                || tab.panes.len() > MAX_PANES
                || tab.active >= tab.panes.len()
                || tab.style
                    != TabStyle::new(
                        tab.style.name.as_deref().unwrap_or_default(),
                        tab.style
                            .color
                            .and_then(|c| i32::try_from(c).ok())
                            .unwrap_or(-1),
                    )
            {
                return Err(invalid());
            }
            let mut leaves = HashSet::new();
            fn visit(layout: &Layout, ids: &mut HashSet<u64>, depth: usize) -> bool {
                if depth >= MAX_PANES {
                    return false;
                }
                match layout {
                    Layout::Pane(id) => ids.insert(*id),
                    Layout::Split {
                        ratio,
                        first,
                        second,
                        ..
                    } => {
                        ratio.is_finite()
                            && *ratio > 0.0
                            && *ratio < 1.0
                            && visit(first, ids, depth + 1)
                            && visit(second, ids, depth + 1)
                    }
                }
            }
            if !visit(&tab.layout, &mut leaves, 0) || leaves.len() != tab.panes.len() {
                return Err(invalid());
            }
            if let Some(origin) = &tab.origin
                && (!Path::new(origin).is_absolute()
                    || origin.contains('\0')
                    || origin.len() > 16384)
            {
                return Err(invalid());
            }
            for pane in &tab.panes {
                if pane.id == 0
                    || pane.id > u64::MAX / 2
                    || !pane_ids.insert(pane.id)
                    || !leaves.contains(&pane.id)
                    || !Path::new(&pane.cwd).is_absolute()
                    || pane.cwd.contains('\0')
                    || pane.cwd.len() > 16384
                {
                    return Err(invalid());
                }
            }
        }
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Option<Self>, String> {
        let file = match fs::File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("Could not read workspace: {e}")),
        };
        let mut bytes = Vec::new();
        file.take(1_048_577)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > 1_048_576 {
            return Err(
                lyn::i18n::t("Saved workspace is too large; the file has been kept.").into(),
            );
        }
        let workspace: Self = serde_json::from_slice(&bytes).map_err(|e| {
            format!("Could not restore workspace; the saved file has been kept: {e}")
        })?;
        workspace.validate()?;
        Ok(Some(workspace))
    }

    fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let parent = path.parent().ok_or("Workspace path has no parent")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        let result = (|| {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&temporary)?;
            file.write_all(&serde_json::to_vec_pretty(self)?)?;
            file.sync_all()?;
            fs::rename(&temporary, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result.map_err(|e| format!("Could not save workspace: {e}"))
    }
}

pub fn restored_directory(cwd: &str, home: &Path) -> PathBuf {
    let path = Path::new(cwd);
    if path.is_dir() {
        path.to_owned()
    } else {
        home.to_owned()
    }
}

enum WriteRequest {
    Save(Workspace),
    Flush(Sender<()>),
}

/// Coalesce changes on a worker so typing and divider dragging never wait for disk I/O.
pub struct Store {
    sender: Option<Sender<WriteRequest>>,
    worker: Option<JoinHandle<()>>,
    errors: Receiver<String>,
    last: Option<Workspace>,
}
impl Store {
    pub fn new(path: PathBuf, last: Option<Workspace>) -> Self {
        let (sender, receiver) = mpsc::channel();
        let (errors_tx, errors) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut pending: Option<Workspace> = None;
            loop {
                let message = if pending.is_some() {
                    receiver.recv_timeout(Duration::from_millis(300))
                } else {
                    receiver
                        .recv()
                        .map_err(|_| mpsc::RecvTimeoutError::Disconnected)
                };
                match message {
                    Ok(WriteRequest::Save(value)) => pending = Some(value),
                    other => {
                        if let Some(value) = pending.take()
                            && let Err(error) = value.save(&path)
                        {
                            let _ = errors_tx.send(error);
                        }
                        match other {
                            Ok(WriteRequest::Flush(done)) => {
                                let _ = done.send(());
                            }
                            Err(mpsc::RecvTimeoutError::Disconnected) => break,
                            _ => {}
                        }
                    }
                }
            }
        });
        Self {
            sender: Some(sender),
            worker: Some(worker),
            errors,
            last,
        }
    }
    pub fn observe(&mut self, workspace: Workspace) {
        if self.last.as_ref() != Some(&workspace) {
            if let Some(sender) = &self.sender {
                let _ = sender.send(WriteRequest::Save(workspace.clone()));
            }
            self.last = Some(workspace);
        }
    }
    pub fn error(&self) -> Option<String> {
        self.errors.try_iter().last()
    }
    pub fn flush(&self) {
        let (done, wait) = mpsc::channel();
        if let Some(sender) = &self.sender
            && sender.send(WriteRequest::Flush(done)).is_ok()
        {
            let _ = wait.recv();
        }
    }
}
impl Drop for Store {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Axis;
    fn sample() -> Workspace {
        Workspace {
            windows: Vec::new(),
            version: 1,
            active: 1,
            tabs: vec![
                SavedTab {
                    id: 1,
                    style: TabStyle::new("API", 1),
                    active: 1,
                    panes: vec![
                        SavedPane {
                            id: 1,
                            cwd: "/tmp/api".into(),
                            session: None,
                        },
                        SavedPane {
                            id: 2,
                            cwd: "/tmp/ui".into(),
                            session: None,
                        },
                    ],
                    layout: Layout::Split {
                        axis: Axis::Below,
                        ratio: 0.37,
                        first: Box::new(Layout::Pane(1)),
                        second: Box::new(Layout::Pane(2)),
                    },
                    origin: Some("/tmp/api/api.lyn-workspace".into()),
                },
                SavedTab {
                    id: 3,
                    style: TabStyle::default(),
                    active: 0,
                    panes: vec![SavedPane {
                        id: 3,
                        cwd: "/tmp/ø space".into(),
                        session: None,
                    }],
                    layout: Layout::Pane(3),
                    origin: None,
                },
            ],
        }
    }
    #[test]
    fn roundtrip_retains_directories_names_colors_focus_and_split_ratios() {
        let workspace = sample();
        workspace.validate().unwrap();
        let restored: Workspace =
            serde_json::from_str(&serde_json::to_string(&workspace).unwrap()).unwrap();
        assert_eq!(restored, workspace);
    }
    #[test]
    fn rejects_duplicate_missing_panes_invalid_focus_and_ratios() {
        let mut bad = sample();
        bad.tabs[0].panes[1].id = 1;
        assert!(bad.validate().is_err());
        let mut bad = sample();
        bad.tabs[0].layout = Layout::Pane(1);
        assert!(bad.validate().is_err());
        let mut bad = sample();
        bad.tabs[0].active = 2;
        assert!(bad.validate().is_err());
        let mut bad = sample();
        if let Layout::Split { ratio, .. } = &mut bad.tabs[0].layout {
            *ratio = f32::NAN;
        }
        assert!(bad.validate().is_err());
        let mut bad = sample();
        bad.version = 99;
        assert!(bad.validate().is_err());
    }
    #[test]
    fn worker_flushes_latest_state_and_keeps_corrupt_files() {
        let dir = std::env::temp_dir().join(format!("lyn-workspace-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("workspace.json");
        assert!(Workspace::load(&path).unwrap().is_none());
        let mut store = Store::new(path.clone(), None);
        store.observe(sample());
        let empty = Workspace {
            version: 1,
            active: 0,
            tabs: vec![],
            windows: Vec::new(),
        };
        store.observe(empty.clone());
        store.flush();
        assert_eq!(Workspace::load(&path).unwrap(), Some(empty));
        store.observe(sample());
        drop(store);
        assert_eq!(Workspace::load(&path).unwrap(), Some(sample()));
        fs::write(&path, b"broken").unwrap();
        assert!(Workspace::load(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"broken");
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn deleted_directory_uses_home() {
        assert_eq!(
            restored_directory("/nonexistent-lyn-directory", Path::new("/tmp")),
            PathBuf::from("/tmp")
        );
        assert_eq!(
            restored_directory("/", Path::new("/tmp")),
            PathBuf::from("/")
        );
    }
}
