# Whale Threat Model

## 1. Scope and System Model

Whale is a security-oriented HTTP server split into two privilege-separated planes:

- **Data Plane (`serverd`)**: Accepts untrusted external TCP/TLS/HTTP traffic, enforces transport and request bounds, authenticates/authorizes routes via capability and default-deny policies, and emits security audit events.
- **Control Plane (`supervisord`)**: Supervises worker lifecycles, tracks resource budgets, verifies OS-level sandbox isolation, and records lifecycle/security audit events.
- **Inter-Process Communication (`whale-ipc` + `whale-protocol`)**: Connects control and data planes over Unix domain sockets with OS peer credential checks and versioned binary framing.
- **Operator CLI (`whale-cli`)**: Validates configuration and inspects sandbox isolation state.

## 2. Trust Boundaries

| Boundary | Untrusted Side | Trusted / Enforcing Side | Primary Controls |
|---|---|---|---|
| **TB-1: Network Ingress** | Remote TCP clients | `whale-tcp`, `whale-tls`, `whale-http` | Connection semaphore, timeouts, `TLS 1.2/1.3`, strict HTTP/1.x parser & `HttpLimits` |
| **TB-2: Request Authorization** | Parsed `HttpRequest` | `whale-router`, `whale-policy`, `whale-identity`, `whale-audit` | Capability checks, default-deny `PolicyEngine`, explicit `Deny` precedence, `AuditRecorder` |
| **TB-3: Plane-to-Plane IPC** | Local socket peers | `whale-ipc`, `whale-protocol` | `SO_PEERCRED` (`PeerPolicy`), frame size limits, `MessageValidationPolicy` sender pinning |
| **TB-4: Worker Execution** | Isolated workers | `whale-supervisor`, `whale-worker`, `whale-sandbox` | `WorkerSupervisor` budgets & restart limits, `setrlimit`, `PR_SET_NO_NEW_PRIVS`, `PR_SET_DUMPABLE=0`, FS path allowlists |

## 3. Threat Analysis (STRIDE)

### Spoofing
- **Threat**: Spoofed IPC component identity (`sender` field in `ProtocolMessage`) or unauthorized local process connecting to Unix IPC socket.
- **Mitigations**:
  - `whale-ipc::authenticate_peer` verifies kernel `SO_PEERCRED` (`uid`, `gid`, `pid`) via `PeerPolicy` (default-deny).
  - `whale-protocol::MessageValidationPolicy` pins `expected_sender: Option<ComponentId>` and rejects zero sender IDs.
  - `whale-identity::Subject::Anonymous` is explicitly rejected by `SubjectMatcher::AnyComponent` and `Route::requiring_authentication()`.

### Tampering
- **Threat**: HTTP request smuggling (CL.TE, TE.CL, duplicate `Content-Length`, obsolete header folding, whitespace before `:`), CRLF header injection, path traversal (`..`).
- **Mitigations**:
  - `whale-http::parse_request` rejects duplicate `Content-Length`, simultaneous `Transfer-Encoding` + `Content-Length`, `obs-fold` lines, whitespace before `:`, non-ASCII/control header values, and missing/duplicate `Host` in HTTP/1.1.
  - `Header::new` validates RFC 9110 token/value characters on response construction as well.
  - `whale-router::RouteMatcher` and `whale-sandbox::FilesystemPolicy` reject `..` path traversal segments.

### Repudiation
- **Threat**: Security-relevant allow/deny decisions or worker failures occurring without an auditable record.
- **Mitigations**:
  - `whale-router::Router::authorize` records `AuditEventKind::AccessGranted` and `AuditEventKind::AccessDenied` via `AuditRecorder`.
  - `supervisord` records `ApplicationStarted` / `ApplicationStopped` and `whale-audit` propagates `AuditSink` failures explicitly.

### Information Disclosure
- **Threat**: Core dumps leaking TLS keys or credentials; TLS protocol downgrade to TLS 1.0/1.1; secret material in `CredentialMetadata`.
- **Mitigations**:
  - `whale-sandbox::OsResourceLimits` sets `RLIMIT_CORE = 0` and `CapabilityPolicy` sets `PR_SET_DUMPABLE = 0`.
  - `whale-tls::TlsAcceptor` permits only TLS 1.2 and TLS 1.3 (`rustls` + `ring`), with bounded handshake timeouts.
  - `whale-identity::CredentialMetadata` carries only metadata (`CredentialKind`), never secret tokens or key bytes.

### Denial of Service (DoS)
- **Threat**: Connection exhaustion, slowloris partial HTTP/TLS reads, oversized headers/bodies/IPC frames, infinite worker crash-restart loops, memory/FD exhaustion.
- **Mitigations**:
  - `whale-tcp::TcpServer` enforces `max_connections` semaphore, `connection_timeout`, `shutdown_timeout`, and `TCP_NODELAY`.
  - `whale-http::HttpLimits` caps `max_request_line_bytes`, `max_header_bytes`, `max_header_count`, `max_body_bytes`, and `request_timeout`.
  - `whale-tls::TlsAcceptor` enforces `handshake_timeout`.
  - `whale-ipc::IpcConfig` and `whale-protocol::constants` cap maximum frame/payload sizes and operation timeouts.
  - `whale-supervisor::WorkerSupervisor` enforces `max_workers`, `restart_limit`, and `ResourceBudget`.

### Elevation of Privilege
- **Threat**: Privileged syscalls, setuid binary execution (`execve`), or capability retention by workers.
- **Mitigations**:
  - `whale-sandbox::CapabilityPolicy` enables `PR_SET_NO_NEW_PRIVS` and `CapabilityPolicy::drop_all()`.
  - `whale-sandbox::ProcessIsolationStatus` and `verify_isolation` inspect `/proc/self/status` (`NoNewPrivs`, `CapEff`, `Seccomp`).
  - Workspace crates enforce `#![forbid(unsafe_code)]`.

## 4. Residual Risks & Tracked Gaps

- **Kernel Seccomp BPF Installation (`v0.7.0`)**: `whale-sandbox::SeccompProfile` defines and validates the syscall allowlist model, and `verify_isolation` flags `seccomp_mode == 0` as non-compliant, but kernel `prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, ...)` installation is not yet wired in-kernel.
- **Multi-process Worker Spawning**: `supervisord` and `serverd` currently operate as separate binaries without automated spawning of sandboxed child worker OS processes over IPC yet.
- **Runtime TLS Listener Wiring**: `whale-tls::TlsAcceptor` is implemented and tested independently, pending direct configuration wiring in `serverd` (`WhaleConfig` TLS fields).
