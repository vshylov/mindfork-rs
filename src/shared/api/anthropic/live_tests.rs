//! Live smokes of the Anthropic client against the real API: an effort level
//! or a thinking shape the model does not have, and the prompt cache.
//! `#[ignore]` — not in CI; silently skipped without their variables.
//!
//! A file of its own, named as a test file: the coverage report leaves such
//! files out, and smokes that never run in CI would otherwise count as
//! production code nothing covers (docs/journal/quality.md).
//!
//! Run every arm (add `MINDFORK_LIVE_NO_ADAPTIVE_THINKING_MODEL=claude-haiku-4-5`):
//! `MINDFORK_ANTHROPIC_KEY=… MINDFORK_LIVE_NO_EFFORT_XHIGH_MODEL=claude-sonnet-4-6
//! MINDFORK_LIVE_EFFORT_XHIGH_MODEL=claude-sonnet-5-5 cargo test
//! anthropic::live_tests -- --ignored --nocapture --test-threads=1`.

use futures_util::StreamExt;

use super::client::{ANTHROPIC_VERSION, AnthropicClient};
use super::wire::build_request;
use crate::entities::sampling::{ReasoningEffort, SamplingConfig};
use crate::shared::api::contract::{
    ApiMessage, ApiToolCall, ChatChunk, ChatRequest, EngineBackend, FinishReason, Reuse, ToolSchema,
};

/// A client for the model `var` declares, or `None` when the key or the
/// declaration is missing.
fn client_for(var: &str) -> Option<(String, AnthropicClient)> {
    let Ok(key) = std::env::var("MINDFORK_ANTHROPIC_KEY") else {
        eprintln!("skip: MINDFORK_ANTHROPIC_KEY not set");
        return None;
    };
    let Ok(model) = std::env::var(var) else {
        eprintln!("skip: {var} not set");
        return None;
    };
    let client = AnthropicClient::new("https://api.anthropic.com", key, model.clone());
    Some((model, client))
}

/// One thinking turn at `effort`: the reply and how the stream ended. A refused
/// request fails the smoke here, with the provider's words.
async fn turn_at(
    client: &AnthropicClient,
    effort: ReasoningEffort,
) -> (String, Option<FinishReason>) {
    let req = ChatRequest {
        continue_final: false,
        output_schema: None,
        system: None,
        messages: vec![ApiMessage::user("Reply with exactly: pong")],
        sampling: SamplingConfig {
            max_tokens: Some(2048),
            thinking: Some(true),
            reasoning_effort: Some(effort),
            ..Default::default()
        },
        tools: vec![],
        ..Default::default()
    };
    let mut stream = client
        .chat_stream(req, Default::default())
        .await
        .expect("the turn must not be refused");
    let (mut text, mut finish) = (String::new(), None);
    while let Some(chunk) = stream.next().await {
        match chunk {
            ChatChunk::Text(t) => text.push_str(&t),
            ChatChunk::Error { message, .. } => eprintln!("engine error: {message}"),
            ChatChunk::Finished(r) => {
                finish = Some(r);
                break;
            }
            _ => {}
        }
    }
    (text, finish)
}

/// A level the API has and the model does not —
/// `MINDFORK_LIVE_NO_EFFORT_XHIGH_MODEL` declares a model without `xhigh`
/// (`claude-sonnet-4-6`, `claude-opus-4-6`; measured 2026-10-01). The settings'
/// `xhigh` is sent as `xhigh` now, so on such a model the turn meets a `400`
/// that lists what it takes and is asked again at the nearest.
///
/// Declared rather than guessed, so the smoke **fails** rather than passes on a
/// model that takes the level.
#[tokio::test]
#[ignore = "requires MINDFORK_ANTHROPIC_KEY + MINDFORK_LIVE_NO_EFFORT_XHIGH_MODEL (a Claude model with adaptive thinking and no \"xhigh\" level)"]
async fn a_level_the_model_lacks_becomes_the_nearest_it_lists() {
    let Some((model, client)) = client_for("MINDFORK_LIVE_NO_EFFORT_XHIGH_MODEL") else {
        return;
    };
    for nth in 1..=2 {
        let (text, finish) = turn_at(&client, ReasoningEffort::XHigh).await;
        println!("{model} turn {nth}: finish={finish:?} reply={text}");
        assert!(
            finish == Some(FinishReason::Stop) && !text.trim().is_empty(),
            "{model}: the turn must complete: finish={finish:?} text={text:?}"
        );
    }
    let learned = client.learned("xhigh");
    println!("{model}: asked instead of \"xhigh\": {learned:?}");
    assert!(
        matches!(learned, Some(Some(_))),
        "{model} was declared to refuse \"xhigh\" and to list what it takes: {learned:?}"
    );
}

/// The control arm, and the other half of the change: a model that has both
/// top levels — `MINDFORK_LIVE_EFFORT_XHIGH_MODEL` (`claude-sonnet-5-5`) — is
/// sent `xhigh` and `max` as they are, once each.
#[tokio::test]
#[ignore = "requires MINDFORK_ANTHROPIC_KEY + MINDFORK_LIVE_EFFORT_XHIGH_MODEL (a Claude model that takes \"xhigh\" and \"max\")"]
async fn the_top_levels_are_sent_as_they_are() {
    let Some((model, client)) = client_for("MINDFORK_LIVE_EFFORT_XHIGH_MODEL") else {
        return;
    };
    for effort in [ReasoningEffort::XHigh, ReasoningEffort::Max] {
        let (text, finish) = turn_at(&client, effort).await;
        println!("{model} at {effort:?}: finish={finish:?} reply={text}");
        assert!(
            finish == Some(FinishReason::Stop) && !text.trim().is_empty(),
            "{model} at {effort:?}: finish={finish:?} text={text:?}"
        );
        assert_eq!(
            client.learned(effort.as_wire()),
            None,
            "{model} was declared to take {effort:?}: nothing should have been learned"
        );
    }
    assert!(
        !client.thinks_within_a_budget(),
        "{model} thinks adaptively: the budget shape must not have been used"
    );
}

/// The defect, live: a model with no adaptive thinking —
/// `MINDFORK_LIVE_NO_ADAPTIVE_THINKING_MODEL` declares one (`claude-haiku-4-5`,
/// and the rest of the 4.5 generation; measured 2026-10-01). The thinking switch
/// is on by default, so before the recovery every ordinary turn on such a model
/// was the `400` itself.
///
/// Declared rather than guessed, so the smoke **fails** rather than passes on a
/// model that thinks adaptively. The thoughts are asserted too: a turn that
/// merely dropped its thinking would complete just as well.
#[tokio::test]
#[ignore = "requires MINDFORK_ANTHROPIC_KEY + MINDFORK_LIVE_NO_ADAPTIVE_THINKING_MODEL (a Claude model without adaptive thinking)"]
async fn a_thinking_turn_survives_a_model_without_adaptive_thinking() {
    let Some((model, client)) = client_for("MINDFORK_LIVE_NO_ADAPTIVE_THINKING_MODEL") else {
        return;
    };
    for nth in 1..=2 {
        let req = ChatRequest {
            continue_final: false,
            output_schema: None,
            system: None,
            messages: vec![ApiMessage::user(
                "What is 17 * 23? Think it through, then answer with the number.",
            )],
            sampling: SamplingConfig {
                max_tokens: Some(16384),
                thinking: Some(true),
                reasoning_effort: Some(ReasoningEffort::High),
                ..Default::default()
            },
            tools: vec![],
            ..Default::default()
        };
        let mut stream = client
            .chat_stream(req, Default::default())
            .await
            .expect("a thinking turn must not be refused");
        let (mut text, mut thoughts, mut finish) = (String::new(), String::new(), None);
        while let Some(chunk) = stream.next().await {
            match chunk {
                ChatChunk::Text(t) => text.push_str(&t),
                ChatChunk::Thoughts(t) => thoughts.push_str(&t),
                ChatChunk::Error { message, .. } => eprintln!("engine error: {message}"),
                ChatChunk::Finished(r) => {
                    finish = Some(r);
                    break;
                }
                _ => {}
            }
        }
        println!(
            "{model} turn {nth}: finish={finish:?} thoughts={} chars reply={}",
            thoughts.len(),
            text.trim()
        );
        assert!(
            finish == Some(FinishReason::Stop) && text.contains("391"),
            "{model}: the turn must complete with the answer: finish={finish:?} text={text:?}"
        );
        assert!(
            !thoughts.is_empty(),
            "{model}: the turn was asked to think and showed no thoughts"
        );
    }
    assert!(
        client.thinks_within_a_budget(),
        "{model} was declared to refuse adaptive thinking, yet nothing was refused — the recovery did not run"
    );
}

/// Thinking off reaches each Claude model in the shape it takes (docs/history/
/// fabula.md §4, *Thinking on Claude*): a muted turn with a reply schema,
/// asked twice, and how it went out the second time. Haiku 5.5 thinks not
/// at all; Sonnet 5.5 not before its answer; Opus 5.5 and Fable 5.1 at
/// their lowest effort. `MINDFORK_ANTHROPIC_MUTE_MODELS`, comma-separated,
/// picks the models.
#[tokio::test]
#[ignore = "requires MINDFORK_ANTHROPIC_KEY (live Anthropic API)"]
async fn thinking_off_reaches_each_claude_model() {
    let Ok(key) = std::env::var("MINDFORK_ANTHROPIC_KEY") else {
        eprintln!("skip: MINDFORK_ANTHROPIC_KEY not set");
        return;
    };
    let models = std::env::var("MINDFORK_ANTHROPIC_MUTE_MODELS").unwrap_or_else(|_| {
        "claude-haiku-5-5,claude-sonnet-5-5,claude-opus-5-5,claude-fable-5-1".to_owned()
    });
    let schema = r#"{"type":"object","properties":{"mood":{"type":"string","enum":["calm","grim"]}},"required":["mood"],"additionalProperties":false}"#;
    for model in models.split(',').map(str::trim).filter(|m| !m.is_empty()) {
        let client = AnthropicClient::new("https://api.anthropic.com", key.clone(), model);
        let mut lines = Vec::new();
        for turn in 1..=2 {
            let req = ChatRequest {
                system: Some("Say how the sea feels tonight.".into()),
                messages: vec![ApiMessage::user("The storm is coming in.")],
                sampling: SamplingConfig {
                    max_tokens: Some(1024),
                    thinking: Some(false),
                    reasoning_effort: Some(ReasoningEffort::None),
                    reasoning_budget: Some(0),
                    ..Default::default()
                },
                output_schema: Some(
                    crate::shared::api::contract::OutputSchema::new("mood", schema.into()).unwrap(),
                ),
                ..ChatRequest::default()
            };
            let mut stream = client.chat_stream(req, Default::default()).await.unwrap();
            let (mut text, mut thought, mut out) = (String::new(), 0, 0);
            while let Some(chunk) = stream.next().await {
                match chunk {
                    ChatChunk::Text(t) => text.push_str(&t),
                    ChatChunk::Thoughts(t) => thought += t.chars().count(),
                    ChatChunk::Usage(u) => out = u.completion_tokens,
                    ChatChunk::Error { message, .. } => panic!("{model}: {message}"),
                    _ => {}
                }
            }
            let value: serde_json::Value = serde_json::from_str(text.trim())
                .unwrap_or_else(|e| panic!("{model}: {e}: {text:?}"));
            assert!(value["mood"].is_string(), "{model}: {text}");
            lines.push(format!(
                "turn {turn}: {out} output tokens, {thought} thought chars, {text}"
            ));
        }
        eprintln!(
            "{model}: thinking off as {:?}\n  {}",
            client.mutes_as().unwrap_or(super::wire::Mute::Disabled),
            lines.join("\n  ")
        );
    }
}

/// What a request's prompt was made of, in tokens.
#[derive(Debug, Clone, Copy)]
struct Prompt {
    read: u64,
    written: u64,
    /// The part of `written` kept for an hour.
    for_an_hour: u64,
    plain: u64,
}

impl Prompt {
    fn whole(self) -> u64 {
        self.read + self.written + self.plain
    }
}

/// Sends `req` in the client's own body, unstreamed, and reads its usage.
/// `marked` false takes the marks off the messages: the control, a body with
/// the system's mark and the automatic breakpoint alone.
async fn prompt_of(key: &str, model: &str, req: &ChatRequest, marked: bool) -> Prompt {
    let mut body = serde_json::to_value(build_request(req, model, false)).unwrap();
    if !marked {
        for m in body["messages"].as_array_mut().unwrap() {
            for b in m["content"].as_array_mut().unwrap() {
                b.as_object_mut().unwrap().remove("cache_control");
            }
        }
    }
    let response = reqwest::Client::new()
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", key)
        .header("anthropic-version", ANTHROPIC_VERSION)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status();
    let reply: serde_json::Value = response.json().await.unwrap();
    assert!(status.is_success(), "{model}: {status} {reply}");
    let usage = &reply["usage"];
    let n = |v: &serde_json::Value| v.as_u64().unwrap_or(0);
    Prompt {
        read: n(&usage["cache_read_input_tokens"]),
        written: n(&usage["cache_creation_input_tokens"]),
        for_an_hour: n(&usage["cache_creation"]["ephemeral_1h_input_tokens"]),
        plain: n(&usage["input_tokens"]),
    }
}

/// A turn of many tool rounds, then the person's next message
/// (docs/research/prompt-caching.md §9.3). The rounds leave the turn's first
/// request further back than the automatic breakpoint looks, so the mark on the
/// person's message before is what finds the conversation; the control, without
/// it, writes everything after the system message again. Each arm has a nonce of
/// its own: a cache outlives the run.
///
/// `MINDFORK_ANTHROPIC_KEY=… [MINDFORK_LIVE_CACHE_MODELS=a,b] cargo test
/// a_conversation_is_read_back_past_a_long_turn_live -- --ignored --nocapture`
#[tokio::test]
#[ignore = "requires MINDFORK_ANTHROPIC_KEY"]
async fn a_conversation_is_read_back_past_a_long_turn_live() {
    let Ok(key) = std::env::var("MINDFORK_ANTHROPIC_KEY") else {
        eprintln!("skip: MINDFORK_ANTHROPIC_KEY not set");
        return;
    };
    let models =
        std::env::var("MINDFORK_LIVE_CACHE_MODELS").unwrap_or_else(|_| "claude-haiku-5-5".into());
    let filler = |what: &str, n: usize| -> String {
        (0..n)
            .map(|i| format!("{what} {i}: lamp {} at {:02}:00.\n", i % 7, i % 24))
            .collect()
    };
    for model in models.split(',').map(str::trim) {
        let mut reads = Vec::new();
        for marked in [true, false] {
            let nonce = uuid::Uuid::new_v4();
            let turn = |messages: Vec<ApiMessage>| ChatRequest {
                system: Some(format!("Log {nonce}.\n{}", filler("Entry", 400))),
                messages,
                sampling: SamplingConfig {
                    max_tokens: Some(64),
                    ..Default::default()
                },
                tools: vec![ToolSchema {
                    name: "look".into(),
                    description: "Looks at a lamp.".into(),
                    parameters: serde_json::json!({"type": "object", "properties": {}}),
                }],
                reuse: Reuse::AfterPerson,
                ..Default::default()
            };
            let mut messages = vec![
                ApiMessage::user(filler("Note", 200)),
                ApiMessage::assistant("Noted."),
                ApiMessage::user("Look at every lamp."),
            ];
            let first = prompt_of(&key, model, &turn(messages.clone()), marked).await;
            for i in 0..24 {
                let id = format!("toolu_{i:02}");
                messages.push(ApiMessage::assistant_tool_calls(
                    "",
                    vec![ApiToolCall {
                        id: id.clone(),
                        name: "look".into(),
                        arguments: "{}".into(),
                        thought_signature: None,
                    }],
                ));
                messages.push(ApiMessage::tool(id, format!("Lamp {i} is lit.")));
            }
            messages.push(ApiMessage::assistant("All are lit."));
            messages.push(ApiMessage::user("Thanks. Reply with one word."));
            let next = prompt_of(&key, model, &turn(messages), marked).await;
            eprintln!("{model} marked={marked}: {first:?} then {next:?}");
            assert_eq!(
                first.read, 0,
                "{model}: a fresh nonce was read from a cache"
            );
            assert_eq!(
                first.for_an_hour, first.written,
                "{model}: not kept an hour"
            );
            reads.push((first, next));
        }
        let [(first, next), (_, control)] = reads[..] else {
            unreachable!()
        };
        // All of the turn's first request but its last few tokens.
        assert!(
            next.read + 16 >= first.whole(),
            "{model}: the conversation was written again: {first:?} then {next:?}"
        );
        assert!(
            control.read < next.read,
            "{model}: the marks on the messages are not what finds it: {control:?}"
        );
    }
}
