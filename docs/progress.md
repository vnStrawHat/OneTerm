# Progress

What is done, by the phases of `specs/oneterm.md`; the source of truth for the app's state.
OneTerm was built inside Quadra's repository from 2026-11-15 to 2026-11-25; each step's
story, with its tests and pictures, is in that repository's `docs/progress.md` and history.

## Phases

| Phase | Status |
|---|---|
| **P1 Local** (M1 to M6) | Done: the window and its bars, tabs in a rail (folded or not) or in a strip, spaces side by side, the signals, the `+` menu, the status bar, settings and themes, the master password and the lock |
| **P2 Remote** (M7 to M10) | Done: the SSH engine and quick connect, saved hosts, the SFTP dock and its expanded view, jump hosts and local forwards. Tests run against servers of the test process on 127.0.0.1 only |

| Id | Contents | Status |
|---|---|---|
| M1 | The window and its title bar, one local shell, the status bar | Done |
| M2 | Tabs and spaces, their keys, the horizontal variant | Done |
| M3 | Signals: OSC 7501 status, OSC 9;4 progress, the bell, notifications (OSC 9, 99, 777) | Done |
| M4 | The `+` menu, the shells found, shell integration, the status bar's git, CPU, memory | Done |
| M5 | Settings (saved as they change), themes, keybindings | Done |
| M6 | The master password and the lock screen | Done |
| M7 | SSH: connect, host keys, authentication, the Connect dialogs | Done |
| M8 | Saved hosts in the rail, groups and tags, saved passwords (the vault), key files | Done |
| M9 | The SFTP dock, transfers, the expanded view, editing a remote file | Done |
| M10 | Jump hosts and local forwards | Done |

## Since the phases

- Find in a space, input channels, links, a space's menu, logging a space to a file.
- Command completion at the prompt (`specs/completion.md`).
- Taking over from OneTerm 0.6: hosts, the vault and its sealed passwords, settings, the
  proxy; automatic, once, silent. The folders of the name before (1Term) are adopted.
- Updates in Settings, About: check, fetch and verify, install while the app runs, restart.
- The network's settings (a proxy of the system or named by hand, certificates checked or
  not), which the updater follows.
- Startup commands as a list of the settings, chosen by name in a host's dialog.
- The SFTP dock's header of columns that sort (Name, Size, Modified, Permissions).
- The status bar's git says the lines added and removed.
- 2026-11-25: the app is a set of crates (`app`, `ssh`, `completion`, `vault`, `shots`) with
  its own scripts (the gate, the release asset), workflows (CI with the dependency policy,
  release) and specs, laid out as this repository.
- 2026-11-25: the status bar is 28 px, lower than the title bar (32): the user's decision.
- 2026-11-25: the status bar says the focused space's columns and rows before CPU and
  memory, following a resize (Quadra's `Session::grid`); a setting turns it off.
- 2026-11-25: new spaces start in the home folder unless the setting says otherwise. The
  SFTP dock has lines under its header and rows and, as each pane of the expanded view,
  Go, Refresh and a menu of options (Sync CWD, Show hidden files) after its path. A user
  not given is asked for in an empty field.
- 2026-11-25: the SFTP paths are underlined fields (the dock's and both panes'). In a
  space two clicks select a word, three the line, and Shift and a click reaches from the
  selection there is (Quadra's fix; `tests/select.rs`).
- 2026-12-18: a state a program gave (OSC 7501) is its icon before the title in a space's
  header, and the title stays: the state's label (`working`, `build working`) took its
  place (`tests/signals.rs`). The record's id is said by the status bar's meter alone.
  Known limit, of a build with no console host beside it (`cargo run` before
  `scripts/conpty.sh`): the system's host gives a program no answer to `OSC 7501 ; ?`, so
  Claude Code reports no state there (the same binary answered with the bundled host).
  Run with Claude Code 2.1.352, by hand: while it ran a command, the tab had its busy line
  with the bundled host and nothing with the system's.
- 2026-12-16: a link's two dialogs are 440 wide (360 before), and the target and the text
  are each in a box of their own as tall as a field, in the mono face, the warning's target
  in the warning colour (`links.rs`; the shots `link` and
  `link-warn`).
- 2026-12-16: Quadra at `e67c49c` (from `adbed23`; nothing of OneTerm's code changed for it).
  The link under the pointer while Ctrl is held is in the link colour as well as underlined,
  with Semantic highlighting off too (Quadra's issue 65). Not looked at in a window.
- 2026-12-16: a link on several rows is asked about in the ordinary way on any of its rows
  (a URL the terminal wrapped, or an OSC 8 link whose rows read together are the target, as
  a multiplexer draws it: the case of issue 11), and `http` shown for `https` of one host is
  no mismatch: the hosts alone are compared. This takes the place of the row and scheme
  rules of the entry below. A row is still warned of where the rows of an OSC 8 link are not
  its target together and the row begins as an address of another host (`tests/links.rs`).
  Run against a real multiplexer, 2026-12-16 (`tests/links_tmux.rs`, by hand: it needs WSL
  with tmux): tmux 3.6 behind a real pseudo console draws a long link in a pane of a split
  window, one OSC 8 link with `id=tmux1` over six rows that do not wrap; the row that begins
  `https://sdk.example.org/` is asked about with the target in full, and the same test on
  v0.7.2's source showed the warning of the issue. tmux writes its socket in WSL's own
  `/tmp`. Not seen: the underline over all the rows (Quadra's tests have it), a window, herdr.
- 2026-12-15: a link is asked about before it opens, whatever it is (Open link?), and one
  whose text names another scheme or host is warned of in a dialog of its own (Link does not
  match its text); each is a setting of Security & lock, Links, on at first
  (`security.confirm_links`, `security.warn_link_mismatch`; `tests/links.rs`). The scheme is
  compared now, where the text gives one; before, the host alone was, and an `https` link
  opened at once. The row pressed of a link on several rows is compared too (Quadra at
  `adbed23`, its issue 64): one that begins as an address of its own, of another scheme or
  host than the target, is warned of with its own words, also where the rows together are
  the target (the case of issue 11 warns again, by the user's decision). Known limit: a row
  that names a host with no scheme is not told from the rows of a wrapped URL.
- 2026-12-15: Quadra at `ac8aadb` (from `c6683ed`; nothing of OneTerm's code changed for it).
  An OSC 8 link a multiplexer drew over rows that do not wrap is one link: all its rows are
  underlined (issue 11; `tests/links.rs`). Whether a row of it is a mismatch is the entry
  above. Not run in a window with a multiplexer.
- 2026-11-27: a long target (a user that is a token) is said by its end in the `+` menu's
  Recent, the folded tab's tooltip and the dock's header: it wrapped over the rows beside
  it (`tests/long_target.rs`). The menu's row and the header are cut by the kit, at their
  start, to the room there is (Quadra's fix: a menu's row is one line, a text may lose its
  start); the tooltip, which the kit wraps, says `…` and the last 29 characters. A folded tab's tooltip of a remote space is `user@host:port` over its
  working directory. The dock's entries are on the canvas under a header on the panel plane,
  as the expanded view's. `[process exited N]` is said once (it was written again each time
  the tab was shown). A state a program gave (OSC 7501) stays once its tab is shown, a
  "done" too, said `Done`.
- 2026-11-26: the menu of a forward's type says each one's way (Quadra's select has a detail
  for each option).
- 2026-11-26: the host editor has three tabs, Connection, Shell and Forwards; its forwards
  are a list of rules, each said in a sentence, in the place of a field of ssh's words.
- 2026-11-26: the lock card stands in the middle of the workspace, across and down.
- 2026-11-26: a select's value stays on one line, cut with an ellipsis (Quadra's fix): a
  key with a long path no longer spills out of its field in the host dialogs.
- 2026-11-26: a saved host's row in the `+` menu (under Recent too) and in the palette opens
  its Connect dialog, as its row in the rail does; the `+` menu's hosts of no group are under
  `SSH hosts`, not under Recent; the host editor has Shell integration beside Auth method,
  and a key beside its passphrase. The Connect dialog's fields are as wide as the dialog
  whatever the auth (they were as wide as their words once the host's key was known), and
  `Delete host…` is in the danger colour.
- 2026-11-25: SFTP: more than one row chosen (Ctrl and Shift with a click) to download,
  upload or delete together; Open in terminal types `cd` to a folder into the shell; a
  mode is set from Properties (`Files::chmod`); Sync CWD and Show hidden files are kept.
- 2026-11-25: 0.7.0 is released, by the release workflow (the user's word).
- 2026-11-25: a connection lost is asked about, and Reconnect connects again in the same
  space. A saved host has its own switch of shell integration. A command palette
  (`Ctrl+Shift+P`): the app's commands, the tabs, the saved hosts, the theme.
- 2026-11-25: a tab shows the input channels its spaces are in, in the rail, the folded
  rail and the strip (a tab of one space showed none anywhere).
- 2026-11-25: shell integration for a host's shell (a line typed unseen once it is open), so
  a remote space says its directory: the status bar, the space's header, Sync CWD. Git shows for a local space alone.

## Not run yet

Built and tested without the real thing; each wants a look before it is relied on:

- Taking over from a real folder of OneTerm 0.6 (tests use a folder made by the test).
- A request of the updater to GitHub: the tests answer from 127.0.0.1. So also the hop from
  0.6.11 to 0.7.0 by the updater of OneTerm 0.6, and Restart into a newer version from a
  real release.
- Certificates unchecked (the network's setting): built, not exercised against a server
  with a bad certificate. Proxies: HTTP ones named `host:port` only; no SOCKS, no
  credentials in the address.
- Shell integration over SSH: the user saw Sync CWD follow the shell of a real server
  (2026-11-25). Open in terminal has not been tried on one, nor a zsh or a dash as the
  server's shell.
- A real window's drag across monitors, DPI change and snap are checks by hand.

## Known limits

- Windows x86_64 alone.
- The git counts of the status bar are of tracked files against the last commit.
- Renaming a startup command is saving the new name and removing the old one: hosts that
  chose the old one go back to None.
- In `settings.json` the vault is one string of JSON, and the saved hosts are rows of words.
