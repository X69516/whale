# Whale Architecture

## Overview

Whale is designed around separation of responsibilities
and minimizing the amount of trusted code.

The architecture consists of two primary planes.

## Data Plane

The data plane is responsible for handling external traffic.

Primary application:
- `serverd`

Components:
- TCP transport (`whale-tcp`) — implemented
- TLS transport (`whale-tls`) — implemented (`TlsAcceptor`, TLS 1.2/1.3)
- HTTP processing (`whale-http`) — implemented (HTTP/1.x parser, limits, response serializer)
- Routing (`whale-router`) — planned
- Request dispatch — planned

## Control Plane

The control plane is responsible for managing execution
and system resources.

Primary application:
- `supervisord`

Components:
- Core primitives and lifecycle state machine (`whale-core`, `whale-runtime`) — implemented
- Configuration and logging (`whale-config`, `whale-logging`) — implemented
- Audit (`whale-audit`) — implemented (`AuditRecorder`, `AuditSink`, `AuditEvent`)
- Identity verification (`whale-identity`) — initial primitives implemented (`ComponentIdentity`, `Subject`, `CredentialMetadata`)
- Worker lifecycle & process management (`whale-supervisor`, `whale-worker`) — planned
- Sandbox configuration (`whale-sandbox`) — planned

## Communication

The applications are intended to communicate through
a dedicated IPC mechanism (`whale-ipc` and `whale-protocol`), which currently
provides length-prefixed Unix domain socket framing and a binary message codec
with streaming `FrameDecoder`.

IPC peer authentication and policy-enforced authorization (`whale-policy`) are
planned as independent security requirements.

## Security Principles

- Zero Trust
- Least Privilege
- Default Deny
- Process Isolation
- Explicit Identity
- Resource Limits
- Auditable Decisions

## Current Implementation

The workspace has completed the **v0.2.0 Core Infrastructure** and **v0.3.0 Network Layer**
milestones, along with initial foundations for **v0.4.0 IPC** (`whale-ipc`, `whale-protocol`)
and **v0.5.0 Identity** (`whale-identity`).

Planned crates (`whale-router`, `whale-policy`, `whale-worker`, `whale-supervisor`,
`whale-sandbox`) remain stubs pending their respective roadmap milestones.
