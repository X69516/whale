# Whale v1.0.0 Security Review

## 1. Review Scope

This document records the pre-release security review across all 16 library crates and 3 applications (`serverd`, `supervisord`, `whale-cli`) prior to tagging **v1.0.0**.

## 2. Memory & Type Safety

- Every crate in the workspace declares `#![forbid(unsafe_code)]` and `#![deny(missing_debug_implementations)]`.
- Zero `unsafe` blocks exist in any workspace crate or application.
- OS-level primitives (`nix::sys::resource`, `nix::sys::prctl`, `seccompiler::apply_filter`, `tokio::net::UnixStream::peer_cred`) are invoked strictly through safe Rust interfaces.

## 3. Network & Protocol Hardening

- **TCP (`whale-tcp`)**: Bounded concurrent connections via `tokio::sync::Semaphore`, per-connection timeouts, bounded shutdown draining, and `TCP_NODELAY`.
- **TLS (`whale-tls`)**: Only TLS 1.2 and TLS 1.3 (`rustls` + `ring`) are permitted; handshake timeouts prevent stalled TLS handshakes; optional runtime wiring enabled via `WHALE_TLS_CERT_PATH` and `WHALE_TLS_KEY_PATH` in `serverd`.
- **HTTP (`whale-http`)**: Strict HTTP/1.x parser enforcing `HttpLimits` (`max_request_line_bytes`, `max_header_bytes`, `max_header_count`, `max_body_bytes`, `request_timeout`), rejecting duplicate `Content-Length`, simultaneous `Transfer-Encoding` + `Content-Length`, obsolete header folding (`obs-fold`), whitespace before `:`, non-ASCII/control header bytes, and missing/duplicate `Host` in HTTP/1.1.

## 4. Zero Trust Authorization & Auditing

- **Identity (`whale-identity`)**: `CredentialMetadata` models credential kinds without storing secret material; `ComponentIdentity` rejects empty names.
- **Policy (`whale-policy`)**: `PolicyEngine` enforces default-deny evaluation where explicit `Effect::Deny` always overrides `Effect::Allow`.
- **Router (`whale-router`)**: `Router::authorize` requires route registration, optional authentication (`401`), explicit capability membership (`CapabilitySet`, `403`), and `PolicyEngine` approval, emitting `AuditEvent` records (`AccessGranted` / `AccessDenied`) via `AuditRecorder`.

## 5. Control Plane, IPC & Sandboxing

- **IPC & Protocol (`whale-ipc`, `whale-protocol`)**: Unix domain socket `IpcListener::accept_authenticated` enforces OS `SO_PEERCRED` (`PeerPolicy`) before exchanging frames; `MessageValidationPolicy` enforces protocol version, payload size limits, allowed `MessageKind`s, and sender pinning.
- **Workers & Supervision (`whale-worker`, `whale-supervisor`)**: Deterministic `WorkerRegistry` bounds active worker count (`max_workers`), tracks `ResourceBudget` / `ResourceUsage`, and bounds restarts (`restart_limit`).
- **Sandbox (`whale-sandbox`)**: Enforces POSIX `setrlimit` (`RLIMIT_CORE = 0`, `NOFILE`, `AS`, `CPU`, `FSIZE`), Linux `PR_SET_NO_NEW_PRIVS` and `PR_SET_DUMPABLE = 0`, default-deny `FilesystemPolicy` with `..` traversal rejection, and `seccompiler` seccomp-BPF filter compilation & installation.

## 6. Verification Evidence

- Formatting: `cargo fmt --all -- --check`
- Static analysis: `cargo clippy --workspace --all-targets -- -D warnings`
- Automated tests: `cargo test --workspace` (unit tests, integration tests, deterministic parser fuzzing harnesses, IPC failure tests, and Zero Trust security tests)
