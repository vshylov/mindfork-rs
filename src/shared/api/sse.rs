//! A response's body as server-sent events: the one place the engine clients hand
//! a stream to `eventsource-stream`.
//!
//! The event stream format lets a body open with a byte order mark, and
//! `eventsource-stream` 0.2.3 drops one by slicing its first text at byte 1. The
//! mark is three bytes long, so the slice panics (RUSTSEC-2026-0733), and no
//! release carries a fix. [`events`] takes the mark off first, so the parser never
//! meets one.

use eventsource_stream::{EventStream, Eventsource};
use futures_util::{Stream, StreamExt};

/// U+FEFF as UTF-8.
const BOM: &[u8] = "\u{feff}".as_bytes();

/// The server-sent events of a response's body.
pub fn events(
    response: reqwest::Response,
) -> EventStream<impl Stream<Item = reqwest::Result<Vec<u8>>> + Unpin> {
    without_leading_bom(response.bytes_stream()).eventsource()
}

/// The stream without the byte order marks it opens with.
///
/// **Every** leading one, though the format allows a single mark: the parser looks
/// at the first character it is given, so a second mark left in place would bring
/// the panic back. The network may cut a mark anywhere, so the bytes of one that is
/// not whole yet are held until the next chunk decides what they are; a body that
/// ends inside a mark holds no event, and ends as an empty one does.
fn without_leading_bom<S, B, E>(stream: S) -> impl Stream<Item = Result<Vec<u8>, E>> + Unpin
where
    S: Stream<Item = Result<B, E>> + Unpin,
    B: AsRef<[u8]>,
{
    // `Some` until the first byte that belongs to no mark.
    let mut held = Some(Vec::new());
    stream.map(move |chunk| {
        let chunk = chunk?;
        let Some(mut head) = held.take() else {
            return Ok(chunk.as_ref().to_vec());
        };
        head.extend_from_slice(chunk.as_ref());
        let mut rest = head.as_slice();
        while let Some(after) = rest.strip_prefix(BOM) {
            rest = after;
        }
        if BOM.starts_with(rest) {
            held = Some(rest.to_vec());
            return Ok(Vec::new());
        }
        Ok(rest.to_vec())
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use tokio_util::sync::CancellationToken;

    use super::*;
    use crate::shared::api::sse_stub::{collect, hello, serve_in_turn};
    use crate::shared::api::{
        AnthropicClient, ChatChunk, EngineBackend, GeminiClient, OpenAiClient, ResponsesClient,
    };

    /// The data of every event in a body that arrives cut into `chunks`.
    async fn data_of(chunks: &[&[u8]]) -> Vec<String> {
        let body = futures_util::stream::iter(chunks.iter().copied().map(Ok::<_, std::io::Error>));
        without_leading_bom(body)
            .eventsource()
            .map(|event| event.expect("a well-formed stream").data)
            .collect()
            .await
    }

    #[tokio::test]
    async fn a_leading_bom_is_dropped_wherever_the_network_cuts_it() {
        let body = "\u{feff}data: one\n\ndata: two\n\n".as_bytes();
        for cut in 0..=body.len() {
            let (head, tail) = body.split_at(cut);
            assert_eq!(data_of(&[head, tail]).await, ["one", "two"], "cut at {cut}");
        }
        let bytes: Vec<&[u8]> = body.chunks(1).collect();
        assert_eq!(data_of(&bytes).await, ["one", "two"], "byte by byte");
    }

    /// The parser would take a second mark for the first and panic on it.
    #[tokio::test]
    async fn a_repeated_bom_does_not_reach_the_parser() {
        let body = "\u{feff}\u{feff}data: one\n\n".as_bytes();
        assert_eq!(data_of(&[body]).await, ["one"]);
        assert_eq!(data_of(&[&body[..4], &body[4..]]).await, ["one"]);
    }

    /// Only the start is touched: a mark inside the text is the text's, and so is a
    /// first character whose bytes begin as a mark's do (U+FF1A is `EF BC 9A`).
    #[tokio::test]
    async fn everything_past_the_start_is_left_alone() {
        assert_eq!(
            data_of(&["data: a\u{feff}b\n\n".as_bytes()]).await,
            ["a\u{feff}b"]
        );
        let body = "\u{ff1a}\ndata: one\n\n".as_bytes();
        assert_eq!(data_of(&[&body[..1], &body[1..]]).await, ["one"]);
    }

    #[tokio::test]
    async fn a_body_that_is_no_more_than_a_bom_has_no_events() {
        assert!(data_of(&[]).await.is_empty());
        assert!(data_of(&[BOM]).await.is_empty());
        assert!(data_of(&[&BOM[..2]]).await.is_empty());
    }

    /// Through a socket and each wire's own client: the reply that follows the mark
    /// is read whole. Without [`events`] each of these panics in the parser.
    #[tokio::test]
    async fn every_wire_reads_a_reply_that_opens_with_a_bom() {
        const SSE: &str = "text/event-stream";
        let (openai, _openai_stub) = serve_in_turn(&[(
            "200 OK",
            SSE,
            "\u{feff}data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\ndata: [DONE]\n\n",
        )]);
        let (responses, _responses_stub) = serve_in_turn(&[(
            "200 OK",
            SSE,
            "\u{feff}data: {\"type\":\"response.output_text.delta\",\"delta\":\"hello\"}\n\n",
        )]);
        let (anthropic, _anthropic_stub) = serve_in_turn(&[(
            "200 OK",
            SSE,
            "\u{feff}data: {\"type\":\"content_block_delta\",\"index\":0,\
             \"delta\":{\"type\":\"text_delta\",\"text\":\"hello\"}}\n\n",
        )]);
        let (gemini, _gemini_stub) = serve_in_turn(&[(
            "200 OK",
            SSE,
            "\u{feff}data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hello\"}]}}]}\n\n",
        )]);
        let wires: [(&str, Arc<dyn EngineBackend>); 4] = [
            ("openai", Arc::new(OpenAiClient::new(openai))),
            (
                "responses",
                Arc::new(ResponsesClient::new(responses, "k", "gpt-x")),
            ),
            (
                "anthropic",
                Arc::new(AnthropicClient::new(anthropic, "k", "claude-x")),
            ),
            (
                "gemini",
                Arc::new(GeminiClient::new(gemini, "k", "gemini-x")),
            ),
        ];
        for (wire, client) in wires {
            let stream = client
                .chat_stream(hello(), CancellationToken::new())
                .await
                .unwrap_or_else(|err| panic!("{wire}: {err:#}"));
            let text: String = collect(stream)
                .await
                .into_iter()
                .filter_map(|chunk| match chunk {
                    ChatChunk::Text(text) => Some(text),
                    _ => None,
                })
                .collect();
            assert_eq!(text, "hello", "{wire}");
        }
    }
}
