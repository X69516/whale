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
- Identity verification (`whale-identity`) — implemented (`ComponentIdentity`, `Subject`, `CredentialMetadata`)
- Policy engine (`whale-policy`) — implemented (`PolicyEngine` default-deny authorization)
- Worker lifecycle & process management (`whale-supervisor`, `whale-worker`) — planned
- Sandbox configuration (`whale-sandbox`) — planned

## Communication

The applications are intended to communicate through
a dedicated IPC mechanism (`whale-ipc` and `whale-protocol`), which provides
length-prefixed Unix domain socket framing, `SO_PEERCRED` peer authentication
(`PeerPolicy`), and `MessageValidationPolicy` enforcement over binary `ProtocolMessage` frames.

## Security Principles

- Zero Trust
- Least Privilege
- Default Deny
- Process Isolation
- Explicit Identity
- Resource Limits
- Auditable Decisions

## Current Implementation

The workspace has completed milestones **v0.1.0 Foundation** through **v0.5.0 Identity and Policy**
(`whale-core`, `whale-runtime`, `whale-config`, `whale-logging`, `whale-audit`,
`whale-tcp`, `whale-http`, `whale-tls`, `whale-ipc`, `whale-protocol`, `whale-identity`, `whale-policy`).

Planned crates (`whale-router`, `whale-worker`, `whale-supervisor`, `whale-sandbox`)
remain stubs pending **v0.6.0+** roadmap milestones.
