//! Server-Sent Events (SSE) formatting, parsing and resume helpers.
//!
//! `docs/INTERFACE_CONTRACTS.md` §5.3: SSE `id` equals `event_seq`; turn streams use a
//! per-turn sequence and host `/v1/events` uses a per-host sequence. The parser is
//! bounded and tolerates keepalive comments and both LF/CRLF line endings.

use std::fmt::Write as _;

use veyra_core::error::VeyraError;

use crate::events::EventEnvelope;

/// Default maximum size of one SSE frame in bytes (1 MiB).
pub const DEFAULT_MAX_SSE_FRAME_BYTES: usize = 1024 * 1024;

/// One parsed or formatted SSE event.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SseEvent {
    /// Optional numeric `id` (equals `event_seq`).
    pub id: Option<u64>,
    /// Optional event type.
    pub event: Option<String>,
    /// Data payload (multi-line `data:` fields joined with `\n`).
    pub data: String,
}

/// Formats one SSE event frame (`id`, `event`, `data` fields, terminating blank line).
///
/// Multi-line data is split into multiple `data:` lines. Event names must not contain
/// control characters or newlines.
///
/// # Errors
///
/// Returns [`VeyraError::Protocol`] when the event name is invalid.
pub fn format_sse_event(event: &SseEvent) -> Result<String, VeyraError> {
    let mut output = String::new();
    if let Some(id) = event.id {
        let _ = writeln!(output, "id: {id}");
    }
    if let Some(name) = &event.event {
        if name.is_empty() || name.chars().any(|ch| ch.is_control() || ch.is_whitespace()) {
            return Err(VeyraError::Protocol("SSE event name is invalid".to_owned()));
        }
        let _ = writeln!(output, "event: {name}");
    }
    for line in event.data.split('\n') {
        output.push_str("data: ");
        output.push_str(line);
        output.push('\n');
    }
    output.push('\n');
    Ok(output)
}

/// Parses one complete SSE frame (without requiring the trailing blank line).
///
/// Comment lines (`: keepalive`) and unknown fields are ignored. The `retry` field is
/// ignored. Malformed `id` values (non-numeric) are rejected.
///
/// # Errors
///
/// Returns [`VeyraError::Protocol`] for a malformed `id` field.
pub fn parse_sse_frame(frame: &str) -> Result<Option<SseEvent>, VeyraError> {
    let mut id = None;
    let mut event = None;
    let mut data_lines: Vec<String> = Vec::new();
    for raw_line in frame.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        let (field, value) = match line.split_once(':') {
            Some((field, value)) => (field, value.strip_prefix(' ').unwrap_or(value)),
            None => (line, ""),
        };
        match field {
            "id" if !value.is_empty() => {
                let parsed = value.parse::<u64>().map_err(|_| {
                    VeyraError::Protocol("SSE id must be a numeric event_seq".to_owned())
                })?;
                id = Some(parsed);
            }
            "event" => {
                event = Some(value.to_owned());
            }
            "data" => data_lines.push(value.to_owned()),
            _ => {}
        }
    }
    if data_lines.is_empty() && event.is_none() && id.is_none() {
        return Ok(None);
    }
    Ok(Some(SseEvent {
        id,
        event,
        data: data_lines.join("\n"),
    }))
}

/// Incremental bounded SSE parser.
#[derive(Debug)]
pub struct SseParser {
    buffer: String,
    current_frame: String,
    max_frame_bytes: usize,
}

impl SseParser {
    /// Creates a parser with a maximum buffered frame size in bytes.
    #[must_use]
    pub fn new(max_frame_bytes: usize) -> Self {
        Self {
            buffer: String::new(),
            current_frame: String::new(),
            max_frame_bytes,
        }
    }

    /// Creates a parser with [`DEFAULT_MAX_SSE_FRAME_BYTES`].
    #[must_use]
    pub fn default_bounded() -> Self {
        Self::new(DEFAULT_MAX_SSE_FRAME_BYTES)
    }

    /// Feeds a chunk and returns all complete events parsed from it.
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Protocol`] when a frame exceeds the configured bound or an
    /// `id` field is malformed.
    pub fn push(&mut self, chunk: &str) -> Result<Vec<SseEvent>, VeyraError> {
        self.buffer.push_str(chunk);
        let mut events = Vec::new();
        while let Some(newline) = self.buffer.find('\n') {
            let line = self.buffer[..newline].to_owned();
            self.buffer.drain(..=newline);
            let line = line.strip_suffix('\r').unwrap_or(&line);
            if line.is_empty() {
                let frame = std::mem::take(&mut self.current_frame);
                if let Some(event) = parse_sse_frame(&frame)? {
                    events.push(event);
                }
                continue;
            }
            if self.current_frame.len() + line.len() + 1 > self.max_frame_bytes {
                return Err(VeyraError::Protocol(
                    "SSE frame exceeds the configured bound".to_owned(),
                ));
            }
            self.current_frame.push_str(line);
            self.current_frame.push('\n');
        }
        if self.buffer.len() > self.max_frame_bytes {
            return Err(VeyraError::Protocol(
                "SSE frame exceeds the configured bound".to_owned(),
            ));
        }
        Ok(events)
    }

    /// Flushes a trailing partial frame (without a final blank line).
    ///
    /// # Errors
    ///
    /// Returns [`VeyraError::Protocol`] for a malformed frame.
    pub fn finish(mut self) -> Result<Vec<SseEvent>, VeyraError> {
        let mut events = Vec::new();
        if !self.buffer.is_empty() {
            let line = self.buffer.trim_end_matches(['\r', '\n']).to_owned();
            if !line.is_empty() {
                self.current_frame.push_str(&line);
                self.current_frame.push('\n');
            }
        }
        if let Some(event) = parse_sse_frame(&self.current_frame)? {
            events.push(event);
        }
        Ok(events)
    }
}

impl Default for SseParser {
    fn default() -> Self {
        Self::default_bounded()
    }
}

/// Serializes an [`EventEnvelope`] as an SSE frame (`id` = `event_seq`).
///
/// # Errors
///
/// Returns [`VeyraError::Protocol`] when the envelope is invalid or carries an unknown
/// event type, or when serialization fails.
pub fn format_envelope_sse(envelope: &EventEnvelope) -> Result<String, VeyraError> {
    envelope.validate()?;
    if matches!(envelope.event, crate::events::ServerEvent::Unknown) {
        return Err(VeyraError::Protocol(
            "cannot emit an unknown event type".to_owned(),
        ));
    }
    let data = serde_json::to_string(envelope)
        .map_err(|error| VeyraError::Protocol(format!("failed to serialize event: {error}")))?;
    format_sse_event(&SseEvent {
        id: Some(envelope.event_seq),
        event: Some(envelope.event.type_name().to_owned()),
        data,
    })
}

/// Parses an [`EventEnvelope`] from a parsed SSE event and verifies `id`/`event` match.
///
/// # Errors
///
/// Returns [`VeyraError::Protocol`] when JSON, `id`, `event` or envelope validation
/// fails.
pub fn parse_envelope_from_sse(event: &SseEvent) -> Result<EventEnvelope, VeyraError> {
    let envelope: EventEnvelope = serde_json::from_str(&event.data)
        .map_err(|error| VeyraError::Protocol(format!("invalid event envelope: {error}")))?;
    envelope.validate()?;
    if let Some(id) = event.id
        && id != envelope.event_seq
    {
        return Err(VeyraError::Protocol(
            "SSE id does not match envelope event_seq".to_owned(),
        ));
    }
    if let Some(name) = &event.event
        && name != envelope.event.type_name()
    {
        return Err(VeyraError::Protocol(
            "SSE event name does not match envelope type".to_owned(),
        ));
    }
    Ok(envelope)
}

/// Parses a `Last-Event-ID` header value into an `event_seq`.
///
/// # Errors
///
/// Returns [`VeyraError::Protocol`] when the value is not a non-negative integer.
pub fn parse_last_event_id(value: Option<&str>) -> Result<Option<u64>, VeyraError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<u64>()
        .map(Some)
        .map_err(|_| VeyraError::Protocol("Last-Event-ID must be a numeric event_seq".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_MAX_SSE_FRAME_BYTES, SseEvent, SseParser, format_sse_event, parse_last_event_id,
        parse_sse_frame,
    };

    #[test]
    fn formats_and_parses_single_and_multiline_events() {
        let event = SseEvent {
            id: Some(42),
            event: Some("text_delta".to_owned()),
            data: "{\"a\":1}\nline2".to_owned(),
        };
        let frame = format_sse_event(&event).expect("format");
        assert_eq!(
            frame,
            "id: 42\nevent: text_delta\ndata: {\"a\":1}\ndata: line2\n\n"
        );
        let parsed = parse_sse_frame(&frame).expect("parse").expect("event");
        assert_eq!(parsed, event);
        assert!(
            format_sse_event(&SseEvent {
                event: Some("bad name".to_owned()),
                ..SseEvent::default()
            })
            .is_err()
        );
    }

    #[test]
    fn parser_handles_crlf_chunking_comments_and_bounds() {
        let mut parser = SseParser::default_bounded();
        let events = parser
            .push(": keepalive\r\nid: 1\r\nevent: ping\r\ndata: one\r\n\r\nid: 2\n")
            .expect("push");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, Some(1));
        assert_eq!(events[0].data, "one");
        let more = parser.push("data: two\n\n").expect("push");
        assert_eq!(more.len(), 1);
        assert_eq!(more[0].id, Some(2));
        assert_eq!(more[0].data, "two");

        let mut tiny = SseParser::new(8);
        assert!(tiny.push("data: this is too long\n").is_err());

        assert_eq!(parse_last_event_id(None).expect("none"), None);
        assert_eq!(parse_last_event_id(Some(" 42 ")).expect("id"), Some(42));
        assert!(parse_last_event_id(Some("abc")).is_err());
        const {
            assert!(DEFAULT_MAX_SSE_FRAME_BYTES >= 1024);
        }
    }
}
