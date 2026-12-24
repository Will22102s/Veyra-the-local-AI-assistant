# Veyra — Model Intelligence Research (Hugging Face & Recommendation)

- **Research date:** 2026-12-24 (API responses and documentation read live on this date)
- **Status:** Research complete; recommendation design **Proposed** (Phase 2 implementation)
- **Related:** [INFERENCE_RUNTIME_RESEARCH.md](INFERENCE_RUNTIME_RESEARCH.md), [HARDWARE_PROFILING_RESEARCH.md](HARDWARE_PROFILING_RESEARCH.md), [SECURITY_RESEARCH.md](SECURITY_RESEARCH.md), [LICENSING_RESEARCH.md](LICENSING_RESEARCH.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md)

## 1. Scope

How Veyra discovers models, reads metadata safely, separates immutable technical identity
from user display names, estimates compatibility, and recommends models per task — validated
by real benchmarks rather than popularity. No downloader or recommendation code is written in
Phase 0.

## 2. Verified Hugging Face facts (2026-12-24)

All examples below were observed from live Hugging Face endpoints on 2026-12-24.

### 2.1 API endpoints

| Endpoint | Returns (observed) |
|---|---|
| `GET https://huggingface.co/api/models/{repo_id}` | `id`, `author`, `sha` (current commit), `lastModified`, `createdAt`, `private`, `gated`, `disabled`, `pipeline_tag`, `library_name`, `tags`, `downloads`, `likes`, `cardData`, `config`, `siblings` (file list), `safetensors` metadata, `gguf` metadata (for GGUF repos), `usedStorage`, `storageVersion`. |
| `GET https://huggingface.co/api/models/{repo_id}/tree/{revision}?recursive=true` | Entries with `path`, `type`, `size`, and for LFS files `lfs.oid` (SHA-256) and `lfs.size`. Supports pinning a revision. |
| `GET https://huggingface.co/{repo_id}/raw/{revision}/README.md` | Model card with YAML front matter (`license`, `license_link`, `base_model`, `pipeline_tag`, `library_name`, `language`, …) followed by Markdown. |
| `GET https://huggingface.co/{repo_id}/resolve/{revision}/{path}` | Artifact download URL; use the pinned commit `sha`, never `main`. |
| `GET https://huggingface.co/api/models?search=…&filter=…&limit=…` | Search results (pagination via `Link` header); fields are a subset of model info. |

Observed example 1 — `Qwen/Qwen3-8B` (2026-12-24):

- `sha` = `b968826d9c46dd6066d109eabc6255188de91218`; `lastModified` = 2025-07-26; `gated` = false.
- `cardData`: `library_name: transformers`, `license: apache-2.0`, `license_link`, `base_model`.
- `safetensors`: `total` 8,190,735,360 parameters (BF16), `totalFileSize` 16,381,549,654 bytes.
- `siblings` include `config.json`, tokenizer files, five `model-*.safetensors` shards and `model.safetensors.index.json`.
- `tags` include `license:apache-2.0`, `base_model:…`, `conversational`, `eval-results`.

Observed example 2 — `ggml-org/Qwen3-8B-GGUF` (2026-12-24):

- `cardData.license` = `apache-2.0`, `base_model` = `["Qwen/Qwen3-8B"]`; `gated` = false.
- `gguf` object: `total` 8,190,735,360; `architecture` = `qwen3`; `context_length` = 40960;
  `chat_template` (full Jinja template string) present.
- Tree listing shows `Qwen3-8B-BF16.gguf` (16,388,044,096 bytes) and `Qwen3-8B-Q8_0.gguf`
  (8,709,518,656 bytes) with LFS SHA-256 OIDs.

### 2.2 What the API gives and what it does not

- **Available (observed 2026-12-24):** repository identity, pinned commit SHA, `gated`
  (`false | "auto" | "manual"`), private flag, license in `cardData`/tags, file list and
  sizes (tree endpoint), LFS SHA-256 OIDs, safetensors parameter counts by dtype, and a
  `gguf` summary object (observed for one repo: architecture, context length, chat template,
  total parameters). Presence/fields of the `gguf` object across all GGUF repos, and whether
  it contains KV-cache parameters (`n_layers`, `n_kv_heads`, `head_dim`), is **not verified**
  for all repos; bounded `raw/config.json` and GGUF header Range reads are needed for
  reliable estimates and must be tested with fixtures.
- **Search filters:** `/api/models` supports `search`, `filter` (tags), `pipeline_tag`,
  `author`, `language`, `gated`, sorting and pagination; architecture, quantization and size
  are **not** server-side query parameters and require client-side post-filtering over the
  fetched result set (with visible coverage/pagination limits). Search results may omit
  sizes/structured `cardData`; inspect/tree calls are needed. Role must be inferred from
  tags/architecture/library as well as `pipeline_tag` (GGUF multimodal repos may not be
  tagged `text-generation`).
- **Not reliably available:** quantization-specific quality, real-world speed on the user's
  hardware, tool-calling reliability, language coverage beyond tags/cards, license nuances
  beyond the declared identifier, whether a GGUF file's embedded chat template is safe or
  correct, signed-commit fields (not documented in the endpoints above), whether a
  repository will remain available.
- **Implication:** the recommendation engine must combine declared metadata with measured
  local benchmarks, document metadata sources per field, and treat missing data as unknown,
  not as zero. Live HF verification covered specific fields/endpoints; the full filter matrix
  and multi-repo GGUF metadata coverage remain Phase 1/2 fixture-test tasks.

## 3. Model formats and metadata

| Format | Use | Safety notes |
|---|---|---|
| **GGUF** | Primary LLM format for llama.cpp/Ollama; contains tensors + key/value metadata (architecture, context length, quantization type, tokenizer, chat template, optional projector files `mmproj`). | Binary parser surface. Treat metadata (especially Jinja chat templates) as untrusted input. Validate header, tensor counts, offsets, size bounds; reject unknown/oversized metadata. Verify SHA-256 and size. |
| **safetensors** | Tensor storage used by Candle/mistral.rs/Transformers; header JSON + raw tensors, designed to avoid pickle code execution. | Safer than pickle, but still untrusted data; verify hashes; architecture support depends on runtime adapter. |
| **ONNX** | Useful for embeddings/small models via ONNX Runtime; not the primary LLM path. | Verify hashes; restrict to known opsets/models. |
| **Pickle (`pytorch_model.bin`, `.pt`, `.pkl`)** | — | **Reject by default.** Pickle deserialization can execute arbitrary code; Hugging Face documents this and runs best-effort pickle import scanning, which is explicitly "not 100% foolproof". |
| **Tokenizer/config files** (`tokenizer.json`, `config.json`, `generation_config.json`)** | Needed for some runtimes. | JSON parsing with size limits; no code execution; validate schema. |
| **Model card (`README.md`)** | License, description, intended use. | Render sanitized Markdown; strip HTML/scripts; bounded size; never execute. |

Hugging Face security posture (verified from official docs on 2026-12-24):

- Pickle files can execute arbitrary code on load; Hugging Face recommends trusted sources,
  signed commits, and safer formats; it displays a pickle import scan and runs malware
  scanning on repository files, described as best-effort and not a guarantee. The malware
  scanning documentation states files smaller than 2 GB are scanned — large GGUF files are
  therefore not guaranteed to be scanned.
- **Veyra's policy:** allowlist GGUF/safetensors (and later ONNX) only; never load pickle
  weights; pin revisions; verify SHA-256 against the Hub's LFS OID; enforce size limits;
  show license and gating; keep tokens scoped to `huggingface.co`.

## 4. Identity vs display name (product-critical)

| Concept | Table/type | Mutability | Used for |
|---|---|---|---|
| Model identity | `ModelIdentity` / `ModelIdentityId` | Immutable; hash of canonical tuple | Dedup, storage, provenance, benchmark records, protocol references |
| Installation | `Installation` / `InstallationId` | Mutable (`display_name`, defaults, enabled) | Selecting a model in a conversation, listing in UI, per-host state |
| Display name | `Installation.display_name` | User-editable | Presentation only |
| Assistant profile | `AssistantProfile` / `ProfileId` | Mutable | Persona, system instructions, default model routing, tool policy |

Rules: renaming never changes identity; two installations can share a name; deleting an
installation does not delete a shared artifact; a profile's default routing references an
installation ID and degrades explicitly if that installation is removed.

## 5. Metadata normalization

`ModelRepoInfo` (from a `ModelSource`) normalizes source-specific data into:

- **Repo:** `repo_id`, `revision_sha`, `last_modified`, `gated` (`not_gated`/`auto`/`manual`),
  `private`, `license` (`id`, `name`, `link`, `gated`), `tags`, `pipeline_tag`,
  `library_name`, `base_models`, `languages`, `downloads`, `likes` (discovery signals only),
  `readme_excerpt` (bounded).
- **Artifacts:** for each file: `path`, `size_bytes`, `sha256` (LFS OID when present),
  `format`, `quantization`, `architecture`, `context_length`, `parameter_count`,
  `is_multimodal_projector`, `has_chat_template`; split GGUF shards and auxiliary files are
  kept as a manifest, and repository scripts are excluded from install plans.
- **Metadata sources:** each derived field records where it came from (model info, tree,
  README, bounded `raw/config.json`, GGUF header Range read, or heuristic fallback); missing
  KV/context fields lower confidence or return unknown.
- **Provenance:** `fetched_at`, `api_endpoint`, `revision_sha`; cached in `metadata_cache`
  with TTL and invalidated when the pinned revision changes; search→inspect N+1 requests are
  batched/bounded, with 429 backoff and pagination/truncation handling.

Parsing rules: bounded JSON (max sizes), no HTML/script rendering, unknown fields ignored,
missing license = `unknown` with a warning, never infer a license from tags alone when
`cardData` disagrees (surface conflict).

## 6. Compatibility and memory-fit estimation

### 6.1 Hard filters (before scoring)

A candidate is **incompatible** if any holds:

1. Format/architecture not supported by the selected runtime adapter or by any installed
   adapter (e.g. GGUF with an architecture the llama.cpp build does not know).
2. **Required capability unsupported at runtime:** tool calling, reasoning, vision or
   language support is evidence-tiered (declared/tag/template heuristic → verified by
   load/smoke test → benchmarked). Before install, missing evidence is a scoring penalty/
   warning, not a metadata-only hard filter; a runtime-reported lack of a required capability
   is a hard gate at load. General/Coding profiles treat tool calling as strongly preferred
   (scoring factor), not a pre-install metadata hard filter.
3. Disk feasibility: `download + staging_peak + reserve` exceeds free disk space (same
   calculation as preflight).
4. Estimated memory exceeds the device budget even with the smallest available
   quantization/offload (see below).
5. License violates the user's explicit license policy (e.g. user disallows non-commercial
   licenses).
6. Gating/token: gated/private models without a valid token are **not** filtered out before
   acceptance; they remain visible with a "requires token/acceptance" state and are blocked
   at preflight/confirmation until the user provides a token and accepts the license.

### 6.2 Memory estimate (clearly labelled estimate until measured)

- **Weights:** `artifact_size_bytes` (GGUF) or `parameters × bytes_per_parameter` (safetensors).
- **KV cache (estimate):**
  `2 × n_layers × n_kv_heads × head_dim × context_tokens × kv_bytes_per_element`
  (2 for key and value; **defaults:** F16 KV = 2 bytes, batch = 1, single sequence; caveats
  for sliding-window attention, MLA, KV-cache quantization and concurrent slots). Use model
  config/GGUF metadata when present; otherwise fall back to architecture-class heuristics
  and lower confidence.
- **Runtime overhead (estimate):** compute buffers, graph allocation, tokenizer, context
  overhead — versioned backend/context model with heuristic constants (hundreds of MB to
  ~1–2 GB depending on backend/context), refined by benchmark calibration per backend.
- **Budget:** dedicated VRAM for discrete GPUs; for unified memory (Apple Silicon, mobile,
  integrated GPUs) use `min(total RAM − OS reserve, recommended_max_working_set_bytes when
  available)` minus **one** configured headroom (default 15–20%, user-adjustable). Do not
  apply a second fit margin on top of that headroom.
- **Fit classes (provisional D-18 v0 constants; applied to the recommended value vs
  post-headroom budget):** `Comfortable` (≤ 75%), `Tight` (75–95%), `WillNotFit` (> 95% or
  weights alone exceed budget). "Will not fit" is not based on the minimum estimate; the
  minimum/recommended rule is versioned in the estimator policy. Partial GPU offload is
  represented separately only when the runtime exposes offload planning; otherwise it is
  `Unknown`/unsupported in v0.

These formulas are architectural estimates. Phase 2 benchmarks replace the overhead and
throughput constants with measured values per hardware fingerprint and runtime.

## 7. Recommendation engine design

### 7.1 Inputs

- `HardwareProfile` (CPU, RAM, GPU/VRAM or unified memory, backends, disk).
- `RuntimeCapabilities` per adapter/model (tool calling, reasoning, context, modalities).
- Candidate metadata from one or more `ModelSource`s.
- Local `BenchmarkResult`s matched by hardware fingerprint + runtime + model identity.
- User preferences: task profile, license policy, privacy constraints (e.g. gated repos
  disallowed), max download size, preferred quantization.

### 7.2 Pipeline

```
candidates → normalize → hard filters → memory-fit & speed estimate
           → per-task scoring → confidence & explanation → ranked list
```

### 7.3 Task profiles and weights

Weights are starting proposals (0–1, summing to 1 per profile); they are configurable data,
versioned, and validated by benchmarks. "Quality evidence" means documented evaluation
results with provenance (model card eval tables, independent leaderboards/benchmarks,
reproducible community runs); vendor-only claims get lower weight and lower confidence.

| Factor | Chat | Tool calling | Reasoning | Coding | Multilingual | Summarization | Embeddings |
|---|---|---|---|---|---|---|---|
| Quality evidence (independent) | 0.25 | 0.15 | 0.25 | 0.25 | 0.20 | 0.30 | 0.40 |
| Task-specific capability (tools/reasoning/code/multilingual/embedding) | 0.10 | 0.35 | 0.25 | 0.20 | 0.25 | 0.10 | 0.15 |
| Measured/estimated performance on this hardware | 0.20 | 0.20 | 0.15 | 0.15 | 0.15 | 0.20 | 0.15 |
| Memory headroom (comfort vs tight) | 0.15 | 0.10 | 0.10 | 0.10 | 0.10 | 0.15 | 0.10 |
| Context window vs task need | 0.10 | 0.10 | 0.10 | 0.15 | 0.05 | 0.15 | 0.05 |
| Language coverage | 0.05 | 0.05 | 0.05 | 0.05 | 0.20 | 0.05 | 0.10 |
| Freshness/maintenance of model | 0.10 | 0.05 | 0.10 | 0.10 | 0.05 | 0.05 | 0.05 |
| License compatibility | 0.05 | 0.00* | 0.00* | 0.00* | 0.00* | 0.00* | 0.00* |

\* License is primarily a hard filter/policy; it appears as a small tie-breaker for Chat.
Weights are a starting point and MUST be tuned with benchmark outcomes before being treated
as reliable.

Explicitly **excluded** from quality scoring: download counts, likes, star counts, raw
parameter count. Parameter count is used only for memory estimation. Popularity may be used
only as an optional discovery sort in search results (never in recommendations).

### 7.4 Output shape

```json
{
  "task": "tool_calling",
  "recommendations": [
    {
      "installation_or_artifact": "Qwen/.../Qwen3-8B-Q4_K_M.gguf",
      "score": 78.4,
      "confidence": "medium",
      "fit": "Comfortable",
      "estimated_speed": { "source": "Unknown", "decode_tok_s": null },
      "reasons": ["Native tool calling template present", "Q4_K_M fits comfortably in 8 GiB VRAM", "..."],
      "warnings": ["License apache-2.0", "Speed not yet benchmarked on this GPU"],
      "breakdown": { "quality_evidence": 0.7, "task_capability": 0.9, "...": "..." }
    }
  ]
}
```

Every recommendation shows **why**, the **confidence**, and whether performance is measured
or estimated. If no candidate passes the hard filters, the response explains which constraint
failed (e.g. "needs 6.1 GiB, device budget is 4.0 GiB").

## 8. Validating recommendations with benchmarks

### 8.1 Benchmark suite (versioned)

A fixed suite with deterministic prompts and recorded expected properties:

| Case | Measures |
|---|---|
| Short chat turn | Time-to-first-token, decode tok/s, output sanity |
| Long-context needle | Retrieval accuracy at 25%/50%/100% of context window, prompt processing tok/s |
| Tool call correctness | Valid JSON rate, correct tool/argument selection, multi-turn tool loop completion |
| Reasoning prompt | Format compliance, answer correctness on a small fixed set (no claims of general intelligence) |
| Multilingual prompts | Response language correctness on fixed languages |
| Throughput / memory | Prompt tok/s, decode tok/s, peak RSS and VRAM (where measurable) |

Protocol: fixed sampling (temperature 0 where supported, fixed seed), warmup run, ≥ 3
measured runs, report median and spread, record runtime name/version/build flags, driver/OS,
model identity (SHA-256), quantization, context size and hardware profile fingerprint.
Failures are recorded, never discarded.

### 8.2 Calibration and regression gates

- Benchmark results map a **hardware fingerprint** (CPU/GPU model, VRAM/RAM class, driver
  family, runtime build) to measured performance. The estimator uses the nearest measured
  class; otherwise it returns an unmeasured estimate with low confidence.
- A recommendation is **validated** for a hardware class when the candidate was benchmarked
  there and passed load, tool-call validity and minimum speed thresholds (thresholds are
  owner-configurable, not universal claims).
- Regression gate: if a benchmark run fails to load or produces invalid tool JSON, the model
  is downgraded/excluded for that runtime + hardware class until a new run passes.
- No benchmark numbers are invented or imported from unrelated hardware. Shipped calibration
  data (if any) must carry source, date and provenance; user-local measurements always win.
- Benchmarking is user-triggered or opt-in; results stay local unless the user exports them.

## 9. Security considerations for model intelligence

| Threat | Mitigation |
|---|---|
| Malicious pickle weights | Format allowlist; never load pickle; show clear rejection |
| Malicious GGUF metadata / parser exploit | Bounded parser, fuzzed in tests, no unsafe code in parser, size/offset validation; sandboxed sidecar process; updates |
| Poisoned chat template | Treat as untrusted; prefer vetted templates; do not allow template-driven tool execution; disable server-side agent features |
| Model card XSS/HTML | Sanitized Markdown rendering; no script/HTML; plain-text fallback |
| Gated/private token leak | Token stored via write-only setup in SecretStore; sent only to `huggingface.co`; `Authorization` stripped on cross-origin redirects; never in logs/URLs |
| Supply-chain substitution | Pin commit SHA + verify SHA-256 of every artifact; reject mismatches |
| License violation | Surface license and gating; require explicit acceptance for gated/non-permissive; user license policy |
| Prompt injection via model output | Tool calls validated and permission-gated (see THREAT_MODEL) |
| Resource exhaustion (huge files/metadata) | Size limits before download, streaming hash, disk reserve, metadata byte caps |

## 10. Open questions

- Which independent quality evidence sources to ingest, and how to keep them current and
  legally usable? (Phase 2 decision; start with model-card eval tables + local benchmarks.)
- Whether to ship a curated seed catalog of vetted GGUF artifacts vs pure live search.
- Whether to support `safetensors` LLM inference in Phase 2 or keep GGUF primary until a
  runtime adapter needs safetensors.
- How to handle model deprecation/removal on the Hub (installed copies stay usable; metadata
  refresh marks unavailable).
- Whether community-shared benchmark results are ever accepted (opt-in, signed, untrusted
  claims) — deferred.

## 11. Sources (accessed 2026-12-24)

- Hugging Face Hub API (live endpoints listed in §2.1): https://huggingface.co/api/models/Qwen/Qwen3-8B, https://huggingface.co/api/models/ggml-org/Qwen3-8B-GGUF, tree and README endpoints.
- Hugging Face Hub API reference (huggingface_hub v2.8.0): https://huggingface.co/docs/huggingface_hub/en/package_reference/hf_api
- Pickle scanning: https://huggingface.co/docs/hub/en/security-pickle
- Malware scanning: https://huggingface.co/docs/hub/en/security-malware
- Safetensors documentation: https://huggingface.co/docs/safetensors/index
- llama.cpp server / tool calling documentation: https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md
- OWASP Top 10 for LLM Applications 2025/2026 and Agentic Applications 2026: https://genai.owasp.org/llm-top-10/ , https://genai.owasp.org/top-10-for-llm-applications-2026/ , https://genai.owasp.org/top-10-for-agentic-applications-2026/
