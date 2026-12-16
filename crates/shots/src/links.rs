//! The dialogs of a link (specs/oneterm, "Spaces"): `link` (Open link?) and `link-warn` (a
//! text that names another host). The link is written at the top of each space, and the one in
//! the first is pressed with Ctrl.

use std::time::Instant;

use quadra_platform::{HeadlessPlatform, Mods, MouseButton, PlatformEvent, PointerKind, WindowId};
use quadra_prim::Point;
use quadra_term::Session;

use crate::Shots;

pub const SCENES: [&str; 2] = ["link", "link-warn"];

pub fn start(scene: &str, made: &[Session], platform: &HeadlessPlatform, app: &mut Shots, window: WindowId) {
    let to = "https://accounts.example.com/o/oauth2/auth?client_id=1234567890&redirect_uri=https://sdk.example.org/authcode.html";
    let words = if scene == "link" { to } else { "https://accounts.example.org/login" };
    let link = format!("\x1b[2J\x1b[H\x1b]8;;{to}\x1b\\{words}\x1b]8;;\x1b\\");
    for s in made {
        s.feeder().feed(link.as_bytes(), Instant::now());
    }
    crate::pass(platform, app, 150);
    let Some(tree) = app.tree(window) else { return };
    let nodes = tree.semantic_tree().nodes;
    let Some(node) = nodes.iter().find(|n| n.semantics.name == "Terminal").and_then(|n| tree.node_of(n.id))
    else {
        return;
    };
    let rect = tree.window_rect(node);
    // A few cells into the first row.
    let at = Point::new(rect.x + 40.0, rect.y + 12.0);
    for kind in [PointerKind::Move, PointerKind::Down, PointerKind::Up] {
        let button = if kind == PointerKind::Move { MouseButton::None } else { MouseButton::Left };
        platform.push(window, PlatformEvent::Pointer { kind, button, at, mods: Mods::CTRL });
    }
}
