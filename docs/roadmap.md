# Whale Roadmap

## v0.1.0 — Foundation
- [x] Workspace structure
- [x] serverd
- [x] supervisord
- [x] whale-cli
- [x] TCP listener
- [x] Basic lifecycle
- [x] Graceful shutdown

## v0.2.0 — Core Infrastructure
- [x] Configuration management (`whale-config` validation and environment overrides)
- [x] Shared error types (`whale-core::WhaleError` / `ErrorCode`, `ConfigError` / `ConfigErrorCode`)
- [x] Core abstractions (`whale-core` primitives and `whale-runtime` component registry/manager/hooks)
- [x] Improved logging (`whale-logging` with `Pretty`, `Compact`, and `Json` formatters)
- [x] Application lifecycle states (`Initializing`, `Ready`, `Running`, `ShuttingDown`, `Stopped`, `Failed`)

## v0.3.0 — Network Layer
- [x] TCP hardening (`whale-tcp` connection limits, timeouts, `TCP_NODELAY`, graceful shutdown)
- [x] HTTP parsing (`whale-http` strict HTTP/1.x parser, smuggling checks, response serializer, `serverd` integration)
- [x] Request limits (`whale-http::HttpLimits` for request line, headers, header count, body size, timeout)
- [x] TLS support (`whale-tls` TLS 1.2/1.3 acceptor via `rustls` with handshake timeouts)

## v0.4.0 — IPC
- [x] IPC transport (`whale-ipc` Unix domain socket listener and length-prefixed framing)
- [x] Internal protocol (`whale-protocol` message headers, kinds, binary codec, streaming `FrameDecoder`)
- [x] Message validation (`whale-protocol::MessageValidationPolicy` and validated `IpcConnection` messaging)
- [x] Peer authentication (`whale-ipc` `SO_PEERCRED` verification via `PeerPolicy` and `authenticate_peer`)

## v0.5.0 — Identity and Policy
- [x] Component identity (`whale-identity` `ComponentIdentity`, `Subject`, `CredentialMetadata`)
- [x] Authorization engine (`whale-policy::PolicyEngine` with auditable `PolicyDecision` and `enforce`)
- [x] Default-deny policies (fail-closed evaluation where explicit `Deny` overrides `Allow`)
- [x] Policy evaluation (subject, action, resource, and credential matching)

## v0.6.0 — Worker Management
- [x] Worker lifecycle (`whale-worker::WorkerHandle`, `WorkerSpec`, restart tracking)
- [x] Worker registry (`whale-supervisor::WorkerRegistry` and `WorkerSupervisor` capacity enforcement)
- [x] Resource accounting (`ResourceBudget`, `ResourceUsage`, aggregate usage, budget-exceeded enforcement)

## v0.7.0 — Sandboxing
- [x] OS-level isolation (`whale-sandbox::SandboxProfile` and `/proc/self/status` `ProcessIsolationStatus`)
- [x] Linux capabilities (`CapabilityPolicy` with `PR_SET_NO_NEW_PRIVS` and `PR_SET_DUMPABLE` enforcement)
- [x] Seccomp (`SeccompProfile` allowlist compilation and kernel BPF installation via `seccompiler`)
- [x] Filesystem restrictions (`FilesystemPolicy` default-deny path allowlists and traversal protection)
- [x] Resource restrictions (`OsResourceLimits` applying POSIX `setrlimit` bounds)

## v0.8.0 — Zero Trust Integration
- [x] End-to-end authorization (`serverd` request pipeline using `whale-router`, `whale-policy`, and `whale-identity`)
- [x] Capability-based access (`whale-router::Capability` and `CapabilitySet` per-route enforcement)
- [x] Security auditing (`AuditRecorder` recording `AccessGranted` and `AccessDenied` decisions)
- [x] Isolation verification (`whale-sandbox::verify_isolation` and `supervisord` process status checks)

## v0.9.0 — Hardening
- [x] Threat model ([docs/threat-model.md](threat-model.md) STRIDE and trust-boundary analysis)
- [x] Security testing (smuggling, CRLF injection, path traversal, capability & policy bypass, IPC peer auth tests)
- [x] Fuzzing (deterministic corpus fuzzing harnesses for `whale-http` and `whale-protocol` decoders)
- [x] Failure testing (truncated IPC frames, stalled timeouts, failing audit sinks, worker budget exhaustion)
- [x] Documentation (`README.md`, `CHANGELOG.md`, `docs/architecture.md`, `docs/threat-model.md`, `docs/roadmap.md`)

## v1.0.0 — Stable Release
- [x] Stable architecture ([docs/architecture.md](architecture.md))
- [x] Complete documentation (`README.md`, `CHANGELOG.md`, `docs/threat-model.md`, `docs/security-review.md`, `docs/roadmap.md`)
- [x] Security review ([docs/security-review.md](security-review.md))
- [x] Release (`v1.0.0`)
