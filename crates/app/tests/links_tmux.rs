//! Issue 11 against a real multiplexer: tmux in WSL, behind a real pseudo console, draws a long
//! OSC 8 link in a pane of a split window, its rows placed one by one, and the row that begins
//! as an address of another host is asked about as any other (v0.7.2 warned of it: "This link
//! shows "https://sdk.example.org/authcod" but opens ..", seen with this test on 2026-12-16).
//! Run by hand, since it needs WSL with tmux and takes seconds:
//!
//!     scripts/cargo.sh test -p oneterm-app --test links_tmux -- --ignored --nocapture
//!
//! Skipped where there is no WSL or no tmux in it.

#![cfg(windows)]

use std::rc::Rc;
use std::time::{Duration, Instant};

use oneterm::{Launch, NewSession, OneTerm, Shell, keymap, local_shell};
use quadra::{Mods, MouseButton, Point, Role, Settings, provide};
use quadra_shell::FakeShell;
use quadra_testing::Harness;
use quadra_tree::PointerInput;

/// The left pane's columns (`support/tmux-link.sh`).
const PANE: usize = 31;
/// The columns of the terminal in this harness.
const GRID: usize = 102;

#[test]
#[ignore = "needs WSL with tmux"]
fn a_link_tmux_drew_over_the_rows_of_a_pane_is_asked_about_on_any_row() {
    let has = std::process::Command::new("wsl.exe").args(["-e", "sh", "-c", "command -v tmux"]).output();
    if !has.is_ok_and(|it| it.status.success()) {
        return eprintln!("no WSL with tmux here: skipped");
    }
    let mut h = Harness::new();
    h.size = quadra::Size::new(1200.0, 700.0);
    h.tree.set_keymap(Rc::new(keymap()));
    let shell = FakeShell::new();
    let given = shell.clone();
    // The script's folder is where WSL starts, so its name alone finds it.
    let dir = std::path::absolute("tests/support").unwrap();
    let sessions: NewSession = Rc::new(move |launch: Launch| {
        // ponytail: the grid of this harness, which is not known before the view has sized it.
        let args = ["-e", "sh", "tmux-link.sh", &(GRID - PANE - 1).to_string()].map(String::from).to_vec();
        let shell = Shell { name: "tmux", program: "wsl.exe".into(), args };
        local_shell(Launch { shell: Some(shell), cwd: Some(dir.clone()), integration: false, ..launch })
    });
    h.mount(move || {
        given.provide();
        provide(Settings::memory());
        OneTerm::new(sessions).view()
    });
    h.settle();
    let said = h.semantics();
    let size = said.lines().find_map(|it| it.trim().strip_prefix("Text \"")?.split_once(" \u{D7} "));
    assert_eq!(size.map(|it| it.0), Some(GRID.to_string().as_str()), "the grid this test was written for");
    // The first cell, from the cursor before anything is drawn.
    let caret = h.tree.text_caret().expect("the terminal has the focus");
    let cell = |row: f32, col: f32| Point::new(caret.x + caret.width * col, caret.y + caret.height * row);
    // The link begins on the pane's fourth row; its fourth row begins `https://sdk.example.org/`.
    let press = |h: &mut Harness, row: f32| {
        for input in [PointerInput::Move, PointerInput::Down, PointerInput::Up] {
            h.tree.pointer(input, MouseButton::Left, cell(row + 0.5, 5.5), Mods::CTRL, h.now());
        }
        h.settle();
    };
    // tmux takes its time to start, and to draw the window once it is split.
    let end = Instant::now() + Duration::from_secs(40);
    while !h.semantics().contains("Enter authorization code") {
        assert!(Instant::now() < end, "tmux drew nothing: {}", h.semantics());
        std::thread::sleep(Duration::from_millis(300));
        h.settle();
    }
    std::thread::sleep(Duration::from_millis(1500));
    h.settle();
    assert!(h.semantics().contains("\\nhttps://sdk.example.org/authcod\u{2502}"), "{}", h.semantics());
    press(&mut h, 6.0);
    let to = "https://accounts.example.com/o/oauth2/auth?response_type=code&client_id=1234567&redirect_uri=https://sdk.example.org/authcode.html&scope=openid+email&state=abcdef&access_type=offline";
    assert!(h.has_text("Open link?") && h.has_text(to), "the question, with the target in full");
    h.get_by_role(Role::Button, "Cancel").click();
    h.settle();
    // Its first row too, and its last.
    for row in [3.0, 8.0] {
        press(&mut h, row);
        assert!(h.has_text("Open link?") && h.has_text(to), "row {row}: {}", h.semantics());
        h.get_by_role(Role::Button, "Cancel").click();
        h.settle();
    }
}
