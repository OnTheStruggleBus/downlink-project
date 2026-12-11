//! Provisional station-owned model for the first one-channel slice.
//!
//! These in-process types do not define persistence or sideband wire schemas.

use std::num::NonZeroU64;

/// A nonzero local revision number. `next` supports checked progression;
/// the future station write authority must enforce ordering.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Revision(NonZeroU64);

impl Revision {
    pub fn new(value: u64) -> Option<Self> {
        NonZeroU64::new(value).map(Self)
    }

    pub fn value(self) -> u64 {
        self.0.get()
    }

    pub fn next(self) -> Option<Self> {
        self.value().checked_add(1).and_then(Self::new)
    }
}

/// The two station-owned revisions observed while preparing a plan.
/// This pair does not establish atomic publication to Oob.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StationRevisions {
    pub schedule: Revision,
    pub library: Revision,
}

/// A station-local identifier; no Oob channel or PAT mapping is implied.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ChannelId(String);

impl ChannelId {
    pub fn new(value: impl Into<String>) -> Option<Self> {
        nonblank(value.into()).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A station-local library identifier.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ItemId(String);

impl ItemId {
    pub fn new(value: impl Into<String>) -> Option<Self> {
        nonblank(value.into()).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn nonblank(value: String) -> Option<String> {
    if value.is_empty() || value.trim() != value {
        None
    } else {
        Some(value)
    }
}

/// Readiness of an item for a local playout plan. Inspection and staging
/// evidence are future work; callers must supply the observed state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MediaReadiness {
    Pending,
    Inspected,
    Staged,
    Rejected,
}

impl MediaReadiness {
    pub fn advance(self, next: Self) -> Option<Self> {
        match (self, next) {
            (Self::Pending, Self::Inspected | Self::Rejected)
            | (Self::Inspected, Self::Staged | Self::Rejected) => Some(next),
            _ => None,
        }
    }

    pub fn can_play(self) -> bool {
        self == Self::Staged
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revisions_start_above_zero_and_do_not_wrap() {
        assert!(Revision::new(0).is_none());
        assert_eq!(Revision::new(1).unwrap().next().unwrap().value(), 2);
        assert!(Revision::new(u64::MAX).unwrap().next().is_none());
    }

    #[test]
    fn only_inspected_media_can_be_staged() {
        assert_eq!(
            MediaReadiness::Pending.advance(MediaReadiness::Staged),
            None
        );
        assert_eq!(
            MediaReadiness::Pending.advance(MediaReadiness::Inspected),
            Some(MediaReadiness::Inspected)
        );
        assert_eq!(
            MediaReadiness::Inspected.advance(MediaReadiness::Staged),
            Some(MediaReadiness::Staged)
        );
        assert!(!MediaReadiness::Rejected.can_play());
        assert!(MediaReadiness::Rejected
            .advance(MediaReadiness::Staged)
            .is_none());
        assert!(MediaReadiness::Staged.can_play());
    }

    #[test]
    fn identifiers_reject_empty_or_padded_values() {
        assert!(ChannelId::new("").is_none());
        assert!(ItemId::new(" item ").is_none());
        assert_eq!(ItemId::new("item-1").unwrap().as_str(), "item-1");
    }
}
