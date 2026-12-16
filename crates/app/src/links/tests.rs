//! The policy of links alone: what a target asks for, and which words name another address.

use super::*;

fn link(url: &str, text: Option<&str>, row: Option<&str>) -> TermLink {
    TermLink { url: url.into(), text: text.map(Into::into), row: row.map(Into::into) }
}

fn of(url: &str, text: Option<&str>) -> Verdict {
    verdict(&link(url, text, None))
}

#[test]
fn https_opens_http_asks_and_the_rest_is_refused() {
    for url in ["https://example.com/a", "HTTPS://Example.com", "https://a.b:443/x", "https://[::1]/"] {
        assert_eq!(of(url, None), Verdict::Open, "{url}");
    }
    for url in ["http://example.com", "https://a.b:8443/", "https://[::1]:8443/", "https://a.b:0443/"] {
        assert_eq!(of(url, None), Verdict::Ask, "{url}");
    }
    assert_eq!(of("https://a.b:/", None), Verdict::Open, "an empty port is the scheme's");
    for url in [
        "javascript:alert(1)",
        "file:///C:/Windows/System32/cmd.exe",
        "custom-app://run",
        "not a url",
        "https://user:secret@example.com/",
        "http://user@example.com/",
        "https://a.b/\u{7}x",
        "https://a.b/a\nb",
        "https://a.b/\u{202e}gnp",
        "https://a.b/\u{9b}",
        "https:/u:p@evil.test/",
        "https:\\\\u:p@evil.test",
        "https:///u:p@evil.test",
        "https://\\u@evil.test",
        "https:evil.test:8443",
        "https://",
    ] {
        assert!(matches!(of(url, None), Verdict::Refuse(_)), "{url:?}");
    }
    let long = format!("https://a.b/{}", "x".repeat(MOST));
    assert_eq!(of(&long, None), Verdict::Refuse("it is longer than 256 KiB"));
}

#[test]
fn visible_text_of_another_host_is_misnamed_and_nothing_more_is_compared() {
    let named = |url: &str, text: &str| misnamed(&link(url, Some(text), None)).is_some();
    for text in [
        "click here",
        "Release notes 1.2",
        "example.com",
        "WWW.Example.com/x",
        "https://example.com:443/",
        "HTTPS://example.com/another/path?q=1",
        "see https://example.com",
    ] {
        assert!(!named("https://example.com/y", text), "{text}");
    }
    for text in ["https://good.test", "good.test/login", "www.good.test"] {
        assert!(named("https://evil.test/login", text), "{text}");
    }
    // The same host under another scheme is no mismatch.
    assert!(!named("https://example.com/y", "http://example.com/y"));
    assert!(!named("http://example.com/y", "https://example.com"));
    assert_eq!(misnamed(&link("https://evil.test", None, None)), None, "no text, no mismatch");
    // A `\` ends the host as a `/` does, and a host that cannot be read is another host.
    for url in ["https://evil.test\\/login", "https://evil.test\\@good.test/", "https:good.test"] {
        assert!(named(url, "good.test"), "{url}");
    }
    assert_eq!(of("https://evil.test/login", Some("https://good.test")), Verdict::Open, "the target alone");
    assert!(matches!(of("javascript:x", Some("https://a.b")), Verdict::Refuse(_)), "refused stays refused");
}

#[test]
fn a_row_is_misnamed_only_as_a_piece_that_begins_as_an_address_of_another_host() {
    let to =
        "https://accounts.example.com/o/oauth2/auth?redirect_uri=https://sdk.example.org/authcode.html&v=1.0";
    // Rows that are the target together, wrapped or placed by a program: no row is misnamed,
    // wherever the rows are cut.
    for row in [
        "https://accounts.example.com/o/oauth2/auth?redirect_uri=",
        "https://acco",
        "direct_uri=https://sdk.example.org/authcode.html&v=1.0",
        "https://sdk.example.org/authcode.html&v=1.0",
        "sdk.example.org/authcode.html",
        "http://sdk.example.org/",
    ] {
        assert_eq!(misnamed(&link(to, None, Some(row))), None, "{row}");
    }
    // Rows that are not the target together: the text is the pressed row's own. A piece of an
    // address is none, nor is a row the target begins with, cut inside its host.
    let piece = |to: &'static str, row: &'static str| link(to, Some(row), Some(row));
    for row in ["authcode.html&v=1.0", "sdk.example.org/authcode.html", "https://acco"] {
        assert_eq!(misnamed(&piece(to, row)), None, "{row}");
    }
    // One that begins as an address of another host is.
    let other = "https://sdk.example.org/authcode.html";
    assert_eq!(misnamed(&piece("https://accounts.example.com/other", other)), Some(other));
    assert_eq!(misnamed(&piece("https://accounts.example.com/other", "http://accounts.example.com/x")), None);
    // A text of all the rows is read as any text, whatever the row pressed.
    let text = link("https://evil.test/x", Some("good.test/login"), Some("in"));
    assert_eq!(misnamed(&text), Some("good.test/login"));
    let text = link(
        to,
        Some("https://accounts.example.com/o/oauth2/auth?redirect_uri=https://sdk"),
        Some("https://sdk"),
    );
    assert_eq!(misnamed(&text), None);
}
