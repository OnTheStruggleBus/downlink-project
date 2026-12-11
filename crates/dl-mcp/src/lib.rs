//! Provisional Master Control events and an in-process playout-plan value.
//!
//! No worker transport, clock, TS builder, or as-run persistence is defined.

use dl_dac::{ChannelId, ItemId, MediaReadiness, Revision, StationRevisions};

/// Local revision of a proposed playout plan, separate from station revisions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayoutPlan {
    channel: ChannelId,
    revision: Revision,
    station: StationRevisions,
    item: ItemId,
    fallback: ItemId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlanError {
    ItemNotStaged,
    FallbackNotStaged,
    FallbackIsItem,
}

impl PlayoutPlan {
    /// Builds a candidate for one channel only after both assets are staged.
    /// This does not commit or acknowledge the plan in a worker.
    pub fn new(
        channel: ChannelId,
        revision: Revision,
        station: StationRevisions,
        item: (ItemId, MediaReadiness),
        fallback: (ItemId, MediaReadiness),
    ) -> Result<Self, PlanError> {
        if !item.1.can_play() {
            return Err(PlanError::ItemNotStaged);
        }
        if !fallback.1.can_play() {
            return Err(PlanError::FallbackNotStaged);
        }
        if item.0 == fallback.0 {
            return Err(PlanError::FallbackIsItem);
        }
        Ok(Self {
            channel,
            revision,
            station,
            item: item.0,
            fallback: fallback.0,
        })
    }

    pub fn channel(&self) -> &ChannelId {
        &self.channel
    }
    pub fn revision(&self) -> Revision {
        self.revision
    }
    pub fn station(&self) -> StationRevisions {
        self.station
    }
    pub fn item(&self) -> &ItemId {
        &self.item
    }
    pub fn fallback(&self) -> &ItemId {
        &self.fallback
    }
}

/// Event vocabulary for future Master Control and as-run handling.
/// Ordering, timestamps, and durable logging still need design.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MasterControlEvent {
    pub channel: ChannelId,
    pub plan_revision: Revision,
    pub kind: MasterControlEventKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MasterControlEventKind {
    Cued { item: ItemId },
    Taken { item: ItemId },
    FallbackTaken { item: ItemId },
    ItemEnded { item: ItemId },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(
        item_state: MediaReadiness,
        fallback_state: MediaReadiness,
    ) -> Result<PlayoutPlan, PlanError> {
        PlayoutPlan::new(
            ChannelId::new("channel-1").unwrap(),
            Revision::new(3).unwrap(),
            StationRevisions {
                schedule: Revision::new(7).unwrap(),
                library: Revision::new(4).unwrap(),
            },
            (ItemId::new("program").unwrap(), item_state),
            (ItemId::new("fallback").unwrap(), fallback_state),
        )
    }

    #[test]
    fn plan_requires_both_assets_staged() {
        assert_eq!(
            candidate(MediaReadiness::Inspected, MediaReadiness::Staged),
            Err(PlanError::ItemNotStaged)
        );
        assert_eq!(
            candidate(MediaReadiness::Staged, MediaReadiness::Pending),
            Err(PlanError::FallbackNotStaged)
        );
        assert!(candidate(MediaReadiness::Staged, MediaReadiness::Staged).is_ok());
    }

    #[test]
    fn fallback_must_be_a_distinct_item() {
        let plan = candidate(MediaReadiness::Staged, MediaReadiness::Staged).unwrap();
        assert_eq!(
            PlayoutPlan::new(
                plan.channel,
                plan.revision,
                plan.station,
                (plan.item.clone(), MediaReadiness::Staged),
                (plan.item, MediaReadiness::Staged)
            ),
            Err(PlanError::FallbackIsItem)
        );
    }
}
