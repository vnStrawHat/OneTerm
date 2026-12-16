//! Links in a space's terminal (specs/oneterm, "Spaces"): Ctrl+click, or the menu's Open link,
//! goes through a policy of the target and its visible text, and two settings: asked about
//! first in a dialog (every link, unless the setting is off), warned about in another when its
//! text names another host, opened by the shell's opener, or refused with a card saying why.

use std::rc::Rc;

use quadra::{Clipboard, Div, Signal, View, column, signal, text, use_context};
use quadra_design::{Dialog, MenuItem, Notice, Tone, Variant, dialog, mono, token, vstack};
use quadra_shell::Opener;
use quadra_term::TermLink;

use crate::model::Model;

/// What the policy makes of a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Open,
    Ask,
    /// Why not, as the end of a sentence.
    Refuse(&'static str),
}

/// The longest target looked at.
const MOST: usize = 256 * 1024;

/// What the target alone asks for: `https` opens; `http` or a port not the scheme's own asks
/// first; any other scheme, no host, a control, space or direction character, a user or
/// password, or a target over 256 KiB is refused.
pub(crate) fn verdict(link: &TermLink) -> Verdict {
    let url = link.url.as_str();
    if url.len() > MOST {
        return Verdict::Refuse("it is longer than 256 KiB");
    }
    let turns =
        |c: char| matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}');
    if url.contains(|c: char| c.is_control() || c.is_whitespace() || turns(c)) {
        return Verdict::Refuse("it has a control, space or direction character");
    }
    let (scheme, rest) = url.split_once(':').unwrap_or_default();
    let own_port = match scheme.to_ascii_lowercase().as_str() {
        "https" => "443",
        "http" => "80",
        _ => return Verdict::Refuse("only web links open"),
    };
    let after = rest.strip_prefix("//").unwrap_or_default();
    let authority = &after[..after.find(['/', '\\', '?', '#']).unwrap_or(after.len())];
    if authority.is_empty() {
        return Verdict::Refuse("it names no host");
    }
    if authority.contains('@') {
        return Verdict::Refuse("it carries a user or a password");
    }
    let port = authority.rsplit_once(']').map_or(authority, |it| it.1).rsplit_once(':').map(|it| it.1);
    let other_port = port.is_some_and(|it| !it.is_empty() && it != own_port);
    if own_port == "80" || other_port { Verdict::Ask } else { Verdict::Open }
}

/// The words of a link that name another host than its target's: its visible text. The hosts
/// alone are compared, never the address in full nor the scheme. A target whose host cannot
/// be read is another host. Rows that are the target together are no text of the link,
/// wherever they are cut: no row of them is misnamed.
pub(crate) fn misnamed(link: &TermLink) -> Option<&str> {
    let text = link.text.as_deref()?.trim();
    // Rows of a link that are not its target together: the text is the pressed row's own, a
    // piece cut where its program chose. Only one that begins as an address of its own
    // (`scheme://`), and that the target does not begin with, is read as one.
    let piece = link.row.as_deref().is_some_and(|row| row.trim() == text);
    let scheme = text.split_once("://").map_or("", |it| it.0);
    let begins = !scheme.is_empty()
        && scheme.bytes().all(|b| b.is_ascii_alphanumeric())
        && !link.url.starts_with(text);
    let shown = host(text).filter(|_| !piece || begins)?;
    // A browser reads `\` in a web address as `/`: the host ends there.
    (host(&link.url.replace('\\', "/")) != Some(shown)).then_some(text)
}

/// The host of text that looks like an address (after a scheme's `//`, or a first word with a
/// dot), lower case, without `www.`, a user or the port; none for words like "click here".
fn host(text: &str) -> Option<String> {
    let text = text.trim();
    let (schemed, rest) = text.split_once("://").map_or((false, text), |it| (true, it.1));
    let authority = &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())];
    let at = authority.rsplit('@').next().unwrap_or(authority);
    let host = match at.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(v6),
        None => {
            at.rsplit_once(':').filter(|it| it.1.bytes().all(|b| b.is_ascii_digit())).map_or(at, |it| it.0)
        }
    };
    let host = host.trim_end_matches('.').to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let odd = |c: char| c.is_whitespace() || matches!(c, '\\' | '"' | '\'');
    let named = !host.is_empty() && (schemed || host.contains('.')) && !host.contains(odd);
    named.then(|| host.to_string())
}

/// A link waiting for its answer, and which of its dialogs shows: the question, or the warning
/// of a text that names another address.
#[derive(Clone, Copy)]
pub(crate) struct Asking {
    open: Signal<bool>,
    warn: Signal<bool>,
    link: Signal<Option<TermLink>>,
}

/// What following a link needs from where the space was built.
#[derive(Clone)]
pub(crate) struct Links {
    model: Model,
    asking: Asking,
    opener: Option<Rc<dyn Opener>>,
    clipboard: Option<Rc<dyn Clipboard>>,
}

impl Links {
    pub fn here(model: &Model) -> Links {
        let asking = Asking { open: signal(false), warn: signal(false), link: signal(None) };
        let (opener, clipboard) = (use_context::<Rc<dyn Opener>>(), use_context::<Rc<dyn Clipboard>>());
        Links { model: model.clone(), asking, opener, clipboard }
    }

    /// Refuses, warns, asks or opens, as the policy and the settings say. The warning takes the
    /// question's place: one dialog a link.
    pub fn follow(&self, link: TermLink) {
        let p = self.model.prefs();
        let asks = match verdict(&link) {
            Verdict::Refuse(why) => {
                let body = format!("{} was not opened: {why}.", shown(&link.url));
                return self.model.notify(Notice::new("Link").body(body).tone(Tone::Warning));
            }
            policy => policy == Verdict::Ask || p.confirm_links.get_untracked(),
        };
        let warns = p.warn_links.get_untracked() && misnamed(&link).is_some();
        if !(asks || warns) {
            return self.open(&link.url);
        }
        self.asking.link.set(Some(link));
        if warns { self.asking.warn.set(true) } else { self.asking.open.set(true) }
    }

    fn open(&self, url: &str) {
        if let Some(opener) = &self.opener {
            opener.open(url);
        }
    }

    /// The dialog that asks, with the target, and the one that warns, with the text and the
    /// target: they do not look alike, since the first is answered by habit.
    pub fn dialogs(&self) -> (impl View + use<>, impl View + use<>) {
        let asking = self.asking;
        let warning = self.dialog(asking.warn, "Link does not match its text", true).danger();
        (self.dialog(asking.open, "Open link?", false), warning)
    }

    fn dialog(&self, open: Signal<bool>, title: &str, warns: bool) -> Dialog<impl Fn() -> Div + use<>> {
        let (asking, opens) = (self.asking, self.clone());
        let says = move || {
            asking.link.with_untracked(|it| it.as_ref().map_or_else(vstack, |it| question(it, warns)))
        };
        dialog(open, title, says).action("Cancel", Variant::Secondary, || {}).action(
            "Open",
            Variant::Primary,
            move || {
                if let Some(link) = asking.link.get_untracked() {
                    opens.open(&link.url);
                }
            },
        )
    }

    /// The menu's items for a link the other button was pressed on.
    pub fn menu(&self, link: TermLink) -> Vec<MenuItem> {
        let (follows, url, clipboard) = (self.clone(), link.url.clone(), self.clipboard.clone());
        vec![
            MenuItem::new("Open link").on_select(move || follows.follow(link.clone())),
            MenuItem::new("Copy link").on_select(move || {
                if let Some(clipboard) = &clipboard {
                    clipboard.write_text(&url);
                }
            }),
            MenuItem::separator(),
        ]
    }
}

/// What a dialog says: the warning, the words that name another host and the target; the
/// question, the target. What a program wrote is set apart from the app's own words.
fn question(link: &TermLink, warns: bool) -> Div {
    // A box as a field's: one line of it is no taller than a field.
    let quote = |words: &str, color| {
        let line = column().padding_x(token::SPACE_MD).padding_y(token::SPACE_XS).radius(token::RADIUS_MD);
        let line = line.bg(token::PANEL).border(1.0).border_color(token::LINE_STRONG);
        line.child(mono(shown(words)).text_color(color))
    };
    match misnamed(link).filter(|_| warns) {
        // Where it goes is what the warning is of: in its colour.
        Some(words) => vstack()
            .child(text("This link shows"))
            .child(quote(words, token::TEXT))
            .child(text("but opens"))
            .child(quote(&link.url, token::WARN)),
        None => vstack().child(text("Open this link in the browser?")).child(quote(&link.url, token::TEXT)),
    }
}

/// At most 300 characters of what a program wrote, controls shown as such.
fn shown(text: &str) -> String {
    let mut out: String =
        text.chars().take(300).map(|c| if c.is_control() { '\u{FFFD}' } else { c }).collect();
    if text.chars().nth(300).is_some() {
        out.push('\u{2026}');
    }
    out
}

#[cfg(test)]
mod tests;
