# Whale

**Whale** is a security-oriented HTTP server written in Rust.

The project explores a security-first server architecture based on
Zero Trust principles, process isolation, and attack surface minimization.

## Project goals

- Minimize the attack surface.
- Separate control plane and data plane.
- Apply least-privilege principles.
- Isolate request execution.
- Implement explicit identity and authorization.
- Provide auditable security decisions.

## Architecture

Whale is organized as a Cargo workspace.

### Applications

| Application | Responsibility |
|---|---|
| `serverd` | Network server (data plane) |
| `supervisord` | Process and worker supervision (control plane) |
| `whale-cli` | Command-line interface |

### Libraries

| Crate | Responsibility | Status |
|---|---|---|
| `whale-core` | Shared primitives, component IDs, lifecycle states, error types | Implemented |
| `whale-runtime` | Component registry, manager, and async lifecycle hooks | Implemented |
| `whale-config` | Validated runtime configuration and env overrides | Implemented |
| `whale-logging` | Unified `tracing` initialization (`pretty`, `compact`, `json`) | Implemented |
| `whale-audit` | Security audit events, severity levels, and recorder sinks | Implemented |
| `whale-tcp` | Hardened TCP listener, connection limits, timeouts, graceful shutdown | Implemented |
| `whale-http` | Strict HTTP/1.x parser, request limits, response serializer | Implemented |
| `whale-tls` | TLS 1.2/1.3 acceptor (`rustls`) with handshake timeouts | Implemented |
| `whale-ipc` | Unix domain socket IPC transport, peer authentication, framed messaging | Implemented |
| `whale-protocol` | Internal binary codec, streaming `FrameDecoder`, message validation policy | Implemented |
| `whale-identity` | Component identities, subjects, and credential metadata | Implemented |
| `whale-policy` | Default-deny Zero Trust authorization engine | Implemented |
| `whale-router` | Capability-aware Zero Trust HTTP router with policy & audit hooks | Implemented |
| `whale-worker` | Worker specifications, lifecycle tracking, and resource budgets | Implemented |
| `whale-supervisor` | Worker registry, supervision, restarts, and resource accounting | Implemented |
| `whale-sandbox` | OS resource limits, capability/prctl hardening, FS policy, isolation verification | Implemented |

## Current status

**Version: 1.0.0** (All roadmap milestones **v0.1.0 – v1.0.0** completed)

Implemented:
- Cargo workspace, CI checks (`rustfmt`, `clippy -D warnings`, tests), and application entrypoints (`serverd`, `supervisord`, `whale-cli` with `check-config` and `check-sandbox`).
- Core primitives, lifecycle state machine (`Initializing` → `Ready` → `Running` → `ShuttingDown` → `Stopped` / `Failed`), and `whale-runtime` component management.
- Validated configuration (`WhaleConfig::from_env`, including optional TLS paths) and unified structured logging (`whale-logging`).
- Hardened TCP server (`whale-tcp`), strict HTTP/1.x parser with request limits and anti-smuggling checks (`whale-http`), and TLS 1.2/1.3 acceptor (`whale-tls`) integrated into `serverd`.
- Capability-aware Zero Trust routing (`whale-router`), default-deny authorization (`whale-policy`), and identity primitives (`whale-identity`).
- `serverd` end-to-end Zero Trust HTTP request pipeline (`GET /`, `GET /health`, `/admin` protected, security decision auditing).
- `supervisord` audit recording (`whale-audit`), worker supervision (`whale-supervisor`, `whale-worker`), and isolation verification (`whale-sandbox`).
- IPC transport with `SO_PEERCRED` peer authentication (`whale-ipc`) and validated internal protocol framing (`whale-protocol`).
- OS sandbox hardening (`whale-sandbox`): `setrlimit`, `PR_SET_NO_NEW_PRIVS`, `PR_SET_DUMPABLE=0`, filesystem allowlists, and seccomp-BPF filter compilation/installation via `seccompiler`.
- Threat model ([docs/threat-model.md](docs/threat-model.md)), security review ([docs/security-review.md](docs/security-review.md)), deterministic parser fuzzing harnesses, security regression tests, and failure-mode tests.

## Requirements

- Rust edition 2024
- Cargo
- Tokio-compatible platform (Unix required for `whale-ipc` listener)

## Build

```bash
cargo build --workspace
```

## Run

```bash
cargo run -p serverd
```

```bash
cargo run -p supervisord
```

## Test

```bash
cargo test --workspace
```

## Configuration

The runtime supports the following environment variables:

| Variable | Default | Description |
|---|---|---|
| `WHALE_LISTEN_ADDR` | `127.0.0.1:8080` | TCP socket address bound by `serverd` |
| `WHALE_MAX_CONNECTIONS` | `1024` | Maximum concurrent TCP connections (`1..=100000`) |
| `WHALE_TLS_CERT_PATH` | *(unset)* | Optional PEM certificate chain path to enable TLS in `serverd` |
| `WHALE_TLS_KEY_PATH` | *(unset)* | Optional PEM private key path (required when `WHALE_TLS_CERT_PATH` is set) |
| `WHALE_LOG_LEVEL` | `info` | Default log level (`trace`, `debug`, `info`, `warn`, `error`) |
| `WHALE_LOG_FORMAT` | `pretty` | Log output format (`pretty`, `compact`, `json`) |
| `RUST_LOG` | *(unset)* | Optional `tracing` filter directive overriding `WHALE_LOG_LEVEL` |

## License

MIT
