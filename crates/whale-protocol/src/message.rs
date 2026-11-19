
use whale_core::ComponentId;

/// Protocol message payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Ping,

    Pong,

    Shutdown,

    ShutdownAck,

    ComponentReady {
        component_id: ComponentId,
    },

    ComponentFailed {
        component_id: ComponentId,
        reason: String,
    },

    HealthCheck,

    HealthCheckResponse {
        healthy: bool,
    },
}

