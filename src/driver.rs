//! Scripted input, for checking Lyn without a person at the keyboard.
//!
//! Start Lyn with `LYN_DRIVE=<script>` and it plays the script against its own window:
//! one step per line, `#` starts a comment.
//!
//! ```text
//! wait 1500            # milliseconds
//! key cmd+d            # a shortcut: cmd, shift, alt (or opt), ctrl, plus one key
//! text echo hello      # typed into the focused pane
//! key return
//! shot /tmp/split.png  # the window as a PNG
//! quit
//! ```
//!
//! Keys go in at the very start of a frame, the same way a real key press does, so a
//! script exercises the same shortcuts, focus changes and animations a person would.

use eframe::egui::{self, Key, Modifiers};
use std::{
    collections::VecDeque,
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq)]
pub enum Step {
    Key(Key, Modifiers),
    Text(String),
    Wait(Duration),
    Shot(PathBuf),
    Quit,
}

pub struct Driver {
    steps: VecDeque<Step>,
    resume_at: Instant,
    /// A screenshot asked for, waiting for the window to send it back.
    shot: Option<PathBuf>,
}

impl Driver {
    /// The driver for `LYN_DRIVE`, if it is set and its script reads cleanly.
    pub fn from_env() -> Option<Self> {
        let path = std::env::var_os("LYN_DRIVE")?;
        let script = match std::fs::read_to_string(&path) {
            Ok(script) => script,
            Err(error) => {
                eprintln!("Lyn: can't read LYN_DRIVE script: {error}");
                return None;
            }
        };
        match parse(&script) {
            Ok(steps) => Some(Self {
                steps,
                resume_at: Instant::now(),
                shot: None,
            }),
            Err(error) => {
                eprintln!("Lyn: LYN_DRIVE script: {error}");
                None
            }
        }
    }

    /// Feeds the keys and text that are due into this frame's input.
    pub fn inject(&mut self, raw: &mut egui::RawInput) {
        while Instant::now() >= self.resume_at && self.shot.is_none() {
            match self.steps.front() {
                Some(Step::Key(key, modifiers)) => {
                    for pressed in [true, false] {
                        raw.events.push(egui::Event::Key {
                            key: *key,
                            physical_key: Some(*key),
                            pressed,
                            repeat: false,
                            modifiers: *modifiers,
                        });
                    }
                    raw.modifiers = *modifiers;
                }
                Some(Step::Text(text)) => raw.events.push(egui::Event::Text(text.clone())),
                Some(Step::Wait(wait)) => self.resume_at = Instant::now() + *wait,
                _ => return,
            }
            self.steps.pop_front();
            // One key or text a frame, so each lands like a separate key press.
            if !matches!(self.steps.front(), Some(Step::Wait(_))) {
                return;
            }
        }
    }

    /// Takes screenshots, quits, and keeps frames coming while the script runs.
    pub fn update(&mut self, ctx: &egui::Context) {
        if let Some(path) = &self.shot {
            let image = ctx.input(|i| {
                i.raw.events.iter().find_map(|event| match event {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = image {
                let pixels: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                let png = crate::png::encode(image.size[0], image.size[1], &pixels);
                match std::fs::write(path, png) {
                    Ok(()) => eprintln!("Lyn: saved {}", path.display()),
                    Err(error) => eprintln!("Lyn: can't save {}: {error}", path.display()),
                }
                self.shot = None;
            }
        } else if Instant::now() >= self.resume_at {
            match self.steps.front() {
                Some(Step::Shot(path)) => {
                    self.shot = Some(path.clone());
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                    self.steps.pop_front();
                }
                Some(Step::Quit) => {
                    self.steps.clear();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                _ => {}
            }
        }
        if !self.steps.is_empty() || self.shot.is_some() {
            ctx.request_repaint();
        }
    }
}

/// Reads a script into steps, naming the line of the first one it can't read.
pub fn parse(script: &str) -> Result<VecDeque<Step>, String> {
    let mut steps = VecDeque::new();
    for (number, line) in script.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        let step = match word {
            "key" => parse_key(rest).map(|(key, modifiers)| Step::Key(key, modifiers)),
            "text" => Some(Step::Text(rest.to_owned())),
            "wait" => rest
                .parse()
                .ok()
                .map(|ms| Step::Wait(Duration::from_millis(ms))),
            "shot" if !rest.is_empty() => Some(Step::Shot(PathBuf::from(rest))),
            "quit" => Some(Step::Quit),
            _ => None,
        };
        steps.push_back(step.ok_or_else(|| format!("line {}: can't read {line:?}", number + 1))?);
    }
    Ok(steps)
}

/// `cmd+shift+]` into the key and its modifiers.
fn parse_key(text: &str) -> Option<(Key, Modifiers)> {
    let mut modifiers = Modifiers::NONE;
    let mut key = None;
    for part in text.split('+').filter(|p| !p.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "cmd" | "command" => {
                modifiers.mac_cmd = true;
                modifiers.command = true;
            }
            "shift" => modifiers.shift = true,
            "alt" | "opt" | "option" => modifiers.alt = true,
            "ctrl" | "control" => modifiers.ctrl = true,
            name => key = Some(key_named(name)?),
        }
    }
    // A trailing "+" names the plus key itself.
    if text.ends_with("++") || text == "+" {
        key = Some(Key::Plus);
    }
    Some((key?, modifiers))
}

fn key_named(name: &str) -> Option<Key> {
    Some(match name {
        "left" => Key::ArrowLeft,
        "right" => Key::ArrowRight,
        "up" => Key::ArrowUp,
        "down" => Key::ArrowDown,
        "return" | "enter" => Key::Enter,
        "esc" | "escape" => Key::Escape,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "backspace" => Key::Backspace,
        "[" => Key::OpenBracket,
        "]" => Key::CloseBracket,
        "-" => Key::Minus,
        "=" => Key::Equals,
        "," => Key::Comma,
        _ => {
            let mut chars = name.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Key::from_name(&c.to_ascii_uppercase().to_string())?,
                _ => Key::from_name(name)?,
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_read_keys_text_waits_shots_and_quit() {
        let steps = parse(
            "# split, then move left\nwait 250\nkey cmd+d\nkey cmd+alt+left  # focus\ntext ls -la\nkey return\nshot /tmp/a.png\nquit\n",
        )
        .unwrap();
        let cmd = Modifiers {
            mac_cmd: true,
            command: true,
            ..Modifiers::NONE
        };
        assert_eq!(steps[0], Step::Wait(Duration::from_millis(250)));
        assert_eq!(steps[1], Step::Key(Key::D, cmd));
        assert_eq!(
            steps[2],
            Step::Key(Key::ArrowLeft, Modifiers { alt: true, ..cmd })
        );
        assert_eq!(steps[3], Step::Text("ls -la".into()));
        assert_eq!(steps[4], Step::Key(Key::Enter, Modifiers::NONE));
        assert_eq!(steps[5], Step::Shot("/tmp/a.png".into()));
        assert_eq!(steps[6], Step::Quit);
        assert_eq!(parse_key("cmd+shift+]").unwrap().0, Key::CloseBracket);
    }

    #[test]
    fn a_bad_line_is_named() {
        assert_eq!(
            parse("wait 10\nkey cmd+nope\n").unwrap_err(),
            "line 2: can't read \"key cmd+nope\""
        );
        assert!(parse("wait soon").is_err());
    }
}
