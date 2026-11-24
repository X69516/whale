#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

#[cfg(unix)]
use tokio::net::UnixStream;

#[cfg(unix)]
use crate::error::{IpcError, IpcResult};

/// OS-verified credentials of a connected Unix domain socket peer.
#[cfg(unix)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PeerCredentials {
    pub uid: u32,
    pub gid: u32,
    pub pid: Option<i32>,
}

/// Default-deny policy governing which OS peer credentials may connect over IPC.
#[cfg(unix)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeerPolicy {
    pub allowed_uids: Vec<u32>,
    pub allowed_gids: Vec<u32>,
    pub require_pid: bool,
}

#[cfg(unix)]
impl PeerPolicy {
    /// Creates a policy allowing only the specified user IDs.
    pub fn allow_uids(uids: impl IntoIterator<Item = u32>) -> Self {
        Self {
            allowed_uids: uids.into_iter().collect(),
            allowed_gids: Vec::new(),
            require_pid: true,
        }
    }

    /// Creates a policy allowing only peers running under the current process UID.
    pub fn current_user() -> IpcResult<Self> {
        let uid = std::fs::metadata("/proc/self")?.uid();
        Ok(Self::allow_uids([uid]))
    }

    /// Evaluates `credentials` against this policy using default-deny semantics.
    pub fn verify(&self, credentials: &PeerCredentials) -> IpcResult<()> {
        if self.require_pid && credentials.pid.is_none() {
            return Err(IpcError::MissingPeerProcessId);
        }

        if !self.allowed_uids.contains(&credentials.uid) {
            return Err(IpcError::UnauthorizedPeer {
                uid: credentials.uid,
                gid: credentials.gid,
            });
        }

        if !self.allowed_gids.is_empty() && !self.allowed_gids.contains(&credentials.gid) {
            return Err(IpcError::UnauthorizedPeer {
                uid: credentials.uid,
                gid: credentials.gid,
            });
        }

        Ok(())
    }
}

/// Extracts and verifies OS peer credentials (`SO_PEERCRED`) from a Unix socket stream.
#[cfg(unix)]
pub fn authenticate_peer(stream: &UnixStream, policy: &PeerPolicy) -> IpcResult<PeerCredentials> {
    let raw = stream.peer_cred()?;
    let credentials = PeerCredentials {
        uid: raw.uid(),
        gid: raw.gid(),
        pid: raw.pid(),
    };

    policy.verify(&credentials)?;
    Ok(credentials)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn default_policy_denies_all_peers() {
        let policy = PeerPolicy::default();
        let creds = PeerCredentials {
            uid: 1000,
            gid: 1000,
            pid: Some(42),
        };

        assert!(matches!(
            policy.verify(&creds),
            Err(IpcError::UnauthorizedPeer {
                uid: 1000,
                gid: 1000
            })
        ));
    }

    #[test]
    fn allows_matching_uid_and_rejects_mismatch() {
        let policy = PeerPolicy::allow_uids([1000]);

        let valid = PeerCredentials {
            uid: 1000,
            gid: 1000,
            pid: Some(123),
        };
        let invalid = PeerCredentials {
            uid: 1001,
            gid: 1000,
            pid: Some(124),
        };

        assert!(policy.verify(&valid).is_ok());
        assert!(matches!(
            policy.verify(&invalid),
            Err(IpcError::UnauthorizedPeer {
                uid: 1001,
                gid: 1000
            })
        ));
    }

    #[test]
    fn rejects_missing_pid_when_required() {
        let policy = PeerPolicy::allow_uids([1000]);
        let creds = PeerCredentials {
            uid: 1000,
            gid: 1000,
            pid: None,
        };

        assert!(matches!(
            policy.verify(&creds),
            Err(IpcError::MissingPeerProcessId)
        ));
    }
}
