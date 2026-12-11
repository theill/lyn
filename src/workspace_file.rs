//! Project workspace files (`familio.lyn-workspace`): tabs, their names and colors,
//! splits and folders, kept in a project folder. Double-clicking one opens its tabs in
//! Lyn; File › Save Workspace As… writes one. The format is TOML, so it can be edited by
//! hand, and folders are relative to the file, so it can be committed with the project.
use crate::{
    layout::{Axis, Layout},
    tab_style::{TAB_COLORS, TabStyle},
    workspace::Workspace,
};
use lyn::i18n::{t, tf};
use serde::Deserialize;
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

pub const EXTENSION: &str = "lyn-workspace";
const MAX_TABS: usize = 64;
use crate::layout::MAX_PANES;

/// A tab as the file describes it, before it has sessions and pane ids.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectTab {
    pub style: TabStyle,
    pub tree: Tree,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Tree {
    Pane(PathBuf),
    Split {
        axis: Axis,
        ratio: f32,
        first: Box<Tree>,
        second: Box<Tree>,
    },
}
impl Tree {
    /// The folders in layout order, and the same layout with pane ids from `next`.
    pub fn assign(&self, next: &mut u64) -> (Layout, Vec<(u64, PathBuf)>) {
        let mut folders = Vec::new();
        let layout = self.assign_into(next, &mut folders);
        (layout, folders)
    }
    fn assign_into(&self, next: &mut u64, folders: &mut Vec<(u64, PathBuf)>) -> Layout {
        match self {
            Self::Pane(folder) => {
                let id = *next;
                *next += 1;
                folders.push((id, folder.clone()));
                Layout::Pane(id)
            }
            Self::Split {
                axis,
                ratio,
                first,
                second,
            } => Layout::Split {
                axis: *axis,
                ratio: *ratio,
                first: Box::new(first.assign_into(next, folders)),
                second: Box::new(second.assign_into(next, folders)),
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileSpec {
    #[serde(default)]
    tab: Vec<TabSpec>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TabSpec {
    name: Option<String>,
    color: Option<String>,
    folder: Option<String>,
    split: Option<String>,
    ratio: Option<f32>,
    panes: Option<Vec<PaneSpec>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PaneSpec {
    folder: Option<String>,
    split: Option<String>,
    ratio: Option<f32>,
    panes: Option<Vec<PaneSpec>>,
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/".into()))
}

pub fn read(path: &Path) -> Result<Vec<ProjectTab>, String> {
    let name = file_name(path);
    let file = fs::File::open(path).map_err(|e| {
        tf(
            "Could not open {name}: {error}",
            &[("name", &name), ("error", &e.to_string())],
        )
    })?;
    let mut text = String::new();
    file.take(1_048_577)
        .read_to_string(&mut text)
        .map_err(|e| {
            tf(
                "Could not read {name}: {error}",
                &[("name", &name), ("error", &e.to_string())],
            )
        })?;
    if text.len() > 1_048_576 {
        return Err(tf(
            "{name} is too large to be a Lyn workspace.",
            &[("name", &name)],
        ));
    }
    let base = path.parent().unwrap_or(Path::new("/"));
    parse(&text, base, &home()).map_err(|e| format!("{name}: {e}"))
}

pub fn parse(text: &str, base: &Path, home: &Path) -> Result<Vec<ProjectTab>, String> {
    let spec: FileSpec = toml::from_str(text).map_err(|e| e.message().to_owned())?;
    if spec.tab.is_empty() {
        return Err(t("there are no tabs. Add one with a [[tab]] section.").into());
    }
    if spec.tab.len() > MAX_TABS {
        return Err(tf(
            "more than {count} tabs.",
            &[("count", &MAX_TABS.to_string())],
        ));
    }
    spec.tab
        .into_iter()
        .enumerate()
        .map(|(i, tab)| {
            let number = i + 1;
            let color = match tab.color.as_deref().map(str::trim) {
                None | Some("") => -1,
                Some(color) => TAB_COLORS
                    .iter()
                    .position(|(name, _)| name.eq_ignore_ascii_case(color))
                    .map(|i| i as i32)
                    .ok_or_else(|| {
                        let names: Vec<_> = TAB_COLORS.iter().map(|(n, _)| *n).collect();
                        tf(
                            "tab {number} has the color {color}. Lyn's colors are {colors}.",
                            &[
                                ("number", &number.to_string()),
                                ("color", &format!("{color:?}")),
                                ("colors", &names.join(", ")),
                            ],
                        )
                    })?,
            };
            let node = PaneSpec {
                folder: tab.folder,
                split: tab.split,
                ratio: tab.ratio,
                panes: tab.panes,
            };
            let mut count = 0;
            let tree = convert(node, base, home, &mut count).map_err(|e| {
                tf(
                    "tab {number}: {error}",
                    &[("number", &number.to_string()), ("error", &e)],
                )
            })?;
            if count > MAX_PANES {
                return Err(tf(
                    "tab {number} has {count} panes; a tab holds up to {max}.",
                    &[
                        ("number", &number.to_string()),
                        ("count", &count.to_string()),
                        ("max", &MAX_PANES.to_string()),
                    ],
                ));
            }
            Ok(ProjectTab {
                style: TabStyle::new(tab.name.as_deref().unwrap_or_default(), color),
                tree,
            })
        })
        .collect()
}

fn convert(node: PaneSpec, base: &Path, home: &Path, count: &mut usize) -> Result<Tree, String> {
    let Some(split) = node.split else {
        if node.panes.is_some() || node.ratio.is_some() {
            return Err(t("panes and ratio go with split = \"right\" or \"below\".").into());
        }
        *count += 1;
        if *count > MAX_PANES {
            return Err(tf(
                "a tab holds up to {max} panes.",
                &[("max", &MAX_PANES.to_string())],
            ));
        }
        return Ok(Tree::Pane(resolve(
            node.folder.as_deref().unwrap_or("."),
            base,
            home,
        )?));
    };
    if node.folder.is_some() {
        return Err(t("a split has no folder of its own; give each of its panes one.").into());
    }
    let axis = match split.trim().to_ascii_lowercase().as_str() {
        "right" => Axis::Right,
        "below" => Axis::Below,
        other => {
            return Err(tf(
                "split is {value}; use \"right\" or \"below\".",
                &[("value", &format!("{other:?}"))],
            ));
        }
    };
    let ratio = node.ratio.unwrap_or(0.5);
    if !(ratio.is_finite() && ratio > 0.0 && ratio < 1.0) {
        return Err(tf(
            "ratio is {ratio}; use a number between 0 and 1.",
            &[("ratio", &ratio.to_string())],
        ));
    }
    let panes = node.panes.unwrap_or_default();
    let Ok([first, second]) = <[PaneSpec; 2]>::try_from(panes) else {
        return Err(t("a split has exactly two panes: panes = [{ … }, { … }].").into());
    };
    Ok(Tree::Split {
        axis,
        ratio,
        first: Box::new(convert(first, base, home, count)?),
        second: Box::new(convert(second, base, home, count)?),
    })
}

/// `~/…`, an absolute folder, or one relative to the workspace file.
fn resolve(folder: &str, base: &Path, home: &Path) -> Result<PathBuf, String> {
    if folder.contains('\0') || folder.len() > 4096 {
        return Err(t("a folder name is not valid.").into());
    }
    let path = if folder == "~" {
        home.to_owned()
    } else if let Some(rest) = folder.strip_prefix("~/") {
        home.join(rest)
    } else {
        base.join(folder)
    };
    Ok(normalize(&path))
}

/// Removes `.` and folds `..` without touching the disk, so a missing folder still has a
/// readable name in the message about it.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if out.parent().is_some() {
                    out.pop();
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// The folder as the file writes it: relative to the file when inside its folder, else
/// under `~`, else absolute. Symlinked paths (~/code → /Volumes/…) are compared both ways.
fn folder_name(cwd: &Path, base: &Path, home: &Path) -> String {
    let variants = |p: &Path| {
        let mut v = vec![p.to_owned()];
        if let Ok(real) = fs::canonicalize(p)
            && real != p
        {
            v.push(real);
        }
        v
    };
    let cwds = variants(cwd);
    for base in variants(base) {
        for cwd in &cwds {
            if let Ok(rest) = cwd.strip_prefix(&base) {
                return if rest.as_os_str().is_empty() {
                    ".".into()
                } else {
                    rest.to_string_lossy().into_owned()
                };
            }
        }
    }
    for home in variants(home) {
        for cwd in &cwds {
            if let Ok(rest) = cwd.strip_prefix(&home) {
                return if rest.as_os_str().is_empty() {
                    "~".into()
                } else {
                    format!("~/{}", rest.to_string_lossy())
                };
            }
        }
    }
    cwd.to_string_lossy().into_owned()
}

fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn ratio(value: f32) -> Option<String> {
    if (value - 0.5).abs() < 0.005 {
        return None;
    }
    let text = format!("{value:.3}");
    Some(text.trim_end_matches('0').trim_end_matches('.').to_owned())
}

/// The pane fields of one node, `key = value` pairs without braces.
fn node_fields(layout: &Layout, folders: &dyn Fn(u64) -> String) -> Vec<String> {
    match layout {
        Layout::Pane(id) => vec![format!("folder = {}", quote(&folders(*id)))],
        Layout::Split {
            axis,
            ratio: value,
            first,
            second,
        } => {
            let mut fields = vec![format!(
                "split = {}",
                quote(match axis {
                    Axis::Right => "right",
                    Axis::Below => "below",
                })
            )];
            if let Some(value) = ratio(*value) {
                fields.push(format!("ratio = {value}"));
            }
            let inline = |l: &Layout| format!("{{ {} }}", node_fields(l, folders).join(", "));
            fields.push(format!("panes = [{}, {}]", inline(first), inline(second)));
            fields
        }
    }
}

/// The window's tabs as a workspace file kept in `base`.
pub fn render(workspace: &Workspace, base: &Path, home: &Path) -> String {
    let names: Vec<_> = TAB_COLORS.iter().map(|(n, _)| *n).collect();
    let mut out = format!(
        "# A Lyn workspace. Double-click this file to open its tabs in Lyn.\n\
         # Folders are relative to this file. Tab colors: {}.\n",
        names.join(", ")
    );
    for tab in &workspace.tabs {
        out.push_str("\n[[tab]]\n");
        if let Some(name) = &tab.style.name {
            out.push_str(&format!("name = {}\n", quote(name)));
        }
        if let Some((color, _)) = tab.style.color.and_then(|i| TAB_COLORS.get(i)) {
            out.push_str(&format!("color = {}\n", quote(color)));
        }
        let folders = |id: u64| {
            tab.panes
                .iter()
                .find(|p| p.id == id)
                .map(|p| folder_name(Path::new(&p.cwd), base, home))
                .unwrap_or_else(|| ".".into())
        };
        for field in node_fields(&tab.layout, &folders) {
            out.push_str(&field);
            out.push('\n');
        }
    }
    out
}

pub fn write(path: &Path, workspace: &Workspace) -> Result<(), String> {
    let name = file_name(path);
    let base = path.parent().ok_or("The workspace file needs a folder")?;
    let text = render(workspace, base, &home());
    let temporary = path.with_extension(format!("{EXTENSION}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map_err(|e| {
        tf(
            "Could not save {name}: {error}",
            &[("name", &name), ("error", &e.to_string())],
        )
    })
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

/// The same file however it was reached, so reopening it finds its tabs.
pub fn identity(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| normalize(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::{SavedPane, SavedTab};

    const SAMPLE: &str = r#"
        [[tab]]
        name = "API"
        color = "sky"
        folder = "api"

        [[tab]]
        split = "right"
        ratio = 0.6
        panes = [{ folder = "." }, { split = "below", panes = [{ folder = "~/notes" }, { folder = "/tmp/../var" }] }]

        [[tab]]
    "#;

    #[test]
    fn parses_names_colors_splits_and_folders() {
        let tabs = parse(SAMPLE, Path::new("/p/familio"), Path::new("/Users/me")).unwrap();
        assert_eq!(tabs.len(), 3);
        assert_eq!(tabs[0].style, TabStyle::new("API", 0));
        assert_eq!(tabs[0].tree, Tree::Pane("/p/familio/api".into()));
        assert_eq!(
            tabs[1].tree,
            Tree::Split {
                axis: Axis::Right,
                ratio: 0.6,
                first: Box::new(Tree::Pane("/p/familio".into())),
                second: Box::new(Tree::Split {
                    axis: Axis::Below,
                    ratio: 0.5,
                    first: Box::new(Tree::Pane("/Users/me/notes".into())),
                    second: Box::new(Tree::Pane("/var".into())),
                }),
            }
        );
        assert_eq!(tabs[2].tree, Tree::Pane("/p/familio".into()));
        let mut next = 10;
        let (layout, folders) = tabs[1].tree.assign(&mut next);
        assert_eq!(next, 13);
        assert_eq!(
            folders.iter().map(|f| f.0).collect::<Vec<_>>(),
            [10, 11, 12]
        );
        assert!(matches!(layout, Layout::Split { .. }));
    }

    #[test]
    fn explains_mistakes() {
        let base = Path::new("/p");
        let home = Path::new("/h");
        let error = |text: &str| parse(text, base, home).unwrap_err();
        assert!(error("").contains("no tabs"));
        assert!(error("[[tab]]\ncolor = \"Teal\"").contains("Sky"));
        assert!(error("[[tab]]\nsplit = \"left\"\npanes = [{}, {}]").contains("below"));
        assert!(error("[[tab]]\nsplit = \"right\"\npanes = [{}]").contains("exactly two"));
        assert!(
            error("[[tab]]\nsplit = \"right\"\nratio = 1.5\npanes = [{}, {}]").contains("ratio")
        );
        assert!(
            error("[[tab]]\nfolder = \"a\"\nsplit = \"right\"\npanes = [{}, {}]")
                .contains("no folder")
        );
        assert!(error("[[tab]]\nfoldr = \"a\"").contains("foldr"));
        // One pane more than a tab holds, as a chain of splits.
        let mut chain = String::from("{}");
        for _ in 0..MAX_PANES {
            chain = format!("{{ split = \"right\", panes = [{{}}, {chain}] }}");
        }
        let too_many = format!(
            "[[tab]]\nsplit = \"right\"\npanes = {}",
            &chain[chain.find('[').unwrap()..chain.len() - 2]
        );
        assert!(error(&too_many).contains("up to 32"));
    }

    #[test]
    fn written_files_read_back_with_relative_folders() {
        let base = std::env::temp_dir().join(format!("lyn-project-{}", std::process::id()));
        fs::create_dir_all(base.join("api")).unwrap();
        let base = fs::canonicalize(&base).unwrap();
        let cwd = |p: &Path| p.to_string_lossy().into_owned();
        let workspace = Workspace {
            windows: Vec::new(),
            version: 1,
            active: 0,
            tabs: vec![
                SavedTab {
                    id: 1,
                    style: TabStyle::new("Say \"hi\"", 3),
                    active: 0,
                    panes: vec![SavedPane {
                        id: 1,
                        cwd: cwd(&base.join("api")),
                        session: None,
                    }],
                    layout: Layout::Pane(1),
                    origin: None,
                },
                SavedTab {
                    id: 2,
                    style: TabStyle::default(),
                    active: 1,
                    panes: vec![
                        SavedPane {
                            id: 2,
                            cwd: cwd(&base),
                            session: None,
                        },
                        SavedPane {
                            id: 3,
                            cwd: "/usr/bin".into(),
                            session: None,
                        },
                    ],
                    layout: Layout::Split {
                        axis: Axis::Below,
                        ratio: 0.37,
                        first: Box::new(Layout::Pane(2)),
                        second: Box::new(Layout::Pane(3)),
                    },
                    origin: None,
                },
            ],
        };
        let path = base.join(format!("test.{EXTENSION}"));
        write(&path, &workspace).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("folder = \"api\""), "{text}");
        assert!(text.contains("ratio = 0.37"), "{text}");
        assert!(text.contains("color = \"Rose\""), "{text}");
        let tabs = read(&path).unwrap();
        assert_eq!(tabs[0].style, TabStyle::new("Say \"hi\"", 3));
        assert_eq!(tabs[0].tree, Tree::Pane(base.join("api")));
        assert_eq!(
            tabs[1].tree,
            Tree::Split {
                axis: Axis::Below,
                ratio: 0.37,
                first: Box::new(Tree::Pane(base.clone())),
                second: Box::new(Tree::Pane("/usr/bin".into())),
            }
        );
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn folders_outside_the_project_use_home_or_absolute_paths() {
        let home = Path::new("/nonexistent-home");
        let base = Path::new("/nonexistent-home/code/familio");
        assert_eq!(folder_name(base, base, home), ".");
        assert_eq!(folder_name(&base.join("web"), base, home), "web");
        assert_eq!(
            folder_name(Path::new("/nonexistent-home/notes"), base, home),
            "~/notes"
        );
        assert_eq!(folder_name(home, base, home), "~");
        assert_eq!(folder_name(Path::new("/opt"), base, home), "/opt");
    }
}
