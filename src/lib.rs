//! SigmaOS Pledge & Caps
//!
//! Declarative capability-based privilege reduction.
//! After process initialization, callers declare the minimum
//! capability set they need; all others are dropped irrevocably.
//!
//! Analogous to OpenBSD's `pledge()` syscall and Linux `prctl(PR_SET_SECCOMP)`,
//! but expressed as a pure SigmaOS-native API.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use thiserror::Error;

/// Fine-grained capability tokens a SigmaOS process may hold.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Cap {
    /// Open and read files from the filesystem
    FileRead,
    /// Create, write, or unlink files
    FileWrite,
    /// Open outbound network connections
    NetOutbound,
    /// Accept inbound network connections
    NetInbound,
    /// Spawn child processes
    Exec,
    /// Bind to privileged ports (< 1024)
    BindPrivilegedPort,
    /// Modify system clock
    SetClock,
    /// Load or unload kernel modules
    KernelModules,
    /// Change process user/group identity
    SetId,
}

/// An immutable pledge: the set of capabilities this process is allowed to use.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pledge {
    allowed: BTreeSet<Cap>,
    frozen: bool,
}

#[derive(Debug, Error, PartialEq)]
pub enum PledgeError {
    #[error("pledge is already frozen — capabilities cannot be added")]
    AlreadyFrozen,
    #[error("capability {0:?} is not in the allowed set")]
    CapabilityDenied(Cap),
    #[error("pledge must be frozen before capability checks")]
    NotFrozen,
}

impl Pledge {
    /// Create a new pledge with no capabilities.
    pub fn empty() -> Self {
        Self {
            allowed: BTreeSet::new(),
            frozen: false,
        }
    }

    /// Create a pledge pre-loaded with the given capabilities (not yet frozen).
    pub fn with_caps(caps: impl IntoIterator<Item = Cap>) -> Self {
        Self {
            allowed: caps.into_iter().collect(),
            frozen: false,
        }
    }

    /// Allow an additional capability before freezing.
    pub fn allow(&mut self, cap: Cap) -> Result<(), PledgeError> {
        if self.frozen {
            return Err(PledgeError::AlreadyFrozen);
        }
        self.allowed.insert(cap);
        Ok(())
    }

    /// Freeze the pledge. After this, no new capabilities can be added.
    pub fn freeze(&mut self) {
        self.frozen = true;
    }

    /// Check whether a capability is allowed. Pledge must be frozen first.
    pub fn check(&self, cap: &Cap) -> Result<(), PledgeError> {
        if !self.frozen {
            return Err(PledgeError::NotFrozen);
        }
        if self.allowed.contains(cap) {
            Ok(())
        } else {
            Err(PledgeError::CapabilityDenied(cap.clone()))
        }
    }

    /// Return whether the pledge is currently frozen.
    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    /// Count of allowed capabilities.
    pub fn cap_count(&self) -> usize {
        self.allowed.len()
    }

    /// Irrevocably drop a capability (permitted even after freezing).
    pub fn drop_cap(&mut self, cap: &Cap) -> bool {
        self.allowed.remove(cap)
    }

    /// Return true if all capabilities in `self` are also allowed in `other`.
    pub fn is_subset_of(&self, other: &Pledge) -> bool {
        self.allowed.is_subset(&other.allowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Arrange: empty pledge, add FileRead, freeze
    // Act: check(FileRead) and check(NetOutbound)
    // Assert: FileRead ok, NetOutbound denied
    #[test]
    fn test_allowed_cap_passes_denied_cap_fails_aaa() {
        let mut pledge = Pledge::empty();
        pledge.allow(Cap::FileRead).unwrap();
        pledge.freeze();
        assert!(pledge.check(&Cap::FileRead).is_ok());
        assert_eq!(
            pledge.check(&Cap::NetOutbound),
            Err(PledgeError::CapabilityDenied(Cap::NetOutbound))
        );
    }

    // Arrange: pledge, freeze it
    // Act: attempt to allow another cap after freeze
    // Assert: returns AlreadyFrozen error
    #[test]
    fn test_adding_cap_after_freeze_is_error_aaa() {
        let mut pledge = Pledge::empty();
        pledge.freeze();
        assert_eq!(pledge.allow(Cap::Exec), Err(PledgeError::AlreadyFrozen));
    }

    // Arrange: pledge with caps, NOT frozen
    // Act: check a capability
    // Assert: returns NotFrozen error
    #[test]
    fn test_check_before_freeze_returns_not_frozen_aaa() {
        let pledge = Pledge::with_caps([Cap::FileRead, Cap::NetOutbound]);
        assert_eq!(
            pledge.check(&Cap::FileRead),
            Err(PledgeError::NotFrozen)
        );
    }

    // Arrange: pledge with multiple caps
    // Act: freeze, then check cap_count
    // Assert: count matches
    #[test]
    fn test_cap_count_and_freeze_state_aaa() {
        let mut pledge = Pledge::with_caps([Cap::FileRead, Cap::FileWrite, Cap::NetOutbound]);
        assert!(!pledge.is_frozen());
        pledge.freeze();
        assert!(pledge.is_frozen());
        assert_eq!(pledge.cap_count(), 3);
    }

    // Arrange: pledge with BindPrivilegedPort
    // Act: freeze, check KernelModules (not allowed)
    // Assert: CapabilityDenied
    #[test]
    fn test_kernel_modules_denied_when_not_in_set_aaa() {
        let mut pledge = Pledge::with_caps([Cap::BindPrivilegedPort]);
        pledge.freeze();
        assert!(matches!(
            pledge.check(&Cap::KernelModules),
            Err(PledgeError::CapabilityDenied(Cap::KernelModules))
        ));
    }
}

    // Arrange: pledge with FileRead, FileWrite; drop FileWrite
    // Act: check FileWrite after drop
    // Assert: CapabilityDenied
    #[test]
    fn test_drop_cap_removes_capability_aaa() {
        let mut pledge = Pledge::with_caps([Cap::FileRead, Cap::FileWrite]);
        pledge.freeze();
        assert!(pledge.check(&Cap::FileWrite).is_ok());
        pledge.drop_cap(&Cap::FileWrite);
        assert_eq!(
            pledge.check(&Cap::FileWrite),
            Err(PledgeError::CapabilityDenied(Cap::FileWrite))
        );
    }

    // Arrange: narrow pledge {FileRead} vs wide pledge {FileRead, NetOutbound}
    // Act: is_subset_of
    // Assert: narrow ⊆ wide, not vice versa
    #[test]
    fn test_is_subset_of_pledge_aaa() {
        let narrow = Pledge::with_caps([Cap::FileRead]);
        let wide   = Pledge::with_caps([Cap::FileRead, Cap::NetOutbound]);
        assert!(narrow.is_subset_of(&wide));
        assert!(!wide.is_subset_of(&narrow));
    }
