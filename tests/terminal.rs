use alacritty_terminal::{
    Term,
    event::VoidListener,
    grid::Dimensions,
    index::{Column, Line, Point},
    term::{TermMode, cell::Flags},
    vte::ansi,
};
use lyn::{
    session::{Session, Size},
    settings::Settings,
};
use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};
fn term() -> Term<VoidListener> {
    Term::new(
        Default::default(),
        &Size {
            columns: 80,
            rows: 24,
        },
        VoidListener,
    )
}
fn feed(t: &mut Term<VoidListener>, bytes: &[u8]) {
    let mut p: ansi::Processor = ansi::Processor::new();
    p.advance(t, bytes);
}
#[test]
fn ansi_truecolor_cursor_and_erase() {
    let mut t = term();
    feed(&mut t, b"hello\r\x1b[2C\x1b[38;2;10;20;30mX");
    let c = &t.grid()[Point::new(Line(0), Column(2))];
    assert_eq!(c.c, 'X');
    assert_eq!(
        c.fg,
        ansi::Color::Spec(ansi::Rgb {
            r: 10,
            g: 20,
            b: 30
        })
    );
    feed(&mut t, b"\x1b[2J\x1b[H");
    assert_eq!(t.grid()[Point::new(Line(0), Column(0))].c, ' ');
}
#[test]
fn alternate_screen_restores_primary() {
    let mut t = term();
    feed(&mut t, b"primary\x1b[?1049h\x1b[Heditor");
    assert!(t.mode().contains(TermMode::ALT_SCREEN));
    feed(&mut t, b"\x1b[?1049l");
    assert!(!t.mode().contains(TermMode::ALT_SCREEN));
    assert_eq!(t.grid()[Point::new(Line(0), Column(0))].c, 'p');
}
#[test]
fn unicode_split_reads_and_wide_cells() {
    let mut t = term();
    let mut p: ansi::Processor = ansi::Processor::new();
    for byte in "blåbær 界 e\u{301}".as_bytes() {
        p.advance(&mut t, &[*byte]);
    }
    assert_eq!(t.grid()[Point::new(Line(0), Column(2))].c, 'å');
    assert!(
        t.grid()[Point::new(Line(0), Column(7))]
            .flags
            .contains(Flags::WIDE_CHAR)
    );
    assert!(
        t.grid()[Point::new(Line(0), Column(8))]
            .flags
            .contains(Flags::WIDE_CHAR_SPACER)
    );
    assert_eq!(
        t.grid()[Point::new(Line(0), Column(10))].zerowidth(),
        Some(&['\u{301}'][..])
    );
}
#[test]
fn scrollback_is_bounded_and_resize_reflows() {
    let mut t = Term::new(
        alacritty_terminal::term::Config {
            scrolling_history: 100,
            ..Default::default()
        },
        &Size {
            columns: 80,
            rows: 24,
        },
        VoidListener,
    );
    feed(&mut t, &b"line\r\n".repeat(10_000));
    assert_eq!(t.history_size(), 100);
    t.resize(Size {
        columns: 40,
        rows: 12,
    });
    assert_eq!(t.columns(), 40);
    assert_eq!(t.screen_lines(), 12);
}
fn screen(s: &Session) -> String {
    let t = s.terminal.lock();
    t.grid().display_iter().map(|c| c.cell.c).collect()
}
fn wait_for(s: &Session, needle: &str) {
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if screen(s).contains(needle) {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("PTY did not produce {needle:?}; screen: {}", screen(s));
}
#[test]
fn real_pty_executes_resizes_interrupts_and_exits() {
    let settings = Settings {
        shell: "/bin/sh".into(),
        ..Default::default()
    };
    let mut s = Session::spawn(&settings, Path::new("/tmp"), Default::default()).unwrap();
    s.resize(Size {
        columns: 93,
        rows: 31,
    })
    .unwrap();
    s.write(b"printf '\\120\\124\\131_OK'; stty size\r".to_vec())
        .unwrap();
    wait_for(&s, "PTY_OK31 93");
    s.write(b"sleep 30\r".to_vec()).unwrap();
    thread::sleep(Duration::from_millis(100));
    s.write(vec![3]).unwrap();
    s.write(b"printf '\\111\\116\\124ERRUPTED'\r".to_vec())
        .unwrap();
    wait_for(&s, "INTERRUPTED");
    s.write(b"exit\r".to_vec()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while !s.has_exited() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert!(s.has_exited());
}

#[test]
fn unfinished_synchronized_output_flushes_without_more_bytes() {
    let settings = Settings {
        shell: "/bin/sh".into(),
        ..Default::default()
    };
    let s = Session::spawn(&settings, Path::new("/tmp"), Default::default()).unwrap();
    s.write(b"printf '\\033[?2026h\\123\\131\\116\\103_FLUSHED'; sleep 3\r".to_vec())
        .unwrap();
    wait_for(&s, "SYNC_FLUSHED");
}

#[test]
fn tab_and_arrows_do_not_enter_gui_focus_navigation() {
    use eframe::egui::{Event, Key, Modifiers};
    let mut events = vec![
        Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
        Event::Key {
            key: Key::T,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::MAC_CMD,
        },
    ];
    let captured = lyn::input::capture_terminal_events(&mut events);
    assert_eq!(captured.len(), 1);
    assert_eq!(events.len(), 1);
    assert!(matches!(captured[0], Event::Key { key: Key::Tab, .. }));
    assert!(matches!(events[0], Event::Key { key: Key::T, .. }));
}

#[test]
fn pixel_size_queries_report_the_real_cell_size() {
    use lyn::session::CellPixels;
    let settings = Settings {
        shell: "/bin/bash".into(),
        ..Default::default()
    };
    let mut s = Session::spawn(&settings, Path::new("/tmp"), Default::default()).unwrap();
    s.resize_with_cell(
        Size {
            columns: 93,
            rows: 31,
        },
        CellPixels {
            width: 17,
            height: 42,
        },
    )
    .unwrap();
    // CSI 14 t asks for the text area in pixels; the reply arrives as input.
    s.write(
        b"stty -echo; printf '\\033[14t'; IFS= read -r -s -d t r; printf 'PX%sEND\\n' \"${r#*[}\"\r"
            .to_vec(),
    )
    .unwrap();
    wait_for(&s, &format!("PX4;{};{}END", 31 * 42, 93 * 17));
}

#[test]
fn the_bell_reaches_the_ui() {
    let settings = Settings {
        shell: "/bin/sh".into(),
        ..Default::default()
    };
    let s = Session::spawn_script(
        &settings,
        Path::new("/tmp"),
        Default::default(),
        "printf '\\a'; sleep 3",
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(8);
    while !s.metadata.lock().bell {
        assert!(
            Instant::now() < deadline,
            "BEL never reached the session metadata"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_burst_of_output_arrives_whole_and_in_order() {
    let settings = Settings {
        shell: "/bin/bash".into(),
        ..Default::default()
    };
    let s = Session::spawn(&settings, Path::new("/tmp"), Default::default()).unwrap();
    // 30,000 short lines, read in paced bursts while the program keeps printing.
    s.write(
        b"i=0; while [ $i -lt 30000 ]; do echo \"row $i.\"; i=$((i+1)); done; echo BURST-$((1+1))-END\r"
            .to_vec(),
    )
    .unwrap();
    // The command line echoes too: wait for what only its output holds.
    wait_for(&s, "BURST-2-END");
    let term = s.terminal.lock();
    let mut rows = Vec::new();
    for line in (-(term.history_size() as i32)..term.screen_lines() as i32).map(Line) {
        let text: String = (0..term.columns())
            .map(|column| term.grid()[Point::new(line, Column(column))].c)
            .collect();
        if let Some(row) = text.trim().strip_prefix("row ") {
            rows.push(row.trim_end_matches('.').parse::<u32>().unwrap());
        }
    }
    // Scrollback keeps the newest 20,000 lines: every one of them, in order.
    assert!(rows.len() > 19_000, "{} rows kept", rows.len());
    assert_eq!(*rows.last().unwrap(), 29_999);
    assert!(rows.windows(2).all(|pair| pair[1] == pair[0] + 1));
}

#[test]
fn a_long_sequence_started_at_the_prompt_is_not_cut_short() {
    let settings = Settings {
        shell: "/bin/bash".into(),
        ..Default::default()
    };
    let s = Session::spawn(&settings, Path::new("/tmp"), Default::default()).unwrap();
    // The prompt mark and the start of an inline image arrive in the same read; the
    // image's 6,000 bytes of data then follow over several more.
    s.write(
        b"stty -echo; data=$(head -c 4500 /dev/zero | base64 | tr -d '\\n'); printf '\\033]133;D;0\\007\\033]133;A\\007\\033]1337;File=inline=1:%s\\007IMAGE-%s-END\\n' \"$data\" $((1+1))\r"
            .to_vec(),
    )
    .unwrap();
    wait_for(&s, "IMAGE-2-END");
    assert!(
        !screen(&s).contains("AAAAAAAA"),
        "image data spilled on screen: {}",
        screen(&s)
    );
}
