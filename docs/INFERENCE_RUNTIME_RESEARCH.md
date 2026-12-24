# Veyra — Inference Runtime Research

- **Research date:** 2026-12-24 (all repository metadata read from the GitHub API and official
  documentation on this date; project activity changes quickly — re-verify before adoption)
- **Status:** Research complete; recommendation **Proposed** (ADR-0009, spike S-1)
- **Related:** [ARCHITECTURE.md](ARCHITECTURE.md), [INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md), [MODEL_INTELLIGENCE_RESEARCH.md](MODEL_INTELLIGENCE_RESEARCH.md), [HARDWARE_PROFILING_RESEARCH.md](HARDWARE_PROFILING_RESEARCH.md), [LICENSING_RESEARCH.md](LICENSING_RESEARCH.md)

## 1. Question

Which inference runtime(s) should Veyra use, and how do we keep the assistant core independent
of that choice? Phase 0 ran no benchmarks and installed no models; every performance statement
below is either an architectural estimate or explicitly marked as unverified.

## 2. Evaluation criteria

1. Rust integration (native library, bindings, or external process).
2. CPU inference.
3. GPU acceleration and breadth of backends.
4. Memory / VRAM behaviour and quantization support.
5. Model compatibility and formats (especially GGUF and safetensors).
6. Tool calling, JSON/schema-constrained output and reasoning separation.
7. Streaming generation and cancellation.
8. Cross-platform support (Windows, Linux, macOS; mobile later).
9. Deployment complexity and binary size.
10. Licensing.
11. Maintenance status and project activity.
12. Security surface (process isolation, built-in tools, metadata parsing).

## 3. Snapshot of verified facts (2026-12-24)

Repository metadata from `api.github.com` and crate metadata from `crates.io` on 2026-12-24:

| Project | Primary language | License (repo) | Stars | Last push (UTC) | Archived | Notes verified on date |
|---|---|---|---|---|---|---|
| **llama.cpp** (`ggml-org/llama.cpp`) | C/C++ | MIT | 140,498 | 2026-12-24 | No | README references v1.0.0, `llama cli`, `llama serve`; build docs list CPU, BLAS/Accelerate/OpenBLAS/MKL, Metal, CUDA, Vulkan, SYCL, OpenCL, MUSA, Android; `llama-server` documents OpenAI-compatible chat/responses/embeddings, Anthropic Messages, multimodal, JSON schema, function calling/tool use, reasoning flags, SSE streaming, optional built-in tools (warned "do not enable in untrusted environments"). |
| **Ollama** (`ollama/ollama`) | Go | MIT | 191,267 | 2026-12-24 | No | REST API and OpenAI-compatible subset (`/v1/chat/completions`, `/v1/responses`, embeddings, audio endpoints). Docs list streaming, tools, JSON mode, vision, reasoning; `tool_choice`, logprobs and stateful Responses unsupported. Also offers a cloud service; local server examples ignore the API key. |
| **vLLM** (`vllm-project/vllm`) | Python/C++/CUDA | Apache-2.0 | 99,518 | 2026-12-24 | No | High-throughput server for NVIDIA/AMD/Intel GPUs and CPUs with hardware plugins; tool calling and reasoning parsers; OpenAI-compatible + Anthropic Messages + gRPC; quantization FP8/MXFP8/MXFP4/NVFP4/INT8/INT4/GPTQ/AWQ/GGUF. Python dependency stack (`transformers`, `fastapi`, etc.). |
| **mistral.rs** (`EricLBuehler/mistral.rs`) | Rust | MIT | 7,974 | 2026-12-04 | No | Rust SDK + Python SDK + `mistralrs serve`; CUDA (FlashAttention), Metal, multi-GPU; ISQ/UQFF/GGUF/GPTQ; tool calling with grammar/strict schema; OpenAI-compatible and Anthropic Messages endpoints; `mistralrs tune` hardware-aware recommendation. README referenced v0.9.5 while crates.io showed `mistralrs` 0.8.1 (2026-04-02) — packaging lag to verify. |
| **Candle** (`huggingface/candle`) | Rust | Apache-2.0 OR MIT | 21,598 | 2026-12-17 | No | Minimalist Rust ML framework; CPU (optional MKL/Accelerate), CUDA, Metal, WASM; loads safetensors, npz, ggml, PyTorch files; llama.cpp-compatible quantized types; model examples include LLaMA, Qwen, Gemma, Phi, Whisper, embeddings. `candle-core` 0.11.1 on crates.io (2026-10-31). Not an inference server out of the box; tool calling/chat templates are application logic. |
| **Burn** (`tracel-ai/burn`) | Rust | Apache-2.0 | 16,509 | 2026-12-23 | No | General ML framework with multiple backends; not an LLM serving runtime with GGUF/tool-calling support. |
| **ONNX Runtime / `ort`** | C++ / Rust bindings | MIT (ORT), Apache-2.0 (`ort`) | 291* / 2,667 | 2026-12-24 | No | Good for ONNX models (embeddings, speech, small classifiers); not the primary GGUF LLM path. |
| **MLX** (`ml-explore/mlx`) | C++/Metal/Python | MIT | 29,615 | 2026-12-24 | No | Apple Silicon only; strong Apple performance potential but not cross-platform. |
| **`llama-cpp-2` crate** | Rust bindings | crate metadata: not declared via API | — | crate 0.1.161 (2026-11-03) | — | Bindings to llama.cpp; README says it "does not follow semver meaningfully" and tracks upstream closely. 2.49M downloads. |

\* The `microsoft/onnxruntime` GitHub API entry returned an unexpectedly small star count
(291) on the date; treat that number as unreliable and verify the repository before citing it.

## 4. Comparison

Legend: **Strong** = documented, first-class support; **Partial** = available with caveats;
**Weak/None** = not suitable or not documented. Assessments are architectural judgments based
on the official docs above, not measurements.

| Criterion | llama.cpp | Ollama | vLLM | mistral.rs | Candle |
|---|---|---|---|---|---|
| Rust integration | External process + HTTP; optional FFI bindings (`llama-cpp-2`, non-semver) | External process + HTTP (REST/OpenAI-compatible) | External process + HTTP (Python server) | Native Rust crate/SDK + HTTP server | Native Rust library |
| CPU inference | Strong (optimized ggml; BLAS options) | Strong (uses its own engine; llama.cpp lineage) | Partial (CPU backend exists, server-oriented) | Strong | Strong |
| GPU acceleration | CUDA, Metal, Vulkan, ROCm/HIP, SYCL, OpenCL, MUSA (build-dependent) | Auto-detected (CUDA, Metal, ROCm; CPU fallback) | NVIDIA, AMD, Intel + plugins; Linux-first | CUDA, Metal; multi-GPU | CUDA, Metal; no Vulkan/ROCm documented |
| Quantization | GGUF (many types, imatrix), KV cache quant | GGUF via Modelfile/registry | FP8/MXFP/NVFP4/INT8/INT4/GPTQ/AWQ/GGUF | ISQ, UQFF, GGUF, GPTQ/AWQ | llama.cpp-compatible quant types; safetensors/fp16/bf16 |
| Model compatibility | Very broad GGUF ecosystem; multimodal via mmproj | Ollama library + GGUF import | HF Transformers models, broad but server-focused | Broad HF + GGUF; fewer long-tail models than llama.cpp | Growing set of architectures; examples not a stable API |
| Tool calling | Server-side function calling / tool use for ~any model; schema-constrained JSON | OpenAI-compatible tools (no `tool_choice`) | Tool calling + reasoning parsers | Native tool calling with grammar/strict schema | Not built in; application-level |
| Streaming | Yes (SSE; OpenAI-compatible) | Yes | Yes | Yes | Yes (library streams tokens) |
| Cross-platform | Windows, Linux, macOS, Android; mobile builds documented | Windows, Linux, macOS | Primarily Linux server | Windows, Linux, macOS | Windows, Linux, macOS, WASM |
| Deployment complexity | Single C++ binary + model file; build matrix per backend | Single Go binary that installs a daemon and manages models | Python env, CUDA stack, GPU server | Rust crate compile (long) or server binary | Compile into app; long build; you write serving logic |
| Licensing | MIT | MIT | Apache-2.0 | MIT | Apache-2.0 OR MIT |
| Maintenance (2026-12-24) | Very active, daily commits, large maintainer list | Very active | Very active | Active | Active |
| Security surface | Server has optional dangerous built-in tools/MCP/web UI — must be disabled; parses untrusted GGUF/chat templates | Daemon with local API, model registry, cloud sign-in features | Server assumes trusted network; not desktop | Built-in agentic loop/code execution must be disabled if used | Library: parser/model bugs are in-process |

### 4.1 Observations

- **llama.cpp is the de-facto GGUF runtime.** It has the broadest backend and quantization
  coverage and a mature OpenAI-compatible server with tool calling and streaming. Its server
  also ships powerful optional agent features (file/shell tools, MCP proxy, web UI) that are
  explicitly warned as unsafe in untrusted environments — Veyra must launch it with those
  disabled and bound to loopback.
- **Ollama is convenient for end users** and exposes an OpenAI-compatible subset, but it is
  an application/daemon with its own model store, registry and (optional) cloud account
  features. Bundling it would duplicate Veyra's model management and add a second update
  channel; supporting it as an *external* OpenAI-compatible backend is cheap.
- **vLLM is a server for GPU-rich Linux hosts**, not a desktop runtime. It is a plausible
  optional backend for a future "powerful LAN host" adapter, not the default.
- **mistral.rs is the strongest native-Rust server option** with tool calling, Metal/CUDA and
  hardware-aware tuning, and is a credible second adapter once the abstraction is proven.
- **Candle is a framework, not a runtime product.** It is attractive for embedding small
  models (Whisper for speech, embeddings) in-process and as a future pure-Rust LLM adapter,
  but Veyra would own chat templates, tool parsing, sampling and serving.
- **No runtime is linked into the assistant core.** The engine never sees runtime types.

## 5. Recommendation

### 5.1 Initial strategy (proposed, pending spike S-1)

1. **Primary runtime: managed `llama.cpp` (`llama-server`) sidecar over loopback HTTP.**
   - Veyra ships or locates a `llama-server` binary per platform/backend (bundling policy is
     an open decision, D-04), starts it per loaded model on `127.0.0.1` with a random port
     and per-launch bearer token, and speaks its OpenAI-compatible API.
   - Disable every optional server capability Veyra does not need: web UI (`--no-ui`),
     built-in tools (`--tools` not enabled), MCP proxy, CORS, metrics/props endpoints.
   - Normalize its SSE stream, tool calls, reasoning fields, usage and finish reasons behind
     `InferenceRuntime`.
2. **Generic `openai_compat` adapter** for user-managed local servers (Ollama, LM Studio,
   mistral.rs serve, llama-server, vLLM) configured by URL + optional token, loopback-only
   by default. This covers most alternative runtimes without writing N adapters.
3. **Mock runtime** for tests and deterministic contract tests.
4. **Defer in-process Candle/mistral.rs adapters** until a concrete requirement appears
   (e.g. no external binary, embeddings/speech in-process, or GPU backend llama.cpp lacks).

### 5.2 Why not the alternatives as the initial primary

| Alternative | Why not primary now |
|---|---|
| Ollama bundled | Duplicates model management; adds a daemon with its own registry and cloud features; OpenAI-compatible subset lacks `tool_choice`. Kept as external `openai_compat` option. |
| vLLM | Linux/Python/GPU-server oriented; heavy deployment for desktop users; not needed for single-user local inference. |
| mistral.rs as primary | Promising but younger adapter surface; crate/repo version lag observed; compiling into the app increases build complexity. Candidate second adapter. |
| Candle as primary | Framework, not a runtime: Veyra would implement model loading, chat templates, tool parsing and serving; narrower model coverage than llama.cpp. Good for specific in-process tasks later. |
| Linking llama.cpp via FFI | Faster startup and no HTTP hop, but couples C++ builds, ABI and crash faults into the host process and reintroduces non-semver bindings. Process isolation is worth the loopback hop. |

### 5.3 Why this is not lock-in

- The engine depends only on `InferenceRuntime` ([INTERFACE_CONTRACTS.md](INTERFACE_CONTRACTS.md) §3).
- The OpenAI-compatible adapter already covers Ollama, LM Studio, mistral.rs and vLLM servers.
- Adapter-specific flags live in `veyra-inference`; swapping the primary adapter is a new
  crate/module and configuration change, not an engine change.
- Contract tests run against mock and any adapter; removing the llama.cpp adapter must leave
  the workspace (minus that module) compiling and passing.

## 6. Managed sidecar design and security requirements

When `veyra-hostd` starts `llama-server`:

- Bind `127.0.0.1` only, random free port, pass an API key generated per launch via
  environment/argument, never log it.
- Run with `--no-ui`; do not enable `--tools`, MCP proxy, CORS, or the web UI; disable
  metrics/props endpoints unless explicitly needed for local health.
- Working directory and model path restricted to the verified model store; no shell
  interpolation when spawning (argument array).
- Capture stdout/stderr into bounded rotating logs; redact prompts if the server logs them
  (do not enable verbose request logging in production).
- Health check `/health` (or equivalent) before accepting turns; readiness timeout; crash
  detection; lazy restart with backoff; one restart loop guard.
- Graceful shutdown (SIGTERM/Ctrl-C equivalent) then kill after timeout; child process
  reaped; no orphan processes on host exit.
- Treat GGUF metadata (architecture, chat template) as untrusted. Prefer vetted built-in chat
  templates per model family where possible; never allow model metadata to invoke tools or
  execute code by itself.
- Memory limits: the runtime manager reserves estimated memory before load; on load failure
  due to OOM, report `resource_exhausted` with a clear message and suggest a smaller
  quantization.

## 7. Adapter abstraction requirements

1. **Normalized request/response/event model** (see INTERFACE_CONTRACTS §3): text,
   reasoning, tool calls, usage, finish reason, error.
2. **Capability descriptor per runtime and per model**: streaming, tool calling, JSON schema,
   reasoning, vision/audio (future), embeddings, context window, backends.
3. **Capability negotiation**: if the runtime/model cannot do native tool calling, the engine
   marks tools unavailable; no silent prompt-based emulation in Phase 1.
4. **Cancellation** propagates to the HTTP request and to the sidecar (drop connection or
   explicit stop endpoint).
5. **Errors mapped** to the core taxonomy; no runtime strings as codes.
6. **Timeouts**: connect, first token, idle stream, total turn; configurable.
7. **No runtime-specific types** in `veyra-core`, `veyra-engine`, `veyra-protocol`.

## 8. Phase 1 technical spike S-1 (must pass before ADR-0009 is accepted)

1. Build/obtain `llama-server` for Linux x64 (current dev machine, NVIDIA MX250 2 GiB) and
   confirm CPU + CUDA/Vulkan device listing via a health/probe endpoint.
2. Launch it from a small Rust harness with loopback bind, per-launch token and `--no-ui`;
   confirm no non-loopback listener (`ss -ltnp`).
3. Stream a small GGUF (≤ 1–2 GiB, e.g. a 0.5–1.5B Q4_K_M model) through the adapter;
   verify text deltas, cancellation, usage and error mapping.
4. Exercise a tool-calling model/template; confirm tool call arguments arrive as valid JSON
   and are not executed by the server.
5. Measure: startup time, first-token latency, decode tok/s, RSS/VRAM for one small model on
   the MX250 and on CPU. Record hardware, binary build flags and model hash with the numbers.
6. Verify graceful shutdown and no orphan process after host crash/kill.
7. Record results in a Phase 1 spike report; if the sidecar approach fails a criterion, fall
   back to evaluating mistral.rs or in-process Candle before accepting ADR-0009.

## 9. Open questions

- **D-04:** bundle `llama-server` binaries or require/guide users to install them? (Affects
  distribution size, update cadence, code signing, license notices.)
- **D-05:** accept ADR-0009 after spike S-1.
- How to handle per-platform GPU builds (CUDA versions, ROCm, Vulkan, Metal) without shipping
  an unmanageable binary matrix. Possible answer: CPU/Metal baseline bundled, GPU backends
  opt-in downloads verified by hash.
- Whether to add `mistral.rs` or in-process Candle adapters in Phase 2+.

## 10. Sources (accessed 2026-12-24)

- llama.cpp repository and README: https://github.com/ggml-org/llama.cpp
- llama.cpp build documentation: https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md
- llama-server documentation: https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md
- Ollama repository: https://github.com/ollama/ollama
- Ollama OpenAI compatibility docs: https://docs.ollama.com/api/openai-compatibility
- vLLM repository and README: https://github.com/vllm-project/vllm
- mistral.rs repository and README: https://github.com/EricLBuehler/mistral.rs
- Candle repository and README: https://github.com/huggingface/candle
- Burn repository: https://github.com/tracel-ai/burn
- `ort` repository: https://github.com/pykeio/ort
- MLX repository: https://github.com/ml-explore/mlx
- `llama-cpp-2` crate README: https://github.com/utilityai/llama-cpp-rs
- GitHub REST API repository metadata (`/repos/{owner}/{repo}`) and crates.io API
  (`/api/v1/crates/{crate}`), queried 2026-12-24.
