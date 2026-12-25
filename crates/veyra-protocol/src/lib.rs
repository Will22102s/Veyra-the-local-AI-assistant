//! Wire protocol v1 DTOs, event envelopes, SSE framing, error mapping and pairing
//! message shapes.
//!
//! `veyra-protocol` owns the versioned wire contract (`docs/INTERFACE_CONTRACTS.md`
//! §5–§6) and depends only on `veyra-core` for shared vocabulary and value types.
//! DTOs are separate structs from domain entities with explicit conversions; unknown
//! fields and unknown event types are tolerated within v1 (additive changes only).
//! Golden fixtures and compatibility tests live in `tests/`.

pub mod dto;
pub mod error;
pub mod events;
pub mod pairing;
pub mod sse;
pub mod version;

pub use dto::{
    CapabilityNegotiation, ConversationDto, HealthResponse, InfoResponse, MessageDto,
    MessageInputDto, ModelSummaryDto, PermissionDecisionRequest, PlatformCapabilitiesDto,
    PlatformCapabilityReport, StartTurnAccepted, StartTurnRequest, TurnDto, TurnOptionsDto,
};
pub use error::{ApiError, ErrorCode, ErrorEnvelope};
pub use events::{EventEnvelope, ServerEvent};
pub use pairing::{
    DeviceCredentialDto, PairingClaimRequest, PairingClaimResponse, PairingConfirmRequest,
    PairingConfirmResponse, PairingMode, PairingStartRequest, PairingStartResponse, QrPayload,
};
pub use sse::{
    DEFAULT_MAX_SSE_FRAME_BYTES, SseEvent, SseParser, format_envelope_sse, format_sse_event,
    parse_envelope_from_sse, parse_last_event_id, parse_sse_frame,
};
pub use version::{PROTOCOL_VERSION_V1, ProtocolVersion};
