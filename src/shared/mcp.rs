//! A mini **MCP** (Model Context Protocol) client — stdio, tools-only. Grown out
//! of the "plugins" track probe (docs/research/plugin-system.md §4, §7, stage 2 —
//! GO); from stage 3 (`feat/mcp-host`) onward — part of the binary: MCP servers
//! are launched by the orchestrator's `McpManager`, their tools are registered in
//! the registry via the `McpTool` wrapper (`features/tools/mcp.rs`). Target
//! revision — 2025-11-25; the tools-only subset has been wire-stable since
//! 2024-11-05, so we accept any counterpart server version (the tools-only
//! methods are identical across all revisions).
//!
//! Scope (research §4.2): a subprocess + newline-delimited JSON-RPC 2.0 (UTF-8,
//! the server's stdout carries only the protocol, stderr is drained to the log),
//! `initialize` → `notifications/initialized`, `tools/list` (pagination),
//! `tools/call` (`isError:true` → an error text for the model), replying to
//! `ping`, `-32601` on any other server request (otherwise a well-behaved server
//! would hang), `notifications/cancelled` on timeout/cancellation, a shutdown
//! ladder (close stdin → wait → kill). Known pitfalls (§4.6): garbage lines on
//! stdout are skipped with a warn; unknown notifications are ignored; `npx`/`uvx`
//! are `.cmd` shims, which [`resolve_command`] finds via `PATHEXT` so one config
//! works on every platform (the old `.bat`/`.cmd` ban is gone — see its doc and
//! ADR 0007 §2); on Windows the process tree is killed by a Job Object
//! kill-on-close (orphaned `npx`→`node` children don't outlive app exit).
//!
//! Transport is decoupled from the process ([`McpConnection::over`] works over
//! any `AsyncRead`/`AsyncWrite`) — unit tests run the protocol on
//! `tokio::io::duplex` with no processes; [`McpClient::spawn`] adds subprocess
//! management (a monitor task with `kill`/`exited` tokens — the
//! `shared/api/managed.rs` pattern).
//!
//! The module's error texts are plain English (a technical layer, not localized;
//! UI statuses are localized by stage 3b).

use std::collections::{HashMap, VecDeque};
// Only the Windows command resolver needs it — an unconditional import is an
// unused-import error on other targets under `-D warnings`.
#[cfg(windows)]
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, oneshot};
use tokio_util::sync::CancellationToken;

/// Protocol version the client offers.
pub const PROTOCOL_VERSION: &str = "2025-11-25";

/// Timeout waiting for a reply to `initialize`/`tools/list` (startup requests).
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);
/// How long to wait for the server to exit after closing stdin (shutdown ladder).
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);

/// An MCP server tool (a snapshot from `tools/list`). Serializable: an approved
/// catalog is kept as a list of these in `mcp/<server>.json`
/// (docs/research/mcp-2026.md §9, F1).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpToolInfo {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// JSON Schema of the arguments object (`inputSchema`).
    #[serde(default)]
    pub input_schema: Value,
}

/// The result of `tools/call`: text content blocks joined into one string.
#[derive(Debug, Clone)]
pub struct McpCallResult {
    pub text: String,
    /// Image blocks the tool returned, in order (spec §9.10,
    /// docs/research/mcp-tool-images.md). Empty for every tool that returns none,
    /// which is every tool that existed before this was added.
    pub images: Vec<McpImage>,
    /// Tool execution error (`isError:true`) — the text is handed to the model
    /// as an error result, this is NOT a protocol error (spec tools §error handling).
    pub is_error: bool,
}

/// An image block from a tool result: base64 payload plus the MIME type the server
/// declared. Kept raw here — the client's job is to parse the protocol, and deciding
/// what is small enough or decodable belongs to the layer that owns the limits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpImage {
    pub mime: String,
    pub data: String,
}

/// How many image blocks one tool result may contribute: the one cap every producer of
/// tool images reads, so it lives with the image limits.
use crate::shared::config::MAX_TOOL_RESULT_IMAGES;

/// How many of a server's last stderr lines are kept (docs/research/mcp-2026.md F5).
const TAIL_LINES: usize = 40;
/// A kept line's length cap, in characters.
const TAIL_LINE_CHARS: usize = 300;

/// The last lines a server printed on stderr — what explains a failed start or a crash
/// (docs/research/mcp-2026.md F5). Measured before it existed: a server that died
/// saying `PROBE_TOKEN is not set` left the status `connection closed by the server`,
/// and the line itself was drained at `debug`, below the log's default filter, so it
/// was in neither place. Created by the caller and handed to [`McpClient::spawn`], so
/// the reason is readable even when the spawn or the handshake fails and no client
/// exists. Bounded: [`TAIL_LINES`] lines of at most [`TAIL_LINE_CHARS`] characters.
#[derive(Debug, Clone, Default)]
pub struct StderrTail(Arc<TailInner>);

#[derive(Debug, Default)]
struct TailInner {
    lines: std::sync::Mutex<VecDeque<String>>,
    /// Armed once stderr has been read to its end — or there was no stderr to read.
    drained: CancellationToken,
}

impl StderrTail {
    fn push(&self, line: &str) {
        let line: String = line.chars().take(TAIL_LINE_CHARS).collect();
        let mut lines = self.0.lines.lock().unwrap_or_else(PoisonError::into_inner);
        lines.push_back(line);
        while lines.len() > TAIL_LINES {
            lines.pop_front();
        }
    }

    fn close(&self) {
        self.0.drained.cancel();
    }

    /// Waits, at most `within`, for the drain to reach the end of stderr. Needed after
    /// a failure: the stdout EOF that ends a handshake can arrive before the stderr
    /// line that explains it has been read. A server that is still alive (a timed-out
    /// handshake) simply costs the wait.
    pub async fn settled(&self, within: Duration) {
        let _ = tokio::time::timeout(within, self.0.drained.cancelled()).await;
    }

    /// The kept lines, oldest first.
    pub fn lines(&self) -> Vec<String> {
        let lines = self.0.lines.lock().unwrap_or_else(PoisonError::into_inner);
        lines.iter().cloned().collect()
    }

    /// The line that explains a failure, if one does ([`stderr_cause`]).
    pub fn cause(&self) -> Option<String> {
        stderr_cause(&self.lines())
    }
}

/// Picks the line of a server's stderr tail that says why it failed. Servers are Node,
/// Python, Go, Rust programs and npm itself, and none of them ends on its reason, so the
/// last line is the wrong answer more often than not: Node closes with `Node.js v24…`
/// after the stack and the error object, Python's traceback ends on the exception but
/// npm closes with the path of its debug log. In order:
///
/// 1. **npm's own failure** (the package does not exist, the registry is unreachable):
///    the block opens with `npm error code <CODE>`, and the reason is the first of the
///    lines after it that is not one of its `syscall`/`errno`/`path`/`dest` fields.
/// 2. **the last exception header** — `Error: …`, `TypeError: …`,
///    `Error [ERR_MODULE_NOT_FOUND]: …`, `RuntimeError: …`, `pkg.mod.SomeError: …`,
///    `panic: …`, `ERROR: …`.
/// 3. **the last line that is not noise** — blank, a stack frame, a caret line, Node's
///    version line, npm's log pointer, a traceback header, a lone brace.
pub fn stderr_cause(lines: &[String]) -> Option<String> {
    npm_cause(lines)
        .or_else(|| lines.iter().rev().find(|l| is_error_header(l)))
        .or_else(|| lines.iter().rev().find(|l| !is_stderr_noise(l)))
        .map(|l| l.trim().to_string())
}

/// What follows npm's `npm error ` / `npm ERR! ` prefix, if the line has one.
fn npm_rest(line: &str) -> Option<&str> {
    let l = line.trim_start();
    l.strip_prefix("npm error ")
        .or_else(|| l.strip_prefix("npm ERR! "))
        .map(str::trim)
}

fn npm_cause(lines: &[String]) -> Option<&String> {
    let start = lines
        .iter()
        .rposition(|l| npm_rest(l).is_some_and(|r| r.starts_with("code ")))?;
    lines[start + 1..].iter().find(|l| {
        npm_rest(l).is_some_and(|r| {
            let field = r.split_whitespace().next().unwrap_or_default();
            !matches!(field, "syscall" | "errno" | "path" | "dest" | "code")
                && r.chars().any(char::is_alphabetic)
        })
    })
}

fn is_error_header(line: &str) -> bool {
    let Some((head, rest)) = line.trim_end().split_once(": ") else {
        return false;
    };
    if rest.trim().is_empty() {
        return false;
    }
    // Node names a code after the class: `Error [ERR_MODULE_NOT_FOUND]: …`.
    let class = head.split_once(" [").map_or(head, |(class, _)| class);
    if class.is_empty() || class.contains(char::is_whitespace) {
        return false;
    }
    let last = class.rsplit('.').next().unwrap_or(class);
    last.ends_with("Error")
        || last.ends_with("Exception")
        || last.eq_ignore_ascii_case("error")
        || matches!(class, "panic" | "fatal" | "FATAL")
}

fn is_stderr_noise(line: &str) -> bool {
    let t = line.trim();
    let indented = line.starts_with([' ', '\t']);
    t.is_empty()
        || (indented && t.starts_with("at "))
        || (indented && t.starts_with("File \""))
        || t.chars().all(|c| matches!(c, '^' | '~' | ' '))
        || t.starts_with("Node.js v")
        || t.contains("A complete log of this run can be found in")
        || t.starts_with("Traceback (most recent call last)")
        || matches!(t, "{" | "}" | "[" | "]")
}

/// The connection's shared writer: written to both by our own requests and by
/// the reader task (replies to `ping`/`-32601`).
type SharedWriter = Arc<Mutex<Box<dyn AsyncWrite + Send + Unpin>>>;
/// Requests awaiting a reply: id → the result sender (`Err` — the JSON-RPC error text).
type PendingMap = Arc<Mutex<HashMap<i64, oneshot::Sender<Result<Value, String>>>>>;

/// The transport half: a request→response channel over a reader/writer pair.
/// Responses are routed by `id` (oneshot); server requests are served in the
/// reader task (`ping` → an empty result, anything else → `-32601`),
/// notifications are ignored, non-JSON lines are skipped with a warn.
pub struct McpConnection {
    writer: SharedWriter,
    pending: PendingMap,
    next_id: AtomicI64,
    reader_task: tokio::task::JoinHandle<()>,
}

impl Drop for McpConnection {
    fn drop(&mut self) {
        self.reader_task.abort();
    }
}

impl McpConnection {
    /// A connection over an arbitrary pair of streams (for tests — `duplex`).
    pub fn over(
        reader: impl AsyncRead + Send + Unpin + 'static,
        writer: impl AsyncWrite + Send + Unpin + 'static,
    ) -> Self {
        let writer: SharedWriter = Arc::new(Mutex::new(Box::new(writer)));
        let pending: PendingMap = Arc::new(Mutex::new(HashMap::new()));
        let reader_task = tokio::spawn(read_loop(reader, writer.clone(), pending.clone()));
        Self {
            writer,
            pending,
            next_id: AtomicI64::new(1),
            reader_task,
        }
    }

    /// Sends a request and waits for a reply for at most `timeout`. On timeout
    /// sends `notifications/cancelled` (spec lifecycle §timeouts) and returns an
    /// error.
    pub async fn request(&self, method: &str, params: Value, timeout: Duration) -> Result<Value> {
        self.request_cancellable(method, params, timeout, None)
            .await
    }

    /// Like [`Self::request`], but is additionally interruptible by the `cancel`
    /// token (a user cancelling the turn, Esc): the server gets
    /// `notifications/cancelled` with a `reason`, the call returns an error. A
    /// late server reply is dropped as an unknown id.
    pub async fn request_cancellable(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
        cancel: Option<&CancellationToken>,
    ) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id, tx);

        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        self.send_line(&msg).await?;

        let cancelled = async {
            match cancel {
                Some(tok) => tok.cancelled().await,
                None => std::future::pending::<()>().await,
            }
        };
        let outcome = tokio::select! {
            res = tokio::time::timeout(timeout, rx) => res,
            _ = cancelled => {
                self.abandon_request(id, "cancelled").await;
                bail!("MCP {method}: call cancelled")
            }
        };
        match outcome {
            Ok(Ok(Ok(result))) => Ok(result),
            Ok(Ok(Err(rpc_err))) => bail!("MCP {method}: {rpc_err}"),
            // Channel closed: the reader task died (the server closed stdout / a broken stream).
            Ok(Err(_)) => bail!("MCP {method}: connection closed by the server"),
            Err(_) => {
                self.abandon_request(id, "timeout").await;
                bail!("MCP {method}: timed out after {}s", timeout.as_secs())
            }
        }
    }

    /// Drops the pending wait for request `id` and notifies the server of the
    /// cancellation (spec lifecycle §timeouts) — it may stop working; a reply, if
    /// one still arrives, is dropped as an unknown id.
    async fn abandon_request(&self, id: i64, reason: &str) {
        self.pending.lock().await.remove(&id);
        let cancel = json!({
            "jsonrpc": "2.0", "method": "notifications/cancelled",
            "params": { "requestId": id, "reason": reason }
        });
        let _ = self.send_line(&cancel).await;
    }

    /// The server's tool catalog (`tools/list`, paginated via `nextCursor`).
    pub async fn list_tools(&self) -> Result<Vec<McpToolInfo>> {
        let mut tools = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let params = match &cursor {
                Some(c) => json!({ "cursor": c }),
                None => json!({}),
            };
            let page = self
                .request("tools/list", params, HANDSHAKE_TIMEOUT)
                .await?;
            for t in page
                .get("tools")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                tools.push(McpToolInfo {
                    name: t
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    description: t
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    input_schema: t
                        .get("inputSchema")
                        .cloned()
                        .unwrap_or_else(|| json!({ "type": "object" })),
                });
            }
            cursor = page
                .get("nextCursor")
                .and_then(Value::as_str)
                .map(str::to_string);
            if cursor.is_none() {
                return Ok(tools);
            }
        }
    }

    /// Calls a tool; the result is rendered by [`parse_call_result`]. `cancel` — a
    /// user cancelling the turn (the server gets `notifications/cancelled`).
    pub async fn call_tool(
        &self,
        name: &str,
        arguments: Value,
        timeout: Duration,
        cancel: Option<&CancellationToken>,
    ) -> Result<McpCallResult> {
        let result = self
            .request_cancellable(
                "tools/call",
                json!({ "name": name, "arguments": arguments }),
                timeout,
                cancel,
            )
            .await?;
        Ok(parse_call_result(&result))
    }

    /// Sends a notification (no id, no waiting for a reply).
    pub async fn notify(&self, method: &str, params: Value) -> Result<()> {
        self.send_line(&json!({ "jsonrpc": "2.0", "method": method, "params": params }))
            .await
    }

    async fn send_line(&self, msg: &Value) -> Result<()> {
        let mut line = serde_json::to_string(msg)?;
        line.push('\n');
        let mut w = self.writer.lock().await;
        w.write_all(line.as_bytes()).await?;
        w.flush().await?;
        Ok(())
    }
}

/// Renders a `tools/call` result for the model: text blocks joined by newlines,
/// image blocks kept (up to [`MAX_TOOL_RESULT_IMAGES`], the rest stated), an embedded
/// resource as its text under its URI, a resource link as a line naming it, and
/// `structuredContent` as compact JSON **when no text block carries it** — the spec
/// asks a server to put the serialization in a text block too, and most do, so
/// appending it always would send the same data twice (docs/research/mcp-2026.md
/// F1–F3). Every other block type keeps a placeholder: dropping it silently would let
/// the model read the result as complete.
///
/// The markers are English: the protocol layer has no `Locale`, the same position as
/// the image cap's line below.
pub fn parse_call_result(result: &Value) -> McpCallResult {
    let mut text = String::new();
    let mut images: Vec<McpImage> = Vec::new();
    let mut dropped = 0usize;
    let mut saw_text = false;
    let push_line = |text: &mut String, line: &str| {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(line);
    };
    for block in result
        .get("content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        match block.get("type").and_then(Value::as_str) {
            Some("text") => {
                saw_text = true;
                push_line(
                    &mut text,
                    block
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or_default(),
                )
            }
            Some("resource") => push_line(&mut text, &render_resource(block)),
            Some("resource_link") => push_line(&mut text, &render_resource_link(block)),
            // An image the model can actually be shown (spec §9.10). A block missing
            // its payload or MIME type is not an image we can send anywhere, so it
            // keeps the placeholder rather than becoming a broken attachment.
            Some("image") => match (
                block.get("data").and_then(Value::as_str),
                block.get("mimeType").and_then(Value::as_str),
            ) {
                (Some(data), Some(mime)) if !data.is_empty() => {
                    if images.len() < MAX_TOOL_RESULT_IMAGES {
                        images.push(McpImage {
                            mime: mime.to_string(),
                            data: data.to_string(),
                        });
                    } else {
                        dropped += 1;
                    }
                }
                _ => push_line(&mut text, "[image content omitted]"),
            },
            // Audio stays a placeholder: nothing downstream can carry it, and
            // saying so is better than dropping it silently.
            Some(other) => push_line(&mut text, &format!("[{other} content omitted]")),
            None => {}
        }
    }
    if !saw_text && let Some(structured) = result.get("structuredContent").filter(|v| !v.is_null())
    {
        // A result that is structured only — measured: the model received an empty
        // string, and the tool's whole answer with it (docs/research/mcp-2026.md §3.3).
        push_line(&mut text, &structured.to_string());
    }
    if dropped > 0 {
        // The cap is stated, never silent — otherwise the model reads the result as
        // complete and answers about images it was never shown. Stating it is not
        // enough on its own: measured (docs/journal/tools.md), naming a withholding
        // without telling the model what to do about it leaves it describing the
        // picture anyway, so this carries the same directive clause as the localized
        // members of the family. English here because the protocol layer has no
        // `Locale` — the rest of this parser's markers are in the same position.
        push_line(
            &mut text,
            &format!(
                "[{dropped} more image(s) were returned but not included: at most \
                 {MAX_TOOL_RESULT_IMAGES} images per tool result. You have not seen \
                 them — do not describe what they show; say that you cannot see them.]"
            ),
        );
    }
    McpCallResult {
        text,
        images,
        is_error: result
            .get("isError")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

/// An embedded resource (`{"type":"resource","resource":{uri, mimeType, text|blob}}`):
/// a text resource is its text under a `[resource <uri>]` line — the URI is what lets
/// the model say where a fact came from, and what keeps several resources in one
/// result apart; a binary one is a line naming it and saying its content is not
/// included (docs/research/mcp-2026.md F1). A binary image is deliberately not turned
/// into an image: the image path has its own cap and switch (spec §9.10).
fn render_resource(block: &Value) -> String {
    let res = block.get("resource").unwrap_or(&Value::Null);
    let field = |k: &str| res.get(k).and_then(Value::as_str);
    let label = match field("uri") {
        Some(uri) => format!("resource {uri}"),
        None => "resource".to_string(),
    };
    if let Some(body) = field("text") {
        return format!("[{label}]\n{body}");
    }
    match field("blob") {
        Some(blob) => {
            let mut what = Vec::new();
            if let Some(mime) = field("mimeType") {
                what.push(mime.to_string());
            }
            what.push(format!("{} bytes", base64_decoded_len(blob)));
            format!(
                "[{label} ({}): binary content, not included]",
                what.join(", ")
            )
        }
        None => "[resource content omitted]".to_string(),
    }
}

/// A resource link (`{"type":"resource_link", uri, name, mimeType, description}`): a
/// sentence that says what it is **and that its content is not here**, so the model
/// neither takes the link for the content nor keeps calling for content that will not
/// come — this client is tools-only and cannot read it (docs/research/mcp-2026.md F2).
///
/// A plain sentence, not a bracketed marker: measured (§5 F2 there), Gemini 3.5 Flash
/// could not repeat the address out of `[… report.md <file:///…> …]` — 0 of 8, cut at
/// `file:` or answered with the name — and repeated it from this form 8 of 8, as
/// Gemma 4 31B did from both.
fn render_resource_link(block: &Value) -> String {
    let field = |k: &str| {
        block
            .get(k)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    };
    let Some(uri) = field("uri") else {
        return "[resource_link content omitted]".to_string();
    };
    let mut line = match field("name") {
        Some(name) => format!("A link to the resource {name} at {uri}"),
        None => format!("A link to a resource at {uri}"),
    };
    if let Some(mime) = field("mimeType") {
        line.push_str(&format!(" ({mime})"));
    }
    if let Some(description) = field("description") {
        line.push_str(" — ");
        line.push_str(description.trim_end_matches('.'));
    }
    line.push_str(". Its content is not included.");
    line
}

/// The decoded size of a base64 payload, without decoding it.
fn base64_decoded_len(b64: &str) -> usize {
    let s = b64.trim_end();
    let padding = s.bytes().rev().take_while(|&b| b == b'=').count().min(2);
    (s.len() / 4 * 3).saturating_sub(padding)
}

/// The reader loop: line → JSON → routing (a reply / a server request / a notification).
async fn read_loop(
    reader: impl AsyncRead + Send + Unpin + 'static,
    writer: SharedWriter,
    pending: PendingMap,
) {
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if line.trim().is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => {
                // Pitfall §4.6: servers print banners/logs to stdout — skip the
                // line without tearing down the connection.
                tracing::warn!(line = %clip_line(&line), "MCP: non-JSON line on stdout, skipped");
                continue;
            }
        };
        let id = msg.get("id");
        let has_method = msg.get("method").is_some();
        match (id, has_method) {
            // A reply to our request.
            (Some(id_v), false) => deliver_reply(id_v, &msg, &pending).await,
            // A server request to us: reply to ping, everything else —
            // method-not-found (staying silent would hang a well-behaved server).
            (Some(id_v), true) => answer_server_request(id_v, &msg, &writer).await,
            // A server notification — ignored in the tools-only subset
            // (list_changed — groundwork for stage 3: re-listing the catalog).
            (None, true) => {}
            _ => {}
        }
    }
    // The stream is closed: wake every waiter with an error (the oneshot closes on drop).
    pending.lock().await.clear();
}

/// Routes a server reply to the request waiting on its id; a reply nobody is
/// waiting for (or with a non-numeric id) is dropped.
async fn deliver_reply(id_v: &Value, msg: &Value, pending: &PendingMap) {
    let Some(id) = id_v.as_i64() else { return };
    if let Some(tx) = pending.lock().await.remove(&id) {
        let outcome = match msg.get("error") {
            Some(e) => Err(e
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("error with no description")
                .to_string()),
            None => Ok(msg.get("result").cloned().unwrap_or(Value::Null)),
        };
        let _ = tx.send(outcome);
    }
}

/// Answers a server→client request: an empty result for `ping`, `-32601`
/// (method not found) for anything else, with [`unsupported_request_message`].
async fn answer_server_request(id_v: &Value, msg: &Value, writer: &SharedWriter) {
    let method = msg["method"].as_str().unwrap_or_default();
    let reply = if method == "ping" {
        json!({ "jsonrpc": "2.0", "id": id_v, "result": {} })
    } else {
        json!({ "jsonrpc": "2.0", "id": id_v,
                "error": { "code": -32601, "message": unsupported_request_message(method) } })
    };
    let mut line = reply.to_string();
    line.push('\n');
    let mut w = writer.lock().await;
    let _ = w.write_all(line.as_bytes()).await;
    let _ = w.flush().await;
}

/// The `-32601` message for a server request this client does not serve. **The model
/// reads it**: measured, a server whose tool asked for input (`elicitation/create`)
/// propagated our reply verbatim as the `tools/call` error, and the old
/// `method not found` read as "there is no such tool" (docs/research/mcp-2026.md §3.4,
/// F4). So it names the method, says why, and closes the door on a retry (lessons §4).
/// A server can send these whatever capabilities we declare — the probe's did.
fn unsupported_request_message(method: &str) -> String {
    let why = if method.starts_with("elicitation/") {
        "this client cannot ask the user for input"
    } else if method.starts_with("sampling/") {
        "this client does not run a model on a server's behalf"
    } else {
        "this client implements only tools"
    };
    format!(
        "mindfork does not support {method}: {why}, and calling the tool again will not change that"
    )
}

/// The first 200 bytes of a line, for the log — cut at a character boundary: a byte
/// index inside a multi-byte character panics, and a server's stderr in Cyrillic would
/// have killed the drain task, after which the unread pipe fills and blocks the server.
fn clip_line(s: &str) -> &str {
    &s[..s.floor_char_boundary(200)]
}

/// Whether a server id is a valid slug (`[a-z0-9-]`, 1..=32): it is part of the
/// tool id `mcp__<id>__<tool>` and the host's slot key. Lives here rather than in
/// the host because the settings screen validates it before committing an edit —
/// an invalid id creates no slot at all, so the server would otherwise silently
/// vanish from the status list (docs/history/mcp-server-editor.md F8).
pub fn valid_server_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 32
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Whether a child environment variable name is one we can carry: POSIX-shaped
/// (`[A-Za-z0-9_]`, not starting with a digit). The restriction is what keeps the
/// flat variable-list settings row parseable and the `mcp-<server>-<VAR>`
/// secret storage name unambiguous — only the server id may contain `-`
/// (docs/history/mcp-server-editor.md §9.4).
pub fn valid_env_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Resolves a server command the way a shell would, so **one config works on
/// every platform** (`"command": "npx"` rather than `cmd /c npx …` on Windows).
///
/// Why this is needed at all: `cmd.exe` completes a bare name using `PATHEXT`,
/// and **Rust does not** — measured, `Command::new("npx")` is `NotFound` on
/// Windows while `Command::new("npx.cmd")` spawns fine. That single difference
/// is what used to force a platform-specific config.
///
/// Why spawning the resolved `.cmd` directly is safe — and safer than the
/// `cmd /c` we used to require: CVE-2024-24576 ("BatBadBut") was fixed in
/// `std` as of Rust 1.77.2, which escapes batch-file arguments and **refuses**
/// the ones it cannot escape (measured: `a"b`, `%CD%` and `a&whoami` are
/// escaped, an embedded newline is rejected with `InvalidInput`). Routing
/// through `cmd /c` instead hands the arguments to `cmd.exe`, which re-parses
/// them *outside* that protection. So the old `.bat`/`.cmd` ban added no safety
/// over `std` while pushing users onto the worse path — see ADR 0007 §2.
///
/// A no-op on unix, where `Command` already does the `PATH` lookup itself and
/// there is no extension to complete. Returns `None` when nothing matched — the
/// caller then spawns the command as written, so the OS produces the error.
#[cfg(windows)]
pub fn resolve_command(command: &str) -> Option<std::path::PathBuf> {
    let exts: Vec<String> = std::env::var("PATHEXT")
        .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into())
        .split(';')
        .filter(|e| !e.is_empty())
        .map(|e| e.to_ascii_lowercase())
        .collect();
    let dirs: Vec<std::path::PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    resolve_in(command, &dirs, &exts)
}

/// The pure core of [`resolve_command`]: the environment is a parameter, so the
/// rule can be tested without touching the process's own `PATH`.
///
/// **A bare name is never taken as-is** — that is the whole subtlety, and it was
/// caught by a live run rather than by reasoning: npm ships *both*
/// `npx` (a Unix shell script) and `npx.cmd` next to each other, so accepting
/// the extensionless file spawns something Windows cannot execute
/// (`os error 193: not a valid Win32 application`). `cmd.exe` only ever
/// completes a bare name from `PATHEXT`; a name that already carries an
/// extension is tried as written first, then still completed (so `my.tool`
/// can reach `my.tool.exe`).
#[cfg(windows)]
fn resolve_in(
    command: &str,
    dirs: &[std::path::PathBuf],
    exts: &[String],
) -> Option<std::path::PathBuf> {
    let cmd = command.trim();
    if cmd.is_empty() {
        return None;
    }
    let has_ext = Path::new(cmd).extension().is_some();
    let candidates = |dir: &Path| -> Option<std::path::PathBuf> {
        let base = dir.join(cmd);
        has_ext
            .then(|| base.clone())
            .into_iter()
            .chain(exts.iter().map(|ext| {
                let mut s = base.clone().into_os_string();
                s.push(ext);
                std::path::PathBuf::from(s)
            }))
            .find(|p| p.is_file())
    };
    // A command with a path in it is not searched on `PATH` — only completed,
    // exactly like a shell.
    if cmd.contains(['/', '\\']) || Path::new(cmd).is_absolute() {
        return candidates(Path::new(""));
    }
    dirs.iter().find_map(|dir| candidates(dir))
}

/// On unix `Command` performs the `PATH` lookup itself — nothing to resolve.
#[cfg(not(windows))]
pub fn resolve_command(_command: &str) -> Option<std::path::PathBuf> {
    None
}

/// An MCP client over a subprocess: spawn + handshake + tools methods + shutdown.
/// The transport (`Arc<McpConnection>`) is exposed outward ([`Self::conn`]) —
/// held by the `McpTool` tool wrappers; the client itself anchors the process
/// lifecycle. `Drop` arms `kill`: the monitor task (owner of [`Child`]) gives the
/// server a grace period to exit on its own (stdin closes when the connection is
/// dropped) and then kills it.
pub struct McpClient {
    conn: Arc<McpConnection>,
    /// Armed on `drop`/`shutdown`: the monitor task terminates the process.
    kill: CancellationToken,
    /// Armed by the monitor task once the process has exited (on its own or after kill).
    exited: CancellationToken,
    /// The server's name/version from `initialize` (diagnostics).
    pub server_info: String,
    /// The protocol version confirmed by the server.
    pub protocol_version: String,
}

impl Drop for McpClient {
    fn drop(&mut self) {
        // The monitor task owns `Child`; signal it to terminate the process. Our
        // Arc to the connection is dropped right after (the field) — if no tool
        // holders remain, stdin closes and the server gets a chance to exit on
        // its own during the grace period.
        self.kill.cancel();
    }
}

impl McpClient {
    /// Spawns the server and runs the handshake. `program`/`args` — the server
    /// command (on Windows, spawn `npx` and other `.cmd`-shims as `cmd /c npx …`
    /// — see pitfall §4.6; `.bat`/`.cmd` themselves are forbidden — BatBadBut).
    /// `envs` — already **resolved** child environment-variable pairs (the
    /// caller — `McpManager` — expands source names into values). The server's
    /// stderr is drained into the file log (`debug`) and into `stderr`, which the
    /// caller reads when something fails ([`StderrTail`]).
    pub async fn spawn(
        program: &str,
        args: &[String],
        envs: &[(String, String)],
        stderr: &StderrTail,
    ) -> Result<Self> {
        // Resolve the way a shell would, so the same config works on every
        // platform (see `resolve_command`). Unresolved — spawn as written and
        // let the OS produce the error.
        let resolved = resolve_command(program);
        let mut cmd = match &resolved {
            Some(path) => Command::new(path),
            None => Command::new(program),
        };
        cmd.args(args)
            .envs(envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            // No console window (CREATE_NO_WINDOW); the child process doesn't
            // inherit the TUI's Ctrl+C group.
            cmd.creation_flags(0x0800_0000);
        }
        // Nothing was launched, so there is no stderr to wait for.
        let spawned = cmd.spawn().inspect_err(|_| stderr.close());
        let mut child = spawned.with_context(|| match &resolved {
            // Name what was actually launched: with `npx` resolving to
            // `npx.cmd`, "launching npx" would hide which file failed.
            Some(p) if p.as_os_str() != program => {
                format!("launching MCP server: {program} ({})", p.display())
            }
            _ => format!("launching MCP server: {program}"),
        })?;

        // The process tree (`cmd /c npx` → node) goes into a kill-on-close Job
        // Object: the handle lives in the monitor task; closing it (a clean exit
        // or an app crash) kills the whole tree — orphans don't outlive exit.
        // Windows only.
        let job = crate::shared::proc::TreeGuard::assign(&child);

        let stdout = child.stdout.take().expect("stdout piped");
        let stdin = child.stdin.take().expect("stdin piped");
        // stderr — free-form server logs (spec transports); drain continuously,
        // otherwise a filled pipe would block the server mid-write. Read as bytes and
        // decoded lossily: `lines()` ends at the first invalid UTF-8, and a Windows
        // program printing in its console code page would have stopped the drain —
        // and then the server, once the pipe filled.
        match child.stderr.take() {
            Some(pipe) => {
                let tail = stderr.clone();
                tokio::spawn(async move {
                    let mut reader = BufReader::new(pipe);
                    let mut buf = Vec::new();
                    loop {
                        buf.clear();
                        match reader.read_until(b'\n', &mut buf).await {
                            Ok(0) | Err(_) => break,
                            Ok(_) => {
                                let line = String::from_utf8_lossy(&buf);
                                let line = line.trim_end_matches(['\n', '\r']);
                                tracing::debug!(line = %clip_line(line), "MCP stderr");
                                tail.push(line);
                            }
                        }
                    }
                    tail.close();
                });
            }
            None => stderr.close(),
        }

        // The monitor task owns Child (and the Job handle) — the managed.rs pattern.
        let kill = CancellationToken::new();
        let exited = CancellationToken::new();
        spawn_monitor(child, job, kill.clone(), exited.clone());

        let conn = Arc::new(McpConnection::over(stdout, stdin));
        let init = conn
            .request(
                "initialize",
                json!({
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": {},
                    "clientInfo": {
                        "name": "mindfork",
                        "version": env!("CARGO_PKG_VERSION"),
                    }
                }),
                HANDSHAKE_TIMEOUT,
            )
            .await?;
        // We accept any counterpart version: the tools subset has been
        // wire-stable since 2024-11-05 (the probe's decision, confirmed against
        // a live server).
        let protocol_version = init
            .get("protocolVersion")
            .and_then(Value::as_str)
            .unwrap_or("?")
            .to_string();
        let server_info = init
            .get("serverInfo")
            .map(|si| {
                format!(
                    "{} {}",
                    si.get("name").and_then(Value::as_str).unwrap_or("?"),
                    si.get("version").and_then(Value::as_str).unwrap_or("?")
                )
            })
            .unwrap_or_else(|| "?".into());
        conn.notify("notifications/initialized", json!({})).await?;

        Ok(Self {
            conn,
            kill,
            exited,
            server_info,
            protocol_version,
        })
    }

    /// The connection's shared transport (held by the `McpTool` wrappers).
    pub fn conn(&self) -> Arc<McpConnection> {
        self.conn.clone()
    }

    /// A "server process has exited" signal — for `McpManager`'s monitor
    /// (restart budget / `Disconnected` status).
    pub fn exited(&self) -> CancellationToken {
        self.exited.clone()
    }

    /// The server's tool catalog (see [`McpConnection::list_tools`]).
    pub async fn list_tools(&self) -> Result<Vec<McpToolInfo>> {
        self.conn.list_tools().await
    }

    /// A clean shutdown: dropping the client closes stdin (our connection Arc)
    /// and arms `kill`; the monitor gives the server a grace period to exit on
    /// its own and then kills it. Returns once the process has actually exited.
    pub async fn shutdown(self) {
        let exited = self.exited.clone();
        drop(self); // Drop: kill.cancel() + drop the connection Arc (stdin closes)
        exited.cancelled().await;
    }
}

/// The server process's monitor task: waits for it to exit (arms `exited`) or
/// for the `kill` signal (a grace period for a self-initiated exit after
/// closing stdin → `start_kill`). Owns [`Child`] and the Job handle
/// ([`crate::shared::proc::TreeGuard`]) — `kill_on_drop` and kill-on-close finish off the
/// process/tree even if the runtime drops the task.
fn spawn_monitor(
    mut child: Child,
    job: crate::shared::proc::TreeGuard,
    kill: CancellationToken,
    exited: CancellationToken,
) {
    tokio::spawn(async move {
        // The Job handle lives until the end of the task: its closure (after
        // the child has already exited) finishes off the whole process tree
        // via kill-on-close (Windows; a no-op stub on other OSes). Binding it
        // instead of `drop(job)` at the end — on unix the stub has no Drop,
        // and an explicit drop would trip clippy::drop_non_drop.
        let _job = job;
        tokio::select! {
            status = child.wait() => {
                match status {
                    Ok(s) => tracing::warn!(status = ?s, "MCP server exited on its own"),
                    Err(e) => tracing::warn!(error = %e, "error waiting for the MCP server"),
                }
            }
            _ = kill.cancelled() => {
                // stdin closes when the connection drops (may lag `kill` by an
                // instant) — a grace period for a clean exit, then kill.
                if tokio::time::timeout(SHUTDOWN_GRACE, child.wait()).await.is_err() {
                    let _ = child.start_kill();
                    let _ = child.wait().await;
                }
            }
        }
        exited.cancel();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncBufReadExt, BufReader};

    #[test]
    fn env_variable_name_rule() {
        // POSIX-shaped, and no `-`: the storage name `mcp-<server>-<VAR>` has to
        // stay unambiguous, and the flat variable-list row parseable.
        assert!(valid_env_name("GITHUB_TOKEN"));
        assert!(valid_env_name("a1"));
        assert!(!valid_env_name(""));
        assert!(!valid_env_name("1A"));
        assert!(!valid_env_name("has-dash"));
        assert!(!valid_env_name("has space"));
    }

    /// A scripted fake server over duplex: a closure decides the reply to
    /// each request. Returns the client's connection + the fake's
    /// JoinHandle (for assertions inside it).
    fn fake_server<F>(script: F) -> (McpConnection, tokio::task::JoinHandle<Vec<Value>>)
    where
        F: Fn(&Value) -> Option<Value> + Send + 'static,
    {
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let (client_r, client_w) = tokio::io::split(client_io);
        let (server_r, mut server_w) = tokio::io::split(server_io);
        let handle = tokio::spawn(async move {
            let mut received = Vec::new();
            let mut lines = BufReader::new(server_r).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let msg: Value = match serde_json::from_str(&line) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                received.push(msg.clone());
                if let Some(reply) = script(&msg) {
                    let mut out = reply.to_string();
                    out.push('\n');
                    if server_w.write_all(out.as_bytes()).await.is_err() {
                        break;
                    }
                    let _ = server_w.flush().await;
                }
            }
            received
        });
        (McpConnection::over(client_r, client_w), handle)
    }

    /// The standard script: initialize/tools/list/tools/call.
    fn scripted(msg: &Value) -> Option<Value> {
        let id = msg.get("id")?.clone();
        match msg["method"].as_str()? {
            "initialize" => Some(json!({ "jsonrpc": "2.0", "id": id, "result": {
                "protocolVersion": "2025-06-18",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "fake", "version": "0.1" }
            }})),
            "tools/list" => {
                // Two pages: pagination via nextCursor.
                let params = msg.get("params").cloned().unwrap_or(json!({}));
                if params.get("cursor").is_none() {
                    Some(json!({ "jsonrpc": "2.0", "id": id, "result": {
                        "tools": [{ "name": "echo", "description": "Echo text",
                                    "inputSchema": { "type": "object" } }],
                        "nextCursor": "p2"
                    }}))
                } else {
                    Some(json!({ "jsonrpc": "2.0", "id": id, "result": {
                        "tools": [{ "name": "add", "description": "Add numbers",
                                    "inputSchema": { "type": "object" } }]
                    }}))
                }
            }
            "tools/call" => Some(json!({ "jsonrpc": "2.0", "id": id, "result": {
                "content": [ { "type": "text", "text": "hello" },
                             { "type": "image", "data": "…", "mimeType": "image/png" } ],
                "isError": false
            }})),
            _ => None,
        }
    }

    async fn handshake(conn: &McpConnection) -> Value {
        let init = conn
            .request(
                "initialize",
                json!({ "protocolVersion": PROTOCOL_VERSION, "capabilities": {},
                        "clientInfo": { "name": "t", "version": "0" } }),
                Duration::from_secs(2),
            )
            .await
            .unwrap();
        conn.notify("notifications/initialized", json!({}))
            .await
            .unwrap();
        init
    }

    #[tokio::test]
    async fn handshake_lists_and_calls_over_duplex() {
        let (conn, _fake) = fake_server(scripted);
        let init = handshake(&conn).await;
        // The counterpart's version (different from ours) is accepted.
        assert_eq!(init["protocolVersion"], "2025-06-18");

        // Pagination: two pages are stitched together.
        let p1 = conn
            .request("tools/list", json!({}), Duration::from_secs(2))
            .await
            .unwrap();
        assert_eq!(p1["nextCursor"], "p2");
        let p2 = conn
            .request(
                "tools/list",
                json!({ "cursor": "p2" }),
                Duration::from_secs(2),
            )
            .await
            .unwrap();
        assert!(p2.get("nextCursor").is_none());

        // A call: text is concatenated, image → the client level adds the
        // placeholder (here — the raw result).
        let call = conn
            .request(
                "tools/call",
                json!({ "name": "echo", "arguments": { "text": "hi" } }),
                Duration::from_secs(2),
            )
            .await
            .unwrap();
        assert_eq!(call["content"][0]["text"], "hello");
    }

    #[tokio::test]
    async fn garbage_line_then_valid_response() {
        // A direct duplex: the server prints a banner, then a valid reply.
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let (client_r, client_w) = tokio::io::split(client_io);
        let (server_r, mut server_w) = tokio::io::split(server_io);
        tokio::spawn(async move {
            let mut lines = BufReader::new(server_r).lines();
            let Ok(Some(line)) = lines.next_line().await else {
                return;
            };
            let msg: Value = serde_json::from_str(&line).unwrap();
            let id = msg["id"].clone();
            server_w
                .write_all(b"Starting fake MCP server v1.0!\n")
                .await
                .unwrap();
            let reply = json!({ "jsonrpc": "2.0", "id": id, "result": { "ok": true } });
            server_w
                .write_all(format!("{reply}\n").as_bytes())
                .await
                .unwrap();
        });
        let conn = McpConnection::over(client_r, client_w);
        let r = conn
            .request("x", json!({}), Duration::from_secs(2))
            .await
            .unwrap();
        assert_eq!(r["ok"], true);
    }

    #[tokio::test]
    async fn answers_ping_and_rejects_unknown_server_requests() {
        // The server sends us a ping and a sampling request; check the client side's replies.
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let (client_r, client_w) = tokio::io::split(client_io);
        let (server_r, mut server_w) = tokio::io::split(server_io);
        let _conn = McpConnection::over(client_r, client_w);

        let ping = json!({ "jsonrpc": "2.0", "id": 100, "method": "ping" });
        let sampling = json!({ "jsonrpc": "2.0", "id": 101, "method": "sampling/createMessage", "params": {} });
        server_w
            .write_all(format!("{ping}\n{sampling}\n").as_bytes())
            .await
            .unwrap();

        let mut lines = BufReader::new(server_r).lines();
        let pong: Value = serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(pong["id"], 100);
        assert!(pong.get("result").is_some(), "ping → empty result");
        let mnf: Value = serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(mnf["id"], 101);
        assert_eq!(mnf["error"]["code"], -32601);
        // The message is what the model reads when a server propagates it (F4).
        let text = mnf["error"]["message"].as_str().unwrap();
        assert!(text.contains("sampling/createMessage"), "{text}");
    }

    #[tokio::test]
    async fn timeout_sends_cancelled_notification() {
        // The fake stays silent on tools/call → the client times out and sends cancelled.
        let (conn, fake) = fake_server(|msg| {
            let id = msg.get("id")?.clone();
            (msg["method"].as_str()? != "tools/call")
                .then(|| json!({ "jsonrpc": "2.0", "id": id, "result": {} }))
        });
        let err = conn
            .request(
                "tools/call",
                json!({ "name": "slow" }),
                Duration::from_millis(100),
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("timed out"), "{err}");
        drop(conn); // close the stream → the fake returns what it received
        let received = fake.await.unwrap();
        assert!(
            received
                .iter()
                .any(|m| m["method"] == "notifications/cancelled"
                    && m["params"]["reason"] == "timeout"),
            "no notifications/cancelled: {received:?}"
        );
    }

    #[tokio::test]
    async fn cancel_sends_cancelled_notification() {
        // The fake stays silent on tools/call → cancelling via the token
        // interrupts the call and sends notifications/cancelled with
        // reason=cancelled (the user's Esc).
        let (conn, fake) = fake_server(|msg| {
            let id = msg.get("id")?.clone();
            (msg["method"].as_str()? != "tools/call")
                .then(|| json!({ "jsonrpc": "2.0", "id": id, "result": {} }))
        });
        let cancel = CancellationToken::new();
        let tok = cancel.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            tok.cancel();
        });
        let err = conn
            .call_tool("slow", json!({}), Duration::from_secs(30), Some(&cancel))
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("cancelled"), "{err}");
        drop(conn);
        let received = fake.await.unwrap();
        assert!(
            received
                .iter()
                .any(|m| m["method"] == "notifications/cancelled"
                    && m["params"]["reason"] == "cancelled"),
            "no notifications/cancelled: {received:?}"
        );
    }

    #[tokio::test]
    async fn call_tool_joins_text_and_carries_images() {
        // Text blocks are concatenated; an image block is **kept** (spec §9.10) rather
        // than collapsed into the placeholder it used to become.
        let (conn, _fake) = fake_server(scripted);
        let res = conn
            .call_tool(
                "echo",
                json!({ "text": "hi" }),
                Duration::from_secs(2),
                None,
            )
            .await
            .unwrap();
        assert_eq!(res.text, "hello", "the image leaves no placeholder behind");
        assert_eq!(
            res.images,
            vec![McpImage {
                mime: "image/png".into(),
                data: "…".into(),
            }]
        );
        assert!(!res.is_error);
    }

    /// The blocks nothing downstream can carry, and the malformed ones, still say so —
    /// dropping them silently would let the model read the result as complete.
    #[tokio::test]
    async fn audio_and_broken_image_blocks_keep_their_placeholder() {
        let (conn, _fake) = fake_server(|msg| {
            let id = msg.get("id").cloned().unwrap_or(json!(1));
            match msg["method"].as_str().unwrap_or_default() {
                "initialize" => Some(json!({ "jsonrpc": "2.0", "id": id, "result": {
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "fake", "version": "0.1" }
                }})),
                "tools/call" => Some(json!({ "jsonrpc": "2.0", "id": id, "result": {
                    "content": [
                        { "type": "audio", "data": "…", "mimeType": "audio/wav" },
                        // An image block with no payload is not an image we can send.
                        { "type": "image", "mimeType": "image/png" },
                    ],
                    "isError": false
                }})),
                _ => None,
            }
        });
        let res = conn
            .call_tool("t", json!({}), Duration::from_secs(2), None)
            .await
            .unwrap();
        assert!(res.images.is_empty());
        assert!(res.text.contains("[audio content omitted]"), "{}", res.text);
        assert!(res.text.contains("[image content omitted]"), "{}", res.text);
    }

    /// The per-result cap is stated, never silent: a model told "4 images" about a reply
    /// that carried fifty would answer about pictures it was never shown (fork F2).
    #[tokio::test]
    async fn the_image_cap_drops_the_extras_and_says_so() {
        let (conn, _fake) = fake_server(|msg| {
            let id = msg.get("id").cloned().unwrap_or(json!(1));
            match msg["method"].as_str().unwrap_or_default() {
                "initialize" => Some(json!({ "jsonrpc": "2.0", "id": id, "result": {
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "fake", "version": "0.1" }
                }})),
                "tools/call" => {
                    let blocks: Vec<_> = (0..MAX_TOOL_RESULT_IMAGES + 3)
                        .map(|i| {
                            json!({ "type": "image", "data": format!("d{i}"),
                                         "mimeType": "image/png" })
                        })
                        .collect();
                    Some(json!({ "jsonrpc": "2.0", "id": id, "result": {
                        "content": blocks, "isError": false
                    }}))
                }
                _ => None,
            }
        });
        let res = conn
            .call_tool("t", json!({}), Duration::from_secs(2), None)
            .await
            .unwrap();
        assert_eq!(res.images.len(), MAX_TOOL_RESULT_IMAGES);
        // The ones kept are the first ones, in order.
        assert_eq!(res.images[0].data, "d0");
        assert_eq!(res.images[MAX_TOOL_RESULT_IMAGES - 1].data, "d3");
        assert!(
            res.text.contains('3'),
            "the count of dropped ones: {}",
            res.text
        );
        assert!(res.text.contains("not included"), "{}", res.text);
    }

    #[test]
    fn batch_commands_are_forbidden() {
        // BatBadBut (CVE-2024-24576): .bat/.cmd as a server command are
        // forbidden, including with a path and any letter case; `cmd` (the
        // shell for npx) and exe are allowed.
        // The resolver replaced the ban (ADR 0007 §2): a `.cmd` is what `npx`
        // legitimately resolves to on Windows, and `std` escapes its arguments.
        assert!(resolve_command("").is_none());
        assert!(resolve_command("definitely-not-a-real-program-xyz").is_none());
    }

    #[tokio::test]
    async fn spawn_reports_which_file_it_failed_to_launch() {
        // A `.cmd` is no longer refused up front (ADR 0007 §2, revisited); a
        // missing program fails at the OS, and the message has to name it —
        // with `npx` resolving to `npx.cmd`, "launching npx" would hide which
        // file was actually tried.
        let err = match McpClient::spawn(
            "definitely-not-a-real-program-xyz",
            &[],
            &[],
            &StderrTail::default(),
        )
        .await
        {
            Ok(_) => panic!("a nonexistent program should not spawn"),
            Err(e) => format!("{e:#}"),
        };
        assert!(err.contains("definitely-not-a-real-program-xyz"), "{err}");
    }

    /// The whole point of the resolver: a config written once works on every
    /// platform. On Windows `Command::new("cmd")` finds nothing without
    /// `PATHEXT` completion — that gap is what used to force `cmd /c npx …`.
    #[cfg(windows)]
    #[test]
    fn resolve_completes_pathext_on_windows() {
        let resolved = resolve_command("cmd").expect("cmd.exe is on PATH");
        assert_eq!(
            resolved.extension().map(|e| e.to_ascii_lowercase()),
            Some("exe".into()),
            "resolved to {resolved:?}"
        );
        assert!(resolved.is_file());
        // An explicit extension is honoured rather than completed again
        // (`npx.cmd` must not become `npx.cmd.exe`).
        let exact = resolve_command("cmd.exe").expect("cmd.exe is on PATH");
        assert_eq!(exact, resolved);
    }

    /// The npm layout, which is what a live run tripped over: `npx` and
    /// `npx.cmd` sit **side by side**, and the extensionless one is a Unix shell
    /// script Windows cannot execute. A bare name must therefore complete from
    /// `PATHEXT` and never be taken as-is.
    #[cfg(windows)]
    #[test]
    fn bare_name_never_resolves_to_the_extensionless_twin() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("npx"), "#!/bin/sh\n").unwrap();
        std::fs::write(dir.path().join("npx.cmd"), "@echo off\n").unwrap();
        let dirs = vec![dir.path().to_path_buf()];
        let exts: Vec<String> = [".com", ".exe", ".bat", ".cmd"].map(String::from).to_vec();

        let got = resolve_in("npx", &dirs, &exts).expect("npx.cmd should be found");
        assert_eq!(got, dir.path().join("npx.cmd"), "picked the shell script");
        // Spelled out in full — taken as written, not completed again.
        assert_eq!(
            resolve_in("npx.cmd", &dirs, &exts).unwrap(),
            dir.path().join("npx.cmd")
        );
        // A path rather than a name: completed, but not searched on PATH.
        let full = dir.path().join("npx").to_string_lossy().replace('\\', "/");
        assert_eq!(
            resolve_in(&full, &[], &exts).unwrap(),
            dir.path().join("npx.cmd")
        );
        // A name with a dot that is not a real extension still reaches the exe.
        std::fs::write(dir.path().join("my.tool.exe"), "").unwrap();
        assert_eq!(
            resolve_in("my.tool", &dirs, &exts).unwrap(),
            dir.path().join("my.tool.exe")
        );
        assert!(resolve_in("nothing-here", &dirs, &exts).is_none());
    }

    #[tokio::test]
    async fn rpc_error_surfaces_as_error() {
        let (conn, _fake) = fake_server(|msg| {
            let id = msg.get("id")?.clone();
            Some(json!({ "jsonrpc": "2.0", "id": id,
                         "error": { "code": -32602, "message": "Unknown tool" } }))
        });
        let err = conn
            .request(
                "tools/call",
                json!({ "name": "nope" }),
                Duration::from_secs(2),
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("Unknown tool"), "{err}");
    }

    // ── Result shapes the client used to lose (docs/research/mcp-2026.md §3.3) ──
    // The JSON is the probe's, recorded from the reference Python SDK 2.3.0.

    #[test]
    fn an_embedded_text_resource_is_its_text_under_its_uri() {
        let res = parse_call_result(&json!({ "content": [{
            "resource": { "mimeType": "text/plain",
                          "text": "The probe phrase is: violet-otter-17",
                          "uri": "file:///probe/note.txt" },
            "type": "resource" }], "isError": false }));
        assert_eq!(
            res.text,
            "[resource file:///probe/note.txt]\nThe probe phrase is: violet-otter-17"
        );
        assert!(!res.is_error);
    }

    #[test]
    fn a_binary_resource_is_named_and_said_to_be_left_out() {
        // 8 base64 characters with one `=` of padding: 5 bytes.
        let res = parse_call_result(&json!({ "content": [{ "type": "resource",
            "resource": { "uri": "file:///a.bin", "mimeType": "application/zip",
                          "blob": "AAECAwQ=" } }] }));
        assert_eq!(
            res.text,
            "[resource file:///a.bin (application/zip, 5 bytes): binary content, not included]"
        );
        // A resource with neither text nor blob is not one we can describe.
        let res = parse_call_result(&json!({ "content": [{ "type": "resource",
            "resource": { "uri": "file:///x" } }] }));
        assert_eq!(res.text, "[resource content omitted]");
    }

    #[test]
    fn a_resource_link_says_what_it_is_and_that_its_content_is_not_here() {
        let res = parse_call_result(&json!({ "content": [{
            "description": "The quarterly report", "mimeType": "text/markdown",
            "name": "report.md", "type": "resource_link",
            "uri": "file:///probe/report.md" }], "isError": false }));
        assert_eq!(
            res.text,
            "A link to the resource report.md at file:///probe/report.md (text/markdown) \
             — The quarterly report. Its content is not included."
        );
        // Only the URI is required by the schema; a link without one is no link.
        let bare = parse_call_result(&json!({ "content": [{
            "type": "resource_link", "uri": "https://x.example/r" }] }));
        assert_eq!(
            bare.text,
            "A link to a resource at https://x.example/r. Its content is not included."
        );
        let broken = parse_call_result(&json!({ "content": [{ "type": "resource_link" }] }));
        assert_eq!(broken.text, "[resource_link content omitted]");
    }

    #[test]
    fn structured_content_is_the_text_only_when_no_text_block_carries_it() {
        // Structured only: measured, the model received "" — the whole answer lost.
        let only = parse_call_result(&json!({ "content": [], "isError": false,
            "structuredContent": { "answer": 42, "unit": "widgets" } }));
        assert_eq!(only.text, r#"{"answer":42,"unit":"widgets"}"#);
        // Both: the SDK's text block is already the serialization — not sent twice.
        let both = parse_call_result(&json!({
            "content": [{ "text": "{\n  \"city\": \"Riga\"\n}", "type": "text" }],
            "structuredContent": { "city": "Riga" } }));
        assert_eq!(both.text, "{\n  \"city\": \"Riga\"\n}");
        // A null is no content.
        let null = parse_call_result(&json!({ "content": [], "structuredContent": null }));
        assert_eq!(null.text, "");
    }

    #[test]
    fn an_unserved_server_request_names_the_method_and_closes_the_door() {
        let msg = unsupported_request_message("elicitation/create");
        assert!(msg.contains("elicitation/create"), "{msg}");
        assert!(msg.contains("cannot ask the user for input"), "{msg}");
        assert!(msg.contains("will not change that"), "{msg}");
        assert!(
            unsupported_request_message("sampling/createMessage").contains("does not run a model")
        );
        assert!(unsupported_request_message("roots/list").contains("only tools"));
    }

    #[test]
    fn clip_line_cuts_at_a_character_boundary() {
        // 199 ASCII bytes and then a two-byte letter straddling byte 200 used to panic.
        let line = format!("{}{}", "a".repeat(199), "ж".repeat(10));
        assert_eq!(clip_line(&line), "a".repeat(199));
    }

    // ── The stderr reason (F5) ──

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    #[test]
    fn the_cause_of_a_python_traceback_is_the_exception() {
        let tail = lines(
            "probe: starting\n\
             Traceback (most recent call last):\n  \
               File \"/srv/server.py\", line 9, in <module>\n    \
                 raise RuntimeError(\"x\")\n\
             RuntimeError: GITHUB_TOKEN is not set\n",
        );
        assert_eq!(
            stderr_cause(&tail).as_deref(),
            Some("RuntimeError: GITHUB_TOKEN is not set")
        );
        let dotted = lines("mcp.server.exceptions.UnexpectedToolError: Error executing tool x\n");
        assert_eq!(
            stderr_cause(&dotted).as_deref(),
            Some("mcp.server.exceptions.UnexpectedToolError: Error executing tool x")
        );
    }

    // The Node and npm tails below are captured from Node v26.13.1 and npm 11.20.0
    // (2026-11-29), the paths shortened; nothing else is edited.

    #[test]
    fn the_cause_of_a_node_crash_is_its_error_not_the_version_line() {
        // An uncaught error: the source line, the stack ending in `{`, the error
        // object's fields, then Node's version.
        let cjs = lines(
            r#"/srv/crash.cjs:3
throw e;
^

Error: GITHUB_PERSONAL_ACCESS_TOKEN is not set
    at Object.<anonymous> (/srv/crash.cjs:1:11)
    at Module._compile (node:internal/modules/cjs/loader:1968:14)
    at Object..js (node:internal/modules/cjs/loader:2108:10)
    at Module.load (node:internal/modules/cjs/loader:1690:32)
    at Module._load (node:internal/modules/cjs/loader:1480:12)
    at wrapModuleLoad (node:internal/modules/cjs/loader:261:19)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:171:5)
    at node:internal/main/run_main_module:33:47 {
  code: 'ERR_CONFIG'
}

Node.js v26.13.1
"#,
        );
        assert_eq!(
            stderr_cause(&cjs).as_deref(),
            Some("Error: GITHUB_PERSONAL_ACCESS_TOKEN is not set")
        );
        // A package the server imports is not installed.
        let esm = lines(
            r#"node:internal/modules/package_json_reader:343
  throw new ERR_MODULE_NOT_FOUND(packageName, fileURLToPath(base), null);
        ^

Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'zod' imported from /srv/index.mjs
    at Object.getPackageJSONURL (node:internal/modules/package_json_reader:343:9)
    at packageResolve (node:internal/modules/esm/resolve:751:25)
    at ModuleJob.syncLink (node:internal/modules/esm/module_job:277:33) {
  code: 'ERR_MODULE_NOT_FOUND'
}

Node.js v26.13.1
"#,
        );
        assert_eq!(
            stderr_cause(&esm).as_deref(),
            Some(
                "Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'zod' imported from /srv/index.mjs"
            )
        );
        // An unhandled rejection whose message has colons of its own.
        let rejected = lines(
            r#"file:///srv/index.mjs:1
await Promise.reject(new TypeError("fetch failed: connect ECONNREFUSED 127.0.0.1:443"));
                     ^

TypeError: fetch failed: connect ECONNREFUSED 127.0.0.1:443
    at file:///srv/index.mjs:1:22
    at ModuleJob.run (node:internal/modules/esm/module_job:569:25)

Node.js v26.13.1
"#,
        );
        assert_eq!(
            stderr_cause(&rejected).as_deref(),
            Some("TypeError: fetch failed: connect ECONNREFUSED 127.0.0.1:443")
        );
        // A server that checks its configuration and exits on its own.
        let checked = lines("Error: BRAVE_API_KEY environment variable is required\n");
        assert_eq!(
            stderr_cause(&checked).as_deref(),
            Some("Error: BRAVE_API_KEY environment variable is required")
        );
    }

    #[test]
    fn the_cause_of_an_npm_failure_is_the_line_after_its_code() {
        // `npx -y` for a package that does not exist — with npm's update notice inside.
        let not_found = lines(
            r#"npm error code E404
npm error 404 Not Found - GET https://registry.npmjs.org/@acme%2fnope - Not found
npm error 404
npm error 404  The requested resource '@acme/nope@*' could not be found or you do not have permission to access it.
npm error 404
npm error 404 Note that you can also install from a
npm error 404 tarball, folder, http url, or git url.
npm notice
npm notice New major version of npm available! 11.20.0 -> 12.2.3
npm notice Changelog: https://github.com/npm/cli/releases/tag/v12.2.3
npm notice To update run: npm install -g npm@12.2.3
npm notice
npm error A complete log of this run can be found in: /home/u/.npm/_logs/x-debug-0.log
"#,
        );
        assert_eq!(
            stderr_cause(&not_found).as_deref(),
            Some(
                "npm error 404 Not Found - GET https://registry.npmjs.org/@acme%2fnope - Not found"
            )
        );
        // The registry unreachable: past the `syscall`/`errno` fields, before the stack.
        let offline = lines(
            r#"npm error code ECONNREFUSED
npm error syscall connect
npm error errno ECONNREFUSED
npm error FetchError: request to http://127.0.0.1:9/acme-mcp failed, reason: connect ECONNREFUSED 127.0.0.1:9
npm error     at ClientRequest.<anonymous> (/usr/lib/node_modules/npm/node_modules/minipass-fetch/lib/index.js:130:14)
npm error     at process.processTicksAndRejections (node:internal/process/task_queues:91:21) {
npm error   code: 'ECONNREFUSED',
npm error   errno: 'ECONNREFUSED',
npm error   syscall: 'connect',
npm error   address: '127.0.0.1',
npm error   port: 9,
npm error   type: 'system'
npm error }
npm error
npm error If you are behind a proxy, please make sure that the 'proxy' config is set properly.  See: 'npm help config'
npm error A complete log of this run can be found in: /home/u/.npm/_logs/y-debug-0.log
"#,
        );
        assert_eq!(
            stderr_cause(&offline).as_deref(),
            Some(
                "npm error FetchError: request to http://127.0.0.1:9/acme-mcp failed, reason: \
                 connect ECONNREFUSED 127.0.0.1:9"
            )
        );
    }

    #[test]
    fn without_an_error_header_the_cause_is_the_last_meaningful_line() {
        let usage = lines("Usage: mcp-server-filesystem <allowed-directory> [...]\n\n");
        assert_eq!(
            stderr_cause(&usage).as_deref(),
            Some("Usage: mcp-server-filesystem <allowed-directory> [...]")
        );
        assert_eq!(stderr_cause(&[]), None);
        assert_eq!(stderr_cause(&lines("\n   \nNode.js v24.11.0\n}\n")), None);
    }

    #[test]
    fn the_tail_keeps_the_last_lines_and_clips_long_ones() {
        let tail = StderrTail::default();
        for i in 0..(TAIL_LINES + 5) {
            tail.push(&format!("line {i}"));
        }
        tail.push(&"ы".repeat(TAIL_LINE_CHARS + 50));
        let kept = tail.lines();
        assert_eq!(kept.len(), TAIL_LINES);
        assert_eq!(kept[0], "line 6", "the oldest lines go first");
        assert_eq!(kept.last().unwrap().chars().count(), TAIL_LINE_CHARS);
    }

    #[tokio::test]
    async fn a_failed_launch_settles_at_once() {
        // Nothing was launched, so there is no stderr to wait for: `settled` must not
        // spend its whole budget on every typo in a command.
        let tail = StderrTail::default();
        assert!(
            McpClient::spawn("definitely-not-a-real-program-xyz", &[], &[], &tail)
                .await
                .is_err()
        );
        let started = std::time::Instant::now();
        tail.settled(Duration::from_secs(5)).await;
        assert!(started.elapsed() < Duration::from_secs(1));
    }
}

/// The probe's live smoke (go/no-go, docs/research/plugin-system.md §7 stage 2):
/// a real third-party MCP server (`npx @modelcontextprotocol/server-filesystem`)
/// plus a live model (`MINDFORK_ENGINE_URL`). A manual mini agentic-loop mirrors
/// the orchestrator's mechanics (stream → tool_calls → execution → the next round);
/// requires `npx` on PATH (Windows: spawned as `cmd /c npx …` — pitfall §4.6).
#[cfg(test)]
mod ignored_smoke {
    use super::*;
    use crate::entities::sampling::SamplingConfig;
    use crate::shared::api::contract::{
        ApiMessage, ChatChunk, ChatRequest, EngineBackend, FinishReason, ToolCallAccumulator,
        ToolSchema,
    };
    use futures_util::StreamExt;

    async fn spawn_filesystem_server(allowed_dir: &str) -> Result<McpClient> {
        // npx on Windows is a .cmd shim: spawning without a shell gives ENOENT (§4.6).
        let (program, args): (&str, Vec<String>) = if cfg!(windows) {
            (
                "cmd",
                [
                    "/c",
                    "npx",
                    "-y",
                    "@modelcontextprotocol/server-filesystem",
                    allowed_dir,
                ]
                .map(String::from)
                .to_vec(),
            )
        } else {
            (
                "npx",
                ["-y", "@modelcontextprotocol/server-filesystem", allowed_dir]
                    .map(String::from)
                    .to_vec(),
            )
        };
        McpClient::spawn(program, &args, &[], &StderrTail::default()).await
    }

    /// GO criterion: the model calls the file-reading MCP tool on its own and
    /// uses its result in the reply; calls/results go through our client; the
    /// turn ends cleanly, the server shuts down via the shutdown ladder.
    #[tokio::test]
    #[ignore = "requires MINDFORK_ENGINE_URL + npx (real filesystem MCP server)"]
    async fn gemma_reads_file_via_mcp_filesystem_server() {
        let Some(engine) =
            crate::shared::api::live_client("MINDFORK_ENGINE_URL", "MINDFORK_ENGINE_KEY")
        else {
            eprintln!("skip: MINDFORK_ENGINE_URL not set");
            return;
        };

        // A secret in a file inside the allowed directory.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("secret_number.txt"),
            "Секретное число: 7319",
        )
        .unwrap();
        let allowed = dir.path().to_string_lossy().replace('\\', "/");

        let client = match spawn_filesystem_server(&allowed).await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("skip: failed to launch the npx MCP server: {e:#}");
                return;
            }
        };
        eprintln!(
            "MCP server: {} (protocol {})",
            client.server_info, client.protocol_version
        );

        // The tool catalog → OpenAI schemas (as stage 3 will do).
        let tools = client.list_tools().await.unwrap();
        assert!(!tools.is_empty(), "the filesystem server has tools");
        let schemas: Vec<ToolSchema> = tools
            .iter()
            .map(|t| ToolSchema {
                name: t.name.clone(),
                description: t.description.clone(),
                parameters: t.input_schema.clone(),
            })
            .collect();
        let schema_bytes: usize = schemas
            .iter()
            .map(|s| s.name.len() + s.description.len() + s.parameters.to_string().len())
            .sum();
        eprintln!(
            "tools: {}, schemas ≈ {} KiB (16k-context budget)",
            schemas.len(),
            schema_bytes / 1024
        );

        // A manual agentic loop (orchestrator/generation.rs's mechanics, by hand).
        let mut messages = vec![ApiMessage::user(format!(
            "Прочитай файл {allowed}/secret_number.txt с помощью инструмента и скажи, \
             какое секретное число в нём записано."
        ))];
        let mut rounds = 0;
        let final_text = loop {
            rounds += 1;
            assert!(rounds <= 8, "the model got stuck looping on tool calls");
            let req = ChatRequest {
                continue_final: false,
                output_schema: None,
                system: Some(
                    "Ты — ассистент с инструментами файловой системы. Пользуйся ими.".into(),
                ),
                messages: messages.clone(),
                sampling: SamplingConfig {
                    max_tokens: Some(1024),
                    ..Default::default()
                },
                tools: schemas.clone(),
                ..Default::default()
            };
            let mut stream = engine.chat_stream(req, Default::default()).await.unwrap();
            let mut text = String::new();
            let mut acc = ToolCallAccumulator::default();
            let mut finish = None;
            while let Some(chunk) = stream.next().await {
                match chunk {
                    ChatChunk::Text(t) => text.push_str(&t),
                    ChatChunk::ToolCall(d) => acc.push(d),
                    ChatChunk::Finished(r) => {
                        finish = Some(r);
                        break;
                    }
                    _ => {}
                }
            }
            let calls = acc.finish();
            match finish {
                Some(FinishReason::ToolCalls) if !calls.is_empty() => {
                    messages.push(ApiMessage::assistant_tool_calls(text, calls.clone()));
                    for call in calls {
                        let args: Value =
                            serde_json::from_str(&call.arguments).unwrap_or(json!({}));
                        eprintln!("→ model calls {}({})", call.name, call.arguments);
                        let result = client
                            .conn()
                            .call_tool(&call.name, args, Duration::from_secs(30), None)
                            .await
                            .unwrap();
                        eprintln!(
                            "← result ({}): {}",
                            if result.is_error { "error" } else { "ok" },
                            &result.text[..result.text.len().min(120)]
                        );
                        messages.push(ApiMessage::tool(call.id, result.text));
                    }
                }
                _ => break text,
            }
        };
        eprintln!("rounds: {rounds}; final answer: {final_text}");
        assert!(
            final_text.contains("7319"),
            "the model didn't use the MCP tool's result: {final_text:?}"
        );
        assert!(
            rounds >= 2,
            "the tool wasn't called (an answer with no rounds)"
        );
        client.shutdown().await;
    }
}
