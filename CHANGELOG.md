# Changelog

All notable changes to Whale are documented here.

## [1.0.0] - 2026-11-24

### Added
- `whale-core`: `ComponentId`, `WhaleError` / `ErrorCode`, `Component`, `ComponentLifecycle`, and `LifecycleState` (including `Running`).
- `whale-runtime`: `ComponentRegistry`, `ComponentManager`, `LifecycleHooks`, and `ManagedComponent` integrated into the workspace.
- `whale-config`: Validated `WhaleConfig`, `ServerConfig` (with optional TLS paths), `SupervisorConfig`, `LogConfig`, `LogFormat`, and `WhaleConfig::from_env` overrides.
- `whale-logging`: Unified `tracing` initialization supporting `pretty`, `compact`, and `json` formats, wired into `serverd` and `supervisord`.
- `whale-audit`: `AuditEvent`, `AuditSeverity`, `AuditSource`, `AuditSink`, and `AuditRecorder`.
- `whale-tcp`: Hardened `TcpLimits` (including `nodelay` and `shutdown_timeout` validation), `TcpConnection` stream access, and connection limit/timeout integration tests.
- `whale-http`: Strict HTTP/1.x parser, `HttpLimits` enforcement, request-smuggling protections, `HttpResponse` serializer, and `serverd` HTTP request handling.
- `whale-tls`: `TlsConfig`, `TlsVersion` (TLS 1.2/1.3), and `TlsAcceptor` built on `rustls` with bounded handshake timeouts, integrated into `serverd`.
- `whale-ipc` & `whale-protocol`: Unix domain socket `IpcListener`, framed `IpcConnection`, `SO_PEERCRED` peer authentication (`PeerPolicy`, `authenticate_peer`), `ProtocolMessage` binary codec, streaming `FrameDecoder`, and `MessageValidationPolicy`.
- `whale-identity`: `ComponentIdentity`, `Subject`, `CredentialKind`, `CredentialMetadata`, and `IdentityError`.
- `whale-policy`: Default-deny `PolicyEngine`, `PolicyRule`, `PolicyRequest`, `PolicyDecision`, and `AccessDenied`.
- `whale-worker` & `whale-supervisor`: `WorkerId`, `WorkerSpec`, `WorkerHandle`, `ResourceBudget`, `ResourceUsage`, `WorkerRegistry`, and `WorkerSupervisor` integrated with `supervisord`.
- `whale-sandbox`: `SandboxProfile`, `OsResourceLimits` (`setrlimit`), `CapabilityPolicy` (`PR_SET_NO_NEW_PRIVS`, `PR_SET_DUMPABLE`), `FilesystemPolicy`, `SeccompProfile` with `seccompiler` BPF compilation/installation, `ProcessIsolationStatus`, and `verify_isolation`.
- `whale-router`: Capability-aware Zero Trust `Router`, `Route`, `CapabilitySet`, and `AuditRecorder` integration wired into `serverd`.
- `whale-cli`: Added `check-config` and `check-sandbox` diagnostic commands.
- Hardening & Release (`v0.9.0`–`v1.0.0`): Added [docs/threat-model.md](docs/threat-model.md), [docs/security-review.md](docs/security-review.md), deterministic fuzz-corpus tests (`whale-http`, `whale-protocol`), IPC failure tests (`whale-ipc`), and Zero Trust security tests (`whale-router`).

### Changed
- Bumped workspace version to `1.0.0`.
- Removed obsolete/duplicate leftover source files across `whale-core`, `whale-config`, and `whale-protocol`.
- Updated [docs/roadmap.md](docs/roadmap.md), [docs/architecture.md](docs/architecture.md), and [README.md](README.md) through `v1.0.0`.

## [0.1.0] - 2026-11-19

### Added
- Initial Cargo workspace.
- Separate `serverd` and `supervisord` applications.
- Initial `whale-cli` application.
- Basic TCP server implementation with connection limits, timeouts, and graceful shutdown.
- Signal handling and structured logging.
- Initial crate structure and project documentation.
