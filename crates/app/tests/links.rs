//! Links in a space (specs/oneterm, "Spaces"), the shell faked: a link Ctrl+clicked is asked
//! about and opens on Open (at once with the setting off, an http one asked about still), one
//! whose text names another address is warned of in a dialog of its own, a `javascript:` one
//! is refused with a card; the menu of the other button opens and copies a link. And the card
//! of a crash, whose Show report reveals the report through the same shell.

use std::rc::Rc;
use std::time::Instant;

use oneterm::{NewSession, OneTerm, keymap};
use quadra::{Key, Mods, MouseButton, Point, Role, Settings, provide};
use quadra_shell::FakeShell;
use quadra_term::{Session, echo};
use quadra_testing::Harness;
use quadra_tree::PointerInput;

struct App {
    h: Harness,
    s: Session,
    shell: Rc<FakeShell>,
    settings: Rc<Settings>,
}

fn app() -> App {
    let mut h = Harness::new();
    h.size = quadra::Size::new(1200.0, 700.0);
    h.tree.set_keymap(Rc::new(keymap()));
    let (slot, shell, settings) =
        (Rc::new(std::cell::RefCell::new(None)), FakeShell::new(), Settings::memory());
    let (kept, given, set) = (slot.clone(), shell.clone(), settings.clone());
    let sessions: NewSession = Rc::new(move |_| {
        let s = echo();
        *kept.borrow_mut() = Some(s.clone());
        s
    });
    h.mount(move || {
        given.provide();
        provide(set.clone());
        OneTerm::new(sessions).view()
    });
    h.settle();
    let s = slot.borrow_mut().take().unwrap();
    App { h, s, shell, settings }
}

/// An OSC 8 link to `to` that shows `words`.
fn link(to: &str, words: &str) -> String {
    format!("\x1b]8;id=1;{to}\x1b\\{words}\x1b]8;;\x1b\\")
}

impl App {
    /// Writes `bytes` on a line of its own and presses `button` on the cell two left of where
    /// the cursor then is: inside what was written.
    fn press_on(&mut self, bytes: &[u8], button: MouseButton, mods: Mods) {
        self.s.feeder().feed(b"\r\n", Instant::now());
        self.s.feeder().feed(bytes, Instant::now());
        self.h.settle();
        self.press(0.0, button, mods);
    }

    /// Presses `button` two cells left of the cursor, `up` rows over its row.
    fn press(&mut self, up: f32, button: MouseButton, mods: Mods) {
        let caret = self.h.tree.text_caret().expect("the terminal has the focus");
        let at = Point::new(caret.x - caret.width * 1.5, caret.y + caret.height * (0.5 - up));
        for input in [PointerInput::Move, PointerInput::Down, PointerInput::Up] {
            self.h.tree.pointer(input, button, at, mods, self.h.now());
        }
        self.h.settle();
    }

    fn ctrl_click(&mut self, bytes: &[u8]) {
        self.press_on(bytes, MouseButton::Left, Mods::CTRL);
    }

    fn opened(&self) -> Vec<String> {
        self.shell.asked().into_iter().filter(|it| it.starts_with("open: ")).collect()
    }

    /// The dialog that shows, by its title, says `words`; its `button` is pressed.
    fn answer(&mut self, title: &str, words: &str, button: &str) {
        assert!(self.h.has_text(title) && self.h.has_text(words), "{title}: {words}: {}", self.h.semantics());
        self.h.get_by_role(Role::Button, button).click();
        self.h.settle();
        assert!(!self.h.has_text(title), "answered, it is gone");
    }

    /// The warning shows, with the words the link had and its target; its `button` is pressed.
    fn warned(&mut self, shown: &str, to: &str, button: &str) {
        assert!(self.h.has_text("This link shows") && self.h.has_text(shown), "{}", self.h.semantics());
        self.answer("Link does not match its text", to, button);
    }

    /// The terminal's columns, as the status bar says them (`77 \u{D7} 33`).
    fn cols(&self) -> usize {
        let said = self.h.semantics();
        let size = said.lines().find_map(|it| it.trim().strip_prefix("Text \"")?.split_once(" \u{D7} "));
        size.expect("the status bar says the size").0.parse().expect("columns")
    }

    fn set(&mut self, key: &str, on: bool) {
        self.settings.value(key, true).set(on);
        self.h.settle();
    }
}

#[test]
fn a_link_is_asked_about_unless_the_setting_is_off_and_javascript_is_refused() {
    let mut a = app();
    // Words that are no address are no mismatch: the question, not the warning.
    a.ctrl_click(link("https://example.com/docs", "the docs").as_bytes());
    assert!(a.opened().is_empty(), "asked first");
    a.answer("Open link?", "https://example.com/docs", "Cancel");
    assert!(a.opened().is_empty(), "given up");
    a.ctrl_click(link("https://example.com/docs", "the docs").as_bytes());
    a.answer("Open link?", "https://example.com/docs", "Open");
    assert_eq!(a.opened(), ["open: https://example.com/docs"]);

    a.set("security.confirm_links", false);
    a.ctrl_click(b"https://example.com/now");
    assert_eq!(a.opened()[1..], ["open: https://example.com/now".to_string()], "at once");
    a.ctrl_click(b"see http://example.com/plain");
    assert_eq!(a.opened().len(), 2, "http is asked about whatever the setting");
    a.answer("Open link?", "http://example.com/plain", "Open");
    assert_eq!(a.opened()[2..], ["open: http://example.com/plain".to_string()]);

    a.ctrl_click(link("javascript:alert(1)", "run me").as_bytes());
    assert_eq!(a.opened().len(), 3, "never opened");
    assert!(a.h.has_text("javascript:alert(1) was not opened: only web links open."), "{}", a.h.semantics());
}

#[test]
fn a_text_of_another_host_is_warned_of_unless_the_setting_is_off() {
    let mut a = app();
    a.ctrl_click(link("https://evil.test/login", "https://good.test/login").as_bytes());
    a.warned("https://good.test/login", "https://evil.test/login", "Open");
    assert_eq!(a.opened(), ["open: https://evil.test/login"]);
    // The same host under another scheme is no mismatch; the rest of the address is not compared.
    a.ctrl_click(link("https://good.test/login", "http://good.test/login").as_bytes());
    a.answer("Open link?", "https://good.test/login", "Cancel");
    a.ctrl_click(link("https://good.test/login?next=1", "https://good.test/").as_bytes());
    a.answer("Open link?", "https://good.test/login?next=1", "Cancel");

    // The question alone off: the warning still shows. Both off: it opens.
    a.set("security.confirm_links", false);
    a.ctrl_click(link("https://evil.test/login", "good.test").as_bytes());
    a.warned("good.test", "https://evil.test/login", "Cancel");
    a.set("security.warn_link_mismatch", false);
    a.ctrl_click(link("https://evil.test/login", "good.test").as_bytes());
    assert_eq!(a.opened().len(), 2, "{}", a.h.semantics());
    // The warning alone off: such a link is asked about as any other.
    a.set("security.confirm_links", true);
    a.ctrl_click(link("https://evil.test/login", "good.test").as_bytes());
    a.answer("Open link?", "https://evil.test/login", "Cancel");
}

/// Issue 11: a multiplexer places each row of a pane itself, so a long link is rows that do
/// not wrap. The rows together are the target: a press on any of them is asked about as any
/// link, the second too, though it begins as an address of another host.
#[test]
fn a_link_over_rows_that_are_its_target_together_is_asked_about_on_any_row() {
    let mut a = app();
    let (first, second) =
        ("https://accounts.example.com/auth?redirect_uri=", "https://sdk.example.org/code.html");
    let rows = |to: &str| format!("{}\r\n{}", link(to, first), link(to, second));
    let to = format!("{first}{second}");
    a.ctrl_click(rows(&to).as_bytes());
    a.answer("Open link?", &to, "Open");
    assert_eq!(a.opened(), [format!("open: {to}")]);
    a.press(1.0, MouseButton::Left, Mods::CTRL);
    a.answer("Open link?", &to, "Cancel");
    // With the question off both rows open at once.
    a.set("security.confirm_links", false);
    a.press(1.0, MouseButton::Left, Mods::CTRL);
    a.press(0.0, MouseButton::Left, Mods::CTRL);
    assert_eq!(a.opened().len(), 3, "{}", a.h.semantics());

    // Rows that are not the target together: the one pressed names another host.
    a.ctrl_click(rows("https://accounts.example.com/other").as_bytes());
    a.warned(second, "https://accounts.example.com/other", "Cancel");
    assert_eq!(a.opened().len(), 3);
    // A second row that is a file's name is no address: as any link, which opens with the question off.
    let to = "https://accounts.example.com/files/authcode.html";
    a.ctrl_click(format!("{}\r\n{}", link(to, "The file:"), link(to, "authcode.html")).as_bytes());
    assert_eq!(a.opened()[3..], [format!("open: {to}")], "{}", a.h.semantics());
}

/// A URL in the text that the terminal wrapped is one link: asked about on any row, the one
/// that begins as an address of another host too.
#[test]
fn a_wrapped_url_is_asked_about_on_any_row() {
    let mut a = app();
    let cols = a.cols();
    // The first row as wide as the terminal, so `then` is the second.
    let wide = |first: &str, last: &str, then: &str| {
        format!("{first}{}{last}{then}", "x".repeat(cols - first.len() - last.len()))
    };
    let to = wide("https://accounts.example.com/files/", "", "authcode.html");
    a.ctrl_click(to.as_bytes());
    a.answer("Open link?", &to, "Cancel");

    let to =
        wide("https://accounts.example.com/auth?p=", "&redirect_uri=", "https://sdk.example.org/code.html");
    a.ctrl_click(to.as_bytes());
    a.answer("Open link?", &to, "Cancel");
    a.press(1.0, MouseButton::Left, Mods::CTRL);
    a.answer("Open link?", &to, "Cancel");
}

/// Pieces of one address with other words between them are not one link: each row is read
/// alone.
#[test]
fn pieces_of_an_address_with_words_between_them_are_not_one_link() {
    let mut a = app();
    a.set("security.confirm_links", false);
    // In the text: the first row is the address it shows, the last is no address.
    a.ctrl_click(b"https://accounts.example.com/auth/\r\nother words here\r\ncallback/code.html");
    let nothing = a.opened().is_empty() && !a.h.has_text("was not opened") && !a.h.has_text("Open link?");
    assert!(nothing, "a piece is no link: {}", a.h.semantics());
    a.press(2.0, MouseButton::Left, Mods::CTRL);
    assert_eq!(a.opened(), ["open: https://accounts.example.com/auth/"]);
    // An OSC 8 link: the first row is the target's start, the last names another host.
    let (first, second) = ("https://accounts.example.com/auth?next=", "https://sdk.example.org/code.html");
    let to = format!("{first}{second}");
    a.ctrl_click(format!("{}\r\nother words here\r\n{}", link(&to, first), link(&to, second)).as_bytes());
    a.warned(second, &to, "Cancel");
    a.press(2.0, MouseButton::Left, Mods::CTRL);
    assert_eq!(a.opened()[1..], [format!("open: {to}")]);
}

#[test]
fn the_menu_opens_and_copies_the_link_it_was_opened_on() {
    let mut a = app();
    a.press_on(b"go to https://example.com/x now", MouseButton::Right, Mods::NONE);
    assert!(a.h.query(|n| n.semantics.role == Role::MenuItem && n.semantics.name == "Open link").is_empty());
    a.h.key(Key::Escape, Mods::NONE);
    a.h.settle();
    a.press_on(b"https://example.com/x", MouseButton::Right, Mods::NONE);
    a.h.get_by_role(Role::MenuItem, "Copy link").click();
    a.h.settle();
    assert_eq!(a.h.clipboard.read_text().as_deref(), Some("https://example.com/x"));
    a.press_on(b"https://example.com/y", MouseButton::Right, Mods::NONE);
    a.h.get_by_role(Role::MenuItem, "Open link").click();
    a.h.settle();
    a.answer("Open link?", "https://example.com/y", "Open");
    assert_eq!(a.opened(), ["open: https://example.com/y"]);
}

#[test]
fn a_crash_of_the_last_run_is_a_card_that_shows_its_report() {
    let mut h = Harness::new();
    h.size = quadra::Size::new(1200.0, 700.0);
    let shell = FakeShell::new();
    let given = shell.clone();
    let sessions: NewSession = Rc::new(|_| echo());
    h.mount(move || {
        given.provide();
        let term = OneTerm::new(sessions);
        term.crashed(std::path::Path::new("crashes/2026-11-17-10-52-00.txt"));
        term.view()
    });
    h.settle();
    assert!(
        h.has_text("OneTerm closed unexpectedly")
            && h.has_text("A report was written: 2026-11-17-10-52-00.txt")
    );
    h.get_by_role(Role::Button, "Show report").click();
    h.settle();
    assert!(
        shell.asked().iter().any(|it| it.starts_with("reveal: ") && it.ends_with("2026-11-17-10-52-00.txt"))
    );
}
