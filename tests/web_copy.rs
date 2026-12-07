//! Guards for the static web console's copy (`web/index.html`).
//!
//! The console lets the operator pick any randomness source, so its bytes and
//! password blurbs must not promise cryptographic output, and its tarot entry
//! must describe the deck the API actually deals.

use chance::services::{self, dto::TarotRequest};

const HTML: &str = include_str!("../web/index.html");

/// The `METHODS` entry for a key: its `{key:"...",...` line plus the field
/// line(s) that follow, up to the `]},` that closes the entry.
fn method_entry(key: &str) -> String {
    let marker = format!("{{key:\"{key}\",");
    let mut lines = HTML.lines().skip_while(|line| !line.contains(&marker));
    let mut entry = String::new();
    for line in lines.by_ref() {
        entry.push_str(line);
        entry.push('\n');
        if line.trim_end().ends_with("]},") {
            return entry;
        }
    }
    panic!("no complete METHODS entry for {key}");
}

#[test]
fn bytes_and_password_blurbs_do_not_promise_cryptographic_output() {
    for key in ["bytes", "password"] {
        let line = method_entry(key).to_lowercase();
        for claim in ["cryptograph", "strong"] {
            assert!(
                !line.contains(claim),
                "{key} blurb promises {claim} output while any source is selectable: {line}"
            );
        }
    }
}

#[test]
fn tarot_copy_matches_the_deck_the_api_deals() {
    let line = method_entry("tarot");
    assert!(
        line.contains("78"),
        "tarot blurb must name the 78-card deck: {line}"
    );
    assert!(
        !line.to_lowercase().contains("major arcana cards"),
        "tarot blurb must not claim a Major-Arcana-only draw: {line}"
    );
    assert!(
        line.contains("max:78"),
        "tarot count cap must be the deck size: {line}"
    );

    // The API deals the whole deck: 22 Major and 56 Minor Arcana, all distinct.
    let req = TarotRequest {
        count: 78,
        ..Default::default()
    };
    let resp = services::tarot(&req).expect("a 78-card draw is within the cap");
    assert_eq!(resp.result.len(), 78);
    let names: std::collections::BTreeSet<&str> =
        resp.result.iter().map(|card| card.name.as_str()).collect();
    assert_eq!(names.len(), 78, "a full-deck draw has no duplicates");
    let suits = ["Wands", "Cups", "Swords", "Pentacles"];
    let minors = resp
        .result
        .iter()
        .filter(|card| {
            suits
                .iter()
                .any(|suit| card.name.ends_with(&format!(" of {suit}")))
        })
        .count();
    assert_eq!(minors, 56, "the API must deal the 56 Minor Arcana too");

    let over = TarotRequest {
        count: 79,
        ..Default::default()
    };
    assert!(
        services::tarot(&over).is_err(),
        "79 cards exceeds the 78-card deck"
    );
}

/// The masthead tag sits above a source picker that offers every source, so
/// it must not name one source as what runs "under the hood".
#[test]
fn masthead_tag_does_not_pin_a_source() {
    let tag = HTML
        .lines()
        .find(|line| line.contains("class=\"tag\""))
        .expect("masthead tag line");
    assert!(
        !tag.contains("os-csprng"),
        "masthead names a source although any source is selectable: {tag}"
    );
}
