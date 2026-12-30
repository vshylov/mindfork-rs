use std::sync::Arc;

use anyhow::Result;
use serde_json::json;
use tokio_util::sync::CancellationToken;

use super::{Billed, EngineAdapter, ListPrice, LongPrompt};
use crate::entities::sampling::SamplingConfig;
use crate::features::story::port::tests::{prompt, schema};
use crate::features::story::port::{CallAddress, LlmPort, PortError, Role, prompt_sha256};
use crate::features::story::single::tests::fresh_story;
use crate::shared::api::contract::{
    ChatChunk, ChatRequest, ChatStream, EngineBackend, FinishReason, Served, TokenUsage,
};
use crate::shared::api::mock::MockBackend;
use crate::shared::storage::story::{CallStatus, Mechanism, StoryDbError};

fn sampling() -> SamplingConfig {
    SamplingConfig {
        temperature: Some(0.8),
        thinking: Some(false),
        ..SamplingConfig::default()
    }
}

fn reply(text: &str) -> Vec<ChatChunk> {
    vec![
        ChatChunk::Thoughts("Mara would not budge.".to_owned()),
        ChatChunk::Text(text.to_owned()),
        ChatChunk::Usage(TokenUsage {
            prompt_tokens: 120,
            completion_tokens: 30,
            reasoning_tokens: 12,
            cached_tokens: Some(100),
            ..TokenUsage::default()
        }),
        ChatChunk::Served(Served {
            provider: Some("DeepInfra".to_owned()),
            cost_nanos: Some(1_500_000),
        }),
        ChatChunk::Finished(FinishReason::Stop),
    ]
}

fn adapter(
    backend: impl EngineBackend + 'static,
    log: crate::shared::storage::story::RunLogWriter,
) -> EngineAdapter {
    EngineAdapter::new(
        Arc::new(backend),
        log,
        "mock-model",
        sampling(),
        CancellationToken::new(),
    )
}

#[tokio::test]
async fn a_json_call_is_recorded_with_its_request_reply_and_cost() {
    let (story, log) = fresh_story().await;
    let port = adapter(
        MockBackend::sequence(vec![reply("{\"mood\": \"grim\"}")]),
        log,
    );
    let call = CallAddress {
        run: story.run.clone(),
        address: "ch1/sc1/r0/k0/round1/mara/propose".to_owned(),
    };
    let value = port
        .json(&call, Role::Author, &schema(), &prompt())
        .await
        .unwrap();
    assert_eq!(value, json!({"mood": "grim"}));

    let stored = story
        .db
        .call(&story.run, &call.address, 1)
        .await
        .unwrap()
        .unwrap();
    let recorded = &stored.call;
    assert_eq!(recorded.role, "author");
    assert_eq!(recorded.model, "mock-model");
    assert_eq!(recorded.mechanism, Mechanism::Fallback);
    assert_eq!(recorded.status, CallStatus::Ok);
    assert_eq!(
        recorded.prompt_sha256,
        prompt_sha256(&prompt(), Some(&schema()))
    );
    // The sampling as sent: an `f32` widens on its way into JSON.
    let temperature = recorded.params["temperature"].as_f64().unwrap();
    assert!((temperature - 0.8).abs() < 1e-6, "{temperature}");
    assert_eq!(recorded.params["thinking"], json!(false));
    let system = recorded.request["system"].as_str().unwrap();
    assert!(system.ends_with(&schema().to_json()), "{system}");
    assert_eq!(
        recorded.request["messages"],
        json!([{"role": "user", "content": "The gate closes."}])
    );
    let response = recorded.response.as_ref().unwrap();
    assert_eq!(response["text"], "{\"mood\": \"grim\"}");
    assert_eq!(response["thought_chars"], 21);
    assert_eq!(
        response["reasoning_tokens"], 12,
        "a thought billed is kept, shown or not"
    );
    assert_eq!(response["served_by"], "DeepInfra");
    assert_eq!(recorded.usage.input_tokens, Some(120));
    assert_eq!(recorded.usage.output_tokens, Some(30));
    assert_eq!(recorded.usage.cached_tokens, Some(100));
    assert_eq!(recorded.usage.cost_usd, Some(0.0015));
    assert!(recorded.latency_ms.is_some());

    // One live call per address: a second is refused by the call log.
    let again = port.json(&call, Role::Author, &schema(), &prompt()).await;
    assert!(
        matches!(
            again,
            Err(PortError::Store(StoryDbError::CallExists { .. }))
        ),
        "{again:?}"
    );
}

#[tokio::test]
async fn every_attempt_is_recorded_in_order() {
    let (story, log) = fresh_story().await;
    let cut = vec![
        ChatChunk::Text("{\"mo".to_owned()),
        ChatChunk::Finished(FinishReason::Length),
    ];
    let port = adapter(
        MockBackend::sequence(vec![
            cut,
            reply("{\"mood\": \"sly\"}"),
            reply("{\"mood\": \"calm\"}"),
        ]),
        log,
    );
    let call = CallAddress {
        run: story.run.clone(),
        address: "a".to_owned(),
    };
    assert!(
        port.json(&call, Role::Author, &schema(), &prompt())
            .await
            .is_ok()
    );
    let calls = story.db.calls(&story.run).await.unwrap();
    let seen: Vec<(u32, CallStatus, usize)> = calls
        .iter()
        .map(|c| {
            let turns = c.call.request["messages"].as_array().unwrap().len();
            (c.call.attempt, c.call.status, turns)
        })
        .collect();
    assert_eq!(
        seen,
        [
            (1, CallStatus::Cut, 1),
            (2, CallStatus::Ok, 1),
            (3, CallStatus::Ok, 3),
        ]
    );
    // A cut reports no usage of its own; nothing is invented for it.
    assert_eq!(calls[0].call.usage.input_tokens, None);
    assert_eq!(calls[0].call.usage.cost_usd, None);
}

#[tokio::test]
async fn how_a_stream_ends_decides_the_status() {
    let cases: Vec<(Vec<ChatChunk>, CallStatus, bool)> = vec![
        (
            vec![ChatChunk::Finished(FinishReason::Filtered)],
            CallStatus::Refused,
            false,
        ),
        (
            ChatChunk::failure("529 overloaded".to_owned(), true).to_vec(),
            CallStatus::Error,
            true,
        ),
        (
            vec![ChatChunk::Finished(FinishReason::Error)],
            CallStatus::Error,
            true,
        ),
        (
            vec![ChatChunk::Text("{".to_owned())],
            CallStatus::Error,
            true,
        ),
    ];
    for (chunks, status, transient) in cases {
        let (story, log) = fresh_story().await;
        let port = adapter(MockBackend::scripted(chunks.clone()), log);
        let call = CallAddress {
            run: story.run.clone(),
            address: "a".to_owned(),
        };
        let result = port.json(&call, Role::Author, &schema(), &prompt()).await;
        assert!(result.is_err(), "{chunks:?}");
        let first = story.db.call(&story.run, "a", 1).await.unwrap().unwrap();
        assert_eq!(first.call.status, status, "{chunks:?}");
        let response = first.call.response.unwrap();
        assert_eq!(response["transient"], transient, "{chunks:?}");
        let attempts = story.db.calls(&story.run).await.unwrap().len();
        assert_eq!(attempts, if transient { 2 } else { 1 }, "{chunks:?}");
    }
}

/// A backend whose requests cannot even be opened.
struct Unreachable;

#[async_trait::async_trait]
impl EngineBackend for Unreachable {
    async fn chat_stream(&self, _: ChatRequest, _: CancellationToken) -> Result<ChatStream> {
        anyhow::bail!("connection refused")
    }
}

#[tokio::test]
async fn a_request_that_cannot_be_opened_fails_the_call_in_its_own_words() {
    let (story, log) = fresh_story().await;
    let port = adapter(Unreachable, log);
    let call = CallAddress {
        run: story.run.clone(),
        address: "a".to_owned(),
    };
    match port.text(&call, Role::Author, &prompt()).await {
        Err(PortError::Failed { message, .. }) => assert_eq!(message, "connection refused"),
        other => panic!("{other:?}"),
    }
    let first = story.db.call(&story.run, "a", 1).await.unwrap().unwrap();
    assert_eq!(first.call.mechanism, Mechanism::Text);
    assert_eq!(first.call.role, "author");
    assert_eq!(first.call.response.unwrap()["error"], "connection refused");
}

#[tokio::test]
async fn a_cancelled_run_stops_at_its_call() {
    let (story, log) = fresh_story().await;
    let cancel = CancellationToken::new();
    cancel.cancel();
    let port = EngineAdapter::new(
        Arc::new(MockBackend::scripted(reply("{\"mood\": \"calm\"}"))),
        log,
        "mock-model",
        sampling(),
        cancel,
    );
    let call = CallAddress {
        run: story.run.clone(),
        address: "a".to_owned(),
    };
    let result = port.json(&call, Role::Author, &schema(), &prompt()).await;
    assert!(
        matches!(result, Err(PortError::Cancelled { .. })),
        "{result:?}"
    );
    let first = story.db.call(&story.run, "a", 1).await.unwrap().unwrap();
    assert_eq!(first.call.response.unwrap()["cancelled"], true);
    assert_eq!(story.db.calls(&story.run).await.unwrap().len(), 1);
}

#[tokio::test]
async fn a_text_call_sends_the_prompt_as_it_is_and_gives_the_log_back() {
    let (story, log) = fresh_story().await;
    let port = adapter(MockBackend::scripted(reply("The storm came in.")), log);
    let call = CallAddress {
        run: story.run.clone(),
        address: "ch1/draft".to_owned(),
    };
    let text = port.text(&call, Role::Author, &prompt()).await.unwrap();
    assert_eq!(text, "The storm came in.");
    let first = story
        .db
        .call(&story.run, "ch1/draft", 1)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(first.call.request["system"], "You are Mara.");
    assert_eq!(first.call.prompt_sha256, prompt_sha256(&prompt(), None));
    // The capability comes back whole: the run log can be written again.
    let mut log = port.into_log().expect("the log is the adapter's alone");
    log.start_run(&json!({})).await.unwrap();
}

/// A backend that constrains its replies, answers from a script, and keeps
/// every request it is sent and every time it is asked.
struct Enforcing {
    replies: MockBackend,
    seen: std::sync::Mutex<Vec<ChatRequest>>,
    asked: std::sync::atomic::AtomicUsize,
}

impl Enforcing {
    fn new(replies: MockBackend) -> Arc<Self> {
        Arc::new(Self {
            replies,
            seen: std::sync::Mutex::new(Vec::new()),
            asked: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    fn asked(&self) -> usize {
        self.asked.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Each request's schema, as the text sent.
    fn schemas(&self) -> Vec<Option<String>> {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .map(|r| r.output_schema.as_ref().map(|s| s.schema.get().to_owned()))
            .collect()
    }
}

#[async_trait::async_trait]
impl EngineBackend for Enforcing {
    async fn chat_stream(&self, req: ChatRequest, cancel: CancellationToken) -> Result<ChatStream> {
        self.seen.lock().unwrap().push(req.clone());
        self.replies.chat_stream(req, cancel).await
    }

    async fn enforces_output_schema(&self) -> bool {
        self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        true
    }
}

fn call_at(story: &crate::features::story::single::tests::Story, address: &str) -> CallAddress {
    CallAddress {
        run: story.run.clone(),
        address: address.to_owned(),
    }
}

/// docs/history/fabula.md §4, PR 3: where the backend constrains, every JSON attempt
/// carries the schema as printed, named for its role, the repair included; the
/// prompt keeps the schema too; the log says `schema`; and the backend is asked
/// once for the adapter's life.
#[tokio::test]
async fn a_backend_that_constrains_gets_the_schema_with_every_json_attempt() {
    let (story, log) = fresh_story().await;
    let backend = Enforcing::new(MockBackend::sequence(vec![
        reply("{\"mood\": \"sly\"}"),
        reply("{\"mood\": \"calm\"}"),
        reply("{\"mood\": \"grim\"}"),
        reply("The storm came in."),
    ]));
    let port = EngineAdapter::new(
        backend.clone(),
        log,
        "mock-model",
        sampling(),
        CancellationToken::new(),
    );
    let first = call_at(&story, "a");
    assert!(
        port.json(&first, Role::Author, &schema(), &prompt())
            .await
            .is_ok()
    );
    let second = call_at(&story, "b");
    assert!(
        port.json(&second, Role::Author, &schema(), &prompt())
            .await
            .is_ok()
    );
    let prose = call_at(&story, "c");
    assert!(port.text(&prose, Role::Author, &prompt()).await.is_ok());

    let printed = Some(schema().to_json());
    assert_eq!(
        backend.schemas(),
        [printed.clone(), printed.clone(), printed, None],
        "the repair is constrained too; prose never is"
    );
    let names: Vec<String> = backend
        .seen
        .lock()
        .unwrap()
        .iter()
        .filter_map(|r| r.output_schema.as_ref().map(|s| s.name.clone()))
        .collect();
    assert_eq!(names, ["author"; 3]);
    let system = backend.seen.lock().unwrap()[0].system.clone().unwrap();
    assert!(system.ends_with(&schema().to_json()), "{system}");
    assert_eq!(backend.asked(), 1);

    let calls = story.db.calls(&story.run).await.unwrap();
    let mechanisms: Vec<Mechanism> = calls.iter().map(|c| c.call.mechanism).collect();
    assert_eq!(
        mechanisms,
        [
            Mechanism::Schema,
            Mechanism::Schema,
            Mechanism::Schema,
            Mechanism::Text
        ]
    );
}

/// On the fallback alone the schema stays in the prompt and off the wire,
/// and the backend is not even asked.
#[tokio::test]
async fn the_fallback_alone_never_sends_the_schema() {
    let (story, log) = fresh_story().await;
    let backend = Enforcing::new(MockBackend::scripted(reply("{\"mood\": \"calm\"}")));
    let port = EngineAdapter::new(
        backend.clone(),
        log,
        "mock-model",
        sampling(),
        CancellationToken::new(),
    )
    .fallback_only();
    assert!(
        port.json(&call_at(&story, "a"), Role::Author, &schema(), &prompt())
            .await
            .is_ok()
    );
    assert_eq!(backend.schemas(), [None]);
    assert_eq!(backend.asked(), 0);
    let first = story.db.call(&story.run, "a", 1).await.unwrap().unwrap();
    assert_eq!(first.call.mechanism, Mechanism::Fallback);
}

/// Thinking is a role's setting (spec §8): a role given its own sampling has
/// its calls sent and recorded with it, and every other role keeps the
/// adapter's; a second setting for a role replaces the first.
#[tokio::test]
async fn a_role_gets_its_own_sampling_and_the_others_keep_the_adapters() {
    let (story, log) = fresh_story().await;
    let backend = Enforcing::new(MockBackend::scripted(reply("{\"mood\": \"calm\"}")));
    let thinking = SamplingConfig {
        thinking: Some(true),
        max_tokens: Some(12_000),
        ..SamplingConfig::default()
    };
    let port = EngineAdapter::new(
        backend.clone(),
        log,
        "mock-model",
        sampling(),
        CancellationToken::new(),
    )
    .with_role_sampling(Role::Judge, SamplingConfig::default())
    .with_role_sampling(Role::Judge, thinking.clone());
    for (address, role) in [("a", Role::Author), ("b", Role::Judge)] {
        assert!(
            port.json(&call_at(&story, address), role, &schema(), &prompt())
                .await
                .is_ok()
        );
    }
    let sent: Vec<SamplingConfig> = backend
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(|r| r.sampling.clone())
        .collect();
    assert_eq!(sent, [sampling(), thinking.clone()]);
    let judge = story.db.call(&story.run, "b", 1).await.unwrap().unwrap();
    assert_eq!(judge.call.params, serde_json::to_value(&thinking).unwrap());
    assert_eq!(judge.call.role, "judge");
}

/// Every call takes the app's session budget (docs/history/fabula.md §3): with its one
/// permit held — the chat's turn streaming — a call waits, and streams once
/// the turn's stream ends; cancelled while it waits, it records nothing.
#[tokio::test]
async fn a_call_waits_for_the_session_budget_and_a_cancel_while_waiting_records_nothing() {
    use crate::shared::session_budget::SessionBudget;
    let (story, log) = fresh_story().await;
    let budget = Arc::new(SessionBudget::new(1, None));
    let cancel = CancellationToken::new();
    let port = EngineAdapter::new(
        Arc::new(MockBackend::sequence(vec![reply("{\"mood\": \"grim\"}")])),
        log,
        "mock-model",
        sampling(),
        cancel.clone(),
    )
    .with_sessions(budget.clone());
    let (schema, prompt) = (schema(), prompt());
    let call = |address: &str| CallAddress {
        run: story.run.clone(),
        address: address.to_owned(),
    };

    let turn = budget.acquire(0, &CancellationToken::new()).await.unwrap();
    let first = call("ch1/sc1/a");
    let mut pending = std::pin::pin!(port.json(&first, Role::Author, &schema, &prompt));
    let waited = tokio::time::timeout(std::time::Duration::from_millis(100), &mut pending).await;
    assert!(waited.is_err(), "the call waits for the turn's permit");
    drop(turn);
    assert_eq!(pending.await.unwrap(), json!({"mood": "grim"}));

    let _turn = budget.acquire(0, &CancellationToken::new()).await.unwrap();
    let second = call("ch1/sc1/b");
    let waiting = port.json(&second, Role::Author, &schema, &prompt);
    cancel.cancel();
    assert!(matches!(waiting.await, Err(PortError::Cancelled { .. })));
    assert!(
        story
            .db
            .call(&story.run, "ch1/sc1/b", 1)
            .await
            .unwrap()
            .is_none(),
        "a call that never streamed is not an attempt"
    );
}

/// Haiku 5.5's list price: a long prompt prices the whole call at its pair.
fn haiku() -> ListPrice {
    ListPrice {
        input: 0.10,
        output: 0.50,
        read: 0.1,
        long: Some(LongPrompt {
            above: 100_000,
            input: 0.50,
            output: 2.50,
        }),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

#[test]
fn a_long_prompt_prices_the_whole_call_at_the_long_pair() {
    let call = |input| Billed {
        input,
        output: 1_000,
        ..Billed::default()
    };
    assert!(near(haiku().cost(call(100_000)), 0.0105));
    assert!(near(haiku().cost(call(100_001)), 0.0525005));
    let flat = ListPrice {
        input: 2.0,
        output: 10.0,
        read: 0.05,
        long: None,
    };
    assert!(near(flat.cost(call(500_000)), 1.01));
    // Of 100,000: 90,000 read at a twentieth, 9,000 written at a quarter more.
    let cached = Billed {
        read: 90_000,
        written: 9_000,
        ..call(100_000)
    };
    assert!(near(
        flat.cost(cached),
        (1_000.0 + 4_500.0 + 11_250.0) * 2.0 / 1e6 + 0.01
    ));
}

#[tokio::test]
async fn a_call_the_provider_names_no_price_for_is_counted_at_the_list_price() {
    let (story, log) = fresh_story().await;
    let unpriced = vec![
        ChatChunk::Text("Prose.".to_owned()),
        ChatChunk::Usage(TokenUsage {
            prompt_tokens: 120_000,
            completion_tokens: 2_000,
            cached_tokens: Some(100_000),
            cache_write_tokens: Some(20_000),
            ..TokenUsage::default()
        }),
        ChatChunk::Finished(FinishReason::Stop),
    ];
    let port = adapter(MockBackend::sequence(vec![unpriced, reply("Priced.")]), log)
        .with_list_price(haiku());
    for address in ["ch1/v1/write", "ch1/v2/revise"] {
        let call = CallAddress {
            run: story.run.clone(),
            address: address.to_owned(),
        };
        port.text(&call, Role::Author, &prompt()).await.unwrap();
    }
    let calls = story.db.calls(&story.run).await.unwrap();
    // Past 100,000 tokens of prompt: $0.50 and $2.50 a million; 100,000 of them
    // read from the cache and 20,000 written there.
    assert!(near(calls[0].call.usage.cost_usd.unwrap(), 0.0225));
    // A price the provider names is kept as it came.
    assert_eq!(calls[1].call.usage.cost_usd, Some(0.0015));
}
