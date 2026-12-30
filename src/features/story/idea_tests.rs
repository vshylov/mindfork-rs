//! Tests of the person's own words as the writer is given them
//! (docs/research/story-writer-idea.md §3).

use serde_json::json;

use super::{EVIDENCE_KEY, IdeaPart, KEPT_CHARS, LEAST_CHARS, clipped, section};
use crate::entities::story::{Decision, Resolution};

fn message(text: &str) -> IdeaPart {
    IdeaPart {
        file: None,
        text: text.to_owned(),
    }
}

fn file(name: &str, text: &str) -> IdeaPart {
    IdeaPart {
        file: Some(name.to_owned()),
        text: text.to_owned(),
    }
}

fn approval(notes: &str, evidence: serde_json::Value) -> Resolution {
    Resolution {
        decision: Decision::Approve,
        notes: notes.to_owned(),
        evidence,
    }
}

#[test]
fn an_idea_that_fits_is_kept_whole_and_in_order() {
    let parts = vec![
        message("A harbour town that lies."),
        message("Mara never looks at the sea."),
        file("notes.md", "Tone: dry."),
    ];
    assert_eq!(clipped(parts.clone(), KEPT_CHARS), parts);
    assert!(clipped(vec![message("  \n ")], KEPT_CHARS).is_empty());
}

#[test]
fn the_newest_message_takes_the_room_first_and_the_files_what_is_left() {
    let parts = vec![
        message(&"a".repeat(300)),
        message(&"b".repeat(200)),
        file("notes.md", &"c".repeat(500)),
    ];
    // The older message is cut where the room ends; the file gets none.
    let kept = clipped(parts.clone(), 350);
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0].text, format!("{}…", "a".repeat(150)));
    assert_eq!(kept[1].text, "b".repeat(200));
    // Room after the messages goes to the file, cut there.
    let kept = clipped(parts.clone(), 600);
    assert_eq!(kept[2].text, format!("{}…", "c".repeat(100)));
    // A crumb of a part is no use to the writer.
    let kept = clipped(parts, 500 + LEAST_CHARS - 1);
    assert_eq!(kept.len(), 2);
    // A cut falls between characters, whatever the script.
    let kept = clipped(vec![message(&"ж".repeat(200))], 100);
    assert_eq!(kept[0].text, format!("{}…", "ж".repeat(100)));
}

#[test]
fn the_writer_is_told_the_words_the_canon_and_what_was_said_at_its_approval() {
    let parts = [
        message("She says: \"the gate is shut\"."),
        file("n.md", "Dry."),
    ];
    let approval = approval(
        "The human said:\n- Silas is older.",
        json!({ EVIDENCE_KEY: parts }),
    );
    let told = section(&approval, 131_072).unwrap();
    assert!(told.contains("<message>\nShe says: \"the gate is shut\".\n</message>"));
    assert!(told.contains("<file name=\"n.md\">\nDry.\n</file>"));
    assert!(told.contains("where the two differ, it holds"));
    assert!(told.contains("not recited"));
    assert!(told.ends_with("it holds for every chapter:\nThe human said:\n- Silas is older."));
}

#[test]
fn a_story_approved_before_the_words_were_kept_has_only_its_notes() {
    let old = json!({"messages": [], "assistant_notes": null});
    assert_eq!(section(&approval("", old.clone()), 131_072), None);
    assert_eq!(section(&approval(" ", json!(null)), 131_072), None);
    let told = section(&approval("Keep it short.", old), 131_072).unwrap();
    assert!(told.starts_with("What was said when they approved the canon"));
    assert!(!told.contains("<message>"));
}

#[test]
fn a_small_window_gets_a_small_idea() {
    let evidence = json!({ EVIDENCE_KEY: [message(&"x".repeat(20_000))] });
    let approval = approval("", evidence);
    let of = |window| section(&approval, window).unwrap().matches('x').count();
    assert_eq!(of(131_072), 20_000);
    // A quarter of the window in characters, an eighth of it in tokens.
    assert!((2_040..=2_050).contains(&of(8_192)), "{}", of(8_192));
}
