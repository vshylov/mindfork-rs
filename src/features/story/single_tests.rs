//! Tests of B0, one agent in one session (docs/history/fabula.md §6, T21): through
//! the engine adapter over a scripted engine, so every turn is in the call
//! log with its tokens, as a live session's is.

use std::sync::Arc;

use serde_json::json;
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;

use super::{
    Ask, CHAPTER_CRITIQUE_ASK, CRITIQUE_ASK, Ended, SingleConfig, Target, draft_ask, revise_ask,
    system, would_overflow, write,
};
use crate::entities::sampling::SamplingConfig;
use crate::entities::story::{RunId, VersionOrigin, fixture_canon};
use crate::features::story::author_prompts;
use crate::features::story::engine::{EngineAdapter, SharedLog};
use crate::features::story::port::{CallAddress, LlmPort, Role, Turn};
use crate::shared::api::contract::{ChatChunk, FinishReason, TokenUsage};
use crate::shared::api::mock::MockBackend;
use crate::shared::storage::story::{AuthorWriter, RunLogWriter, Spend, StoryDb};

/// An open story with the harbour canon and a started run.
pub(crate) struct Story {
    /// Keeps the files alive.
    pub dir: TempDir,
    /// The story.
    pub db: StoryDb,
    /// The Author's capability.
    pub author: AuthorWriter,
    /// The run started.
    pub run: RunId,
}

/// A story in a directory of its own, with the harbour canon imported and a
/// run started; the run log's capability beside it.
pub(crate) async fn fresh_story() -> (Story, RunLogWriter) {
    let dir = tempfile::tempdir().unwrap();
    let db = StoryDb::open(
        &dir.path().join("story.db"),
        &dir.path().join("story.calls.db"),
    )
    .await
    .unwrap();
    let mut author = db.author_writer().await.unwrap();
    author.import_canon(&fixture_canon()).await.unwrap();
    let mut log = db.run_log_writer().await.unwrap();
    let run = log.start_run(&json!({"scene": "harbour"})).await.unwrap();
    (
        Story {
            dir,
            db,
            author,
            run,
        },
        log,
    )
}

/// A reply of 120 prompt and 30 reply tokens.
pub(crate) fn reply(text: &str) -> Vec<ChatChunk> {
    vec![
        ChatChunk::Text(text.to_owned()),
        ChatChunk::Usage(TokenUsage {
            prompt_tokens: 120,
            completion_tokens: 30,
            ..TokenUsage::default()
        }),
        ChatChunk::Finished(FinishReason::Stop),
    ]
}

pub(crate) fn failure() -> Vec<ChatChunk> {
    vec![
        ChatChunk::Error {
            message: "the endpoint is gone".to_owned(),
            transient: false,
        },
        ChatChunk::Finished(FinishReason::Error),
    ]
}

pub(crate) fn port(scripts: Vec<Vec<ChatChunk>>, log: &SharedLog) -> EngineAdapter {
    EngineAdapter::sharing(
        Arc::new(MockBackend::sequence(scripts)),
        log.clone(),
        "mock-model",
        SamplingConfig::default(),
        CancellationToken::new(),
    )
}

/// `n` turns of a session: odd ones a version, even ones a critique.
pub(crate) fn turns(n: usize) -> Vec<Vec<ChatChunk>> {
    (1..=n)
        .map(|i| {
            if i % 2 == 1 {
                reply(&format!("## Version {}\n\nText {i}.", i.div_ceil(2)))
            } else {
                reply(&format!("Critique {}.", i / 2))
            }
        })
        .collect()
}

fn config(tokens: u64) -> SingleConfig {
    SingleConfig {
        target: Some(Target { usd: None, tokens }),
        ..SingleConfig::default()
    }
}

#[tokio::test]
async fn a_session_writes_reads_and_writes_again_until_it_has_spent_its_target() {
    let (mut story, log) = fresh_story().await;
    let log: SharedLog = Arc::new(tokio::sync::Mutex::new(log));
    // 150 tokens a turn: the draft and two pairs reach 750, past 700.
    let port = port(turns(9), &log);
    let written = write(&story.db, &mut story.author, &log, &port, &config(700))
        .await
        .unwrap();
    assert_eq!(written.ended, Ended::Spent);
    assert_eq!(written.versions, 3);
    assert_eq!(written.spent.tokens(), 750);
    let versions = story.db.chapter_versions(1).await.unwrap();
    let origins: Vec<VersionOrigin> = versions.iter().map(|v| v.origin).collect();
    assert_eq!(
        origins,
        [
            VersionOrigin::Draft,
            VersionOrigin::Revision,
            VersionOrigin::Revision
        ]
    );
    assert_eq!(versions[2].text, "## Version 3\n\nText 5.");
    // Each turn sees the whole session before it, in order.
    let run = story.db.runs().await.unwrap().pop().unwrap();
    let last = story.db.call(&run, "b0/t5", 1).await.unwrap().unwrap();
    let messages = last.call.request["messages"].as_array().unwrap().clone();
    let said: Vec<&str> = messages
        .iter()
        .map(|m| m["content"].as_str().unwrap())
        .collect();
    let canon = fixture_canon();
    let words = SingleConfig::default().words;
    assert_eq!(
        said,
        [
            draft_ask(&canon, words).as_str(),
            "## Version 1\n\nText 1.",
            CRITIQUE_ASK,
            "Critique 1.",
            revise_ask(words, 4).as_str(),
            "## Version 2\n\nText 3.",
            CRITIQUE_ASK,
            "Critique 2.",
            revise_ask(words, 4).as_str(),
        ]
    );
    assert_eq!(last.call.request["system"], system(&canon));
    assert_eq!(last.call.role, "author");
}

#[tokio::test]
async fn a_session_cut_by_a_failure_goes_on_from_its_call_log() {
    let (mut story, log) = fresh_story().await;
    let log: SharedLog = Arc::new(tokio::sync::Mutex::new(log));
    let mut first = turns(2);
    first.push(failure());
    let broken = port(first, &log);
    let written = write(&story.db, &mut story.author, &log, &broken, &config(700))
        .await
        .unwrap();
    assert!(
        matches!(&written.ended, Ended::Failed(at, _) if at == "b0/t3"),
        "{:?}",
        written.ended
    );
    assert_eq!(written.versions, 1);
    drop(broken);

    // The next run asks turn 3 again, with turns 1 and 2 from the log.
    let rest: Vec<Vec<ChatChunk>> = turns(9).into_iter().skip(2).collect();
    let resumed = port(rest, &log);
    let written = write(&story.db, &mut story.author, &log, &resumed, &config(700))
        .await
        .unwrap();
    assert_eq!(written.ended, Ended::Spent);
    assert_eq!(written.versions, 3);
    let run = story.db.runs().await.unwrap().pop().unwrap();
    let again = story.db.call(&run, "b0/t3", 1).await.unwrap().unwrap();
    let messages = again.call.request["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 5);
    assert_eq!(messages[1]["content"], "## Version 1\n\nText 1.");
    assert_eq!(messages[3]["content"], "Critique 1.");
    assert_eq!(story.db.chapter_versions(1).await.unwrap().len(), 3);
}

#[tokio::test]
async fn a_version_in_the_call_log_without_its_row_is_kept_as_the_turn_that_wrote_it() {
    // A run killed after its calls were logged and before their versions
    // were stored: turns 1 to 3 are in the log, the chapter has no version.
    let (mut story, log) = fresh_story().await;
    let log: SharedLog = Arc::new(tokio::sync::Mutex::new(log));
    let killed = port(turns(3), &log);
    for k in 1..=3 {
        let call = CallAddress {
            run: story.run.clone(),
            address: format!("b0/t{k}"),
        };
        let turn = Turn {
            role: "user",
            content: format!("Turn {k}."),
        };
        killed
            .session(&call, Role::Author, "system", &[turn])
            .await
            .unwrap();
    }
    drop(killed);
    assert!(story.db.chapter_versions(1).await.unwrap().is_empty());

    let rest: Vec<Vec<ChatChunk>> = turns(9).into_iter().skip(3).collect();
    let resumed = port(rest, &log);
    let written = write(&story.db, &mut story.author, &log, &resumed, &config(700))
        .await
        .unwrap();
    assert_eq!(written.ended, Ended::Spent);
    assert_eq!(written.versions, 3);
    let versions = story.db.chapter_versions(1).await.unwrap();
    let kept: Vec<(VersionOrigin, &str)> = versions
        .iter()
        .map(|v| (v.origin, v.text.as_str()))
        .collect();
    assert_eq!(
        kept,
        [
            (VersionOrigin::Draft, "## Version 1\n\nText 1."),
            (VersionOrigin::Revision, "## Version 2\n\nText 3."),
            (VersionOrigin::Revision, "## Version 3\n\nText 5."),
        ]
    );
    // The logged turns are read back, not asked again.
    let run = story.db.runs().await.unwrap().pop().unwrap();
    assert!(story.db.call(&run, "b0/t1", 1).await.unwrap().is_none());
    assert!(story.db.call(&run, "b0/t4", 1).await.unwrap().is_some());
}

#[tokio::test]
async fn a_version_that_breaks_off_stays_in_the_session_and_out_of_the_story() {
    let (mut story, log) = fresh_story().await;
    let log: SharedLog = Arc::new(tokio::sync::Mutex::new(log));
    let cut = "## Version 2\n\nText 3, and then she did not tu";
    let mut first = turns(2);
    first.push(reply(cut));
    first.push(failure());
    let broken = port(first, &log);
    let written = write(&story.db, &mut story.author, &log, &broken, &config(700))
        .await
        .unwrap();
    assert!(
        matches!(&written.ended, Ended::Failed(at, _) if at == "b0/t4"),
        "{:?}",
        written.ended
    );
    assert_eq!(written.versions, 1);
    drop(broken);

    // Resumed: the critique reads the broken version, the next revision is
    // kept, and the broken one is never stored, on this run or the next.
    let rest: Vec<Vec<ChatChunk>> = turns(9).into_iter().skip(3).collect();
    let resumed = port(rest, &log);
    let written = write(&story.db, &mut story.author, &log, &resumed, &config(700))
        .await
        .unwrap();
    assert_eq!(written.ended, Ended::Spent);
    assert_eq!(written.versions, 2);
    let texts: Vec<String> = story
        .db
        .chapter_versions(1)
        .await
        .unwrap()
        .into_iter()
        .map(|v| v.text)
        .collect();
    assert_eq!(
        texts,
        ["## Version 1\n\nText 1.", "## Version 3\n\nText 5."]
    );
    let run = story.db.runs().await.unwrap().pop().unwrap();
    let critique = story.db.call(&run, "b0/t4", 1).await.unwrap().unwrap();
    let messages = critique.call.request["messages"].as_array().unwrap();
    assert_eq!(messages[5]["content"], cut);
}

#[tokio::test]
async fn the_window_stops_a_session_before_a_turn_that_would_not_fit() {
    let (mut story, log) = fresh_story().await;
    let log: SharedLog = Arc::new(tokio::sync::Mutex::new(log));
    let port = port(turns(5), &log);
    let mut tight = config(u64::MAX);
    tight.window = 3_000;
    let written = write(&story.db, &mut story.author, &log, &port, &tight)
        .await
        .unwrap();
    assert_eq!(written.ended, Ended::Window);
    assert_eq!(written.versions, 1);
    assert!(would_overflow(3_000, 150, "short"));
    assert!(!would_overflow(131_072, 150, "short"));
    // A long version counts twice: its reading and its rewriting.
    assert!(would_overflow(30_000, 1_000, &"word ".repeat(12_000)));
}

/// A version of the story that ends where it should.
fn version(text: &str) -> Vec<ChatChunk> {
    reply(&format!("## The gate\n\n{text}"))
}

/// What the call at `address` of the latest run was told.
async fn told(story: &Story, address: &str) -> Vec<String> {
    let run = story.db.runs().await.unwrap().pop().unwrap();
    let call = story.db.call(&run, address, 1).await.unwrap().unwrap();
    call.call.request["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["content"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn a_version_that_comes_back_unchanged_is_read_afresh_and_the_session_goes_on_from_it() {
    let (mut story, log) = fresh_story().await;
    let log: SharedLog = Arc::new(tokio::sync::Mutex::new(log));
    let port = port(
        vec![
            version("One."),
            reply("Critique 1."),
            version("Two."),
            reply("Critique 2."),
            // The same but for the space around it.
            reply("## The gate\n\nTwo.\n"),
            reply("A fresh critique."),
            version("Three."),
            reply("Critique 4."),
            version("Four."),
        ],
        &log,
    );
    let limited = SingleConfig {
        most_revisions: 4,
        ..SingleConfig::default()
    };
    let written = write(&story.db, &mut story.author, &log, &port, &limited)
        .await
        .unwrap();
    assert_eq!(written.ended, Ended::Revisions);
    assert_eq!(written.versions, 5);
    let words = limited.words;
    let draft = draft_ask(&fixture_canon(), words);
    let same = "## The gate\n\nTwo.\n".to_owned();
    // The fresh reader has the ask and the version, and no critique before.
    let reread = Ask::story().reread();
    assert!(reread.contains("opens it for the first time"));
    assert!(reread.ends_with(CRITIQUE_ASK));
    assert_eq!(
        told(&story, "b0/t6").await,
        [draft.clone(), same.clone(), reread.clone()]
    );
    // The session goes on from there: its reviser knows the version's words,
    // and the next critique is the session's own.
    assert_eq!(
        told(&story, "b0/t8").await,
        [
            draft,
            same,
            reread,
            "A fresh critique.".to_owned(),
            revise_ask(words, 3),
            "## The gate\n\nThree.".to_owned(),
            CRITIQUE_ASK.to_owned(),
        ]
    );
}

#[tokio::test]
async fn a_fresh_reading_that_changes_nothing_ends_the_session() {
    let (mut story, log) = fresh_story().await;
    let log: SharedLog = Arc::new(tokio::sync::Mutex::new(log));
    let scripts = vec![
        version("One."),
        reply("Critique 1."),
        version("One."),
        reply("A fresh critique."),
        version("One."),
        reply("Never asked."),
    ];
    let port = port(scripts, &log);
    let written = write(
        &story.db,
        &mut story.author,
        &log,
        &port,
        &SingleConfig::default(),
    )
    .await
    .unwrap();
    assert_eq!(written.ended, Ended::Settled);
    assert_eq!(written.spent.calls, 5);
    // The stores are the state: run again, it finds the same end and asks
    // nothing.
    let again = write(
        &story.db,
        &mut story.author,
        &log,
        &port,
        &SingleConfig::default(),
    )
    .await
    .unwrap();
    assert_eq!(again.ended, Ended::Settled);
    assert_eq!(again.spent.calls, 5);
}

#[tokio::test]
async fn a_session_that_starts_over_has_its_window_back() {
    let (mut story, log) = fresh_story().await;
    let log: SharedLog = Arc::new(tokio::sync::Mutex::new(log));
    // The turn that comes back unchanged fills the window; the ones after it
    // leave the session behind.
    let mut full = version("One.");
    full[1] = ChatChunk::Usage(TokenUsage {
        prompt_tokens: 60_000,
        completion_tokens: 30,
        ..TokenUsage::default()
    });
    let port = port(
        vec![
            version("One."),
            reply("Critique 1."),
            full,
            reply("A fresh critique."),
            version("Two."),
        ],
        &log,
    );
    let config = SingleConfig {
        window: 60_000,
        most_revisions: 2,
        ..SingleConfig::default()
    };
    let written = write(&story.db, &mut story.author, &log, &port, &config)
        .await
        .unwrap();
    assert_eq!(written.ended, Ended::Revisions);
    assert_eq!(written.versions, 3);
}

#[test]
fn a_title_keeps_what_the_story_keeps_back() {
    assert!(draft_ask(&fixture_canon(), (1200, 2500)).contains("the title never gives away"));
    assert!(CRITIQUE_ASK.contains("a title that gives away what the story keeps back"));
    assert!(CHAPTER_CRITIQUE_ASK.contains("a title that gives away what the chapter keeps back"));
}

#[test]
fn an_ask_with_the_persons_words_gives_them_and_has_the_critique_look_for_them() {
    let canon = fixture_canon();
    let bare = Ask::chapter(1, 2, Vec::new(), None);
    let ask = bare.clone().with_idea(Some("Their words.".to_owned()));
    assert_eq!(
        ask.system(&canon),
        format!("{}\n\nTheir words.", bare.system(&canon))
    );
    assert_eq!(bare.critique(), CHAPTER_CRITIQUE_ASK);
    let critique = ask.critique();
    assert!(critique.starts_with(CHAPTER_CRITIQUE_ASK));
    assert!(critique.ends_with(
        "anything the person wrote in their own words that belongs in this chapter and is \
         missing from it or contradicted by it."
    ));
}

#[test]
fn the_target_is_dollars_where_both_sides_have_them_and_tokens_otherwise() {
    let spent = |tokens: u64, usd: Option<f64>| Spend {
        calls: 1,
        input_tokens: tokens,
        output_tokens: 0,
        cost_usd: usd,
    };
    let both = Target {
        usd: Some(1.0),
        tokens: 1_000,
    };
    assert!(
        !both.reached(&spent(5_000, Some(0.5))),
        "the dollars decide"
    );
    assert!(both.reached(&spent(10, Some(1.0))));
    assert!(
        both.reached(&spent(1_000, None)),
        "no dollars spent: tokens"
    );
    let tokens = Target {
        usd: None,
        tokens: 1_000,
    };
    assert!(!tokens.reached(&spent(999, Some(9.0))));
}

#[test]
fn the_writer_is_given_the_canon_and_the_prose_rules_and_no_record() {
    let canon = fixture_canon();
    let system = system(&canon);
    assert!(system.starts_with("You are a writer."));
    assert!(system.contains("The cast, with what only you and each of them know"));
    assert!(system.contains("She took a bribe from the smuggler."));
    assert!(!system.contains("[SECRET-"), "the tokens stay out");
    assert!(!system.contains("World Master"));
    let draft = draft_ask(&canon, (1500, 3000));
    assert!(draft.contains("The shipment's secret reaches the wrong person."));
    assert!(draft.contains("between 1500 and 3000 words"));
    assert!(draft.contains("Invent what happens"));
    assert!(draft.contains("The canon's keys are not the story's words"));
    assert!(!draft.contains("record"), "{draft}");
    assert!(revise_ask((1500, 3000), 938).contains("between 1500 and 3000 words"));
    // F2 as B0 has it: told its last version's count, as F's reviser is.
    assert!(revise_ask((1500, 3000), 938).contains("(your last version has 938)"));
    // F4 and F2 as B0 has them (T21): the names kept, the critique's list.
    assert!(revise_ask((1500, 3000), 938).contains(author_prompts::KEEP_NAMES));
    assert!(CRITIQUE_ASK.contains("a person named or addressed two ways"));
    assert!(CRITIQUE_ASK.contains("a word left in another language"));
    assert!(CRITIQUE_ASK.contains("a story shorter or longer than asked"));
}
