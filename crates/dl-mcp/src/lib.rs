//! Provisional Master Control events and in-process playout-plan values.
//!
//! No worker transport, clock, TS builder, or as-run persistence is defined.

use dl_dac::{ChannelId, ItemId, MediaReadiness, Revision, StationRevisions};
use std::collections::{BTreeMap, BTreeSet};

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

/// User-facing base for a channel's candidate active and fallback items.
/// Genre is descriptive metadata, not a fixed taxonomy or feed profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChannelPlanTemplate {
    name: String,
    genre: String,
    default_item: ItemId,
    default_fallback: ItemId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TemplateError {
    EmptyName,
    EmptyGenre,
    SameDefaultItems,
}

/// Overrides belong to one channel instance and do not mutate the template.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ChannelPlanOverrides {
    pub item: Option<ItemId>,
    pub fallback: Option<ItemId>,
}

impl ChannelPlanTemplate {
    pub fn new(
        name: impl Into<String>,
        genre: impl Into<String>,
        default_item: ItemId,
        default_fallback: ItemId,
    ) -> Result<Self, TemplateError> {
        let name = name.into();
        let genre = genre.into();
        if name.trim().is_empty() {
            return Err(TemplateError::EmptyName);
        }
        if genre.trim().is_empty() {
            return Err(TemplateError::EmptyGenre);
        }
        if default_item == default_fallback {
            return Err(TemplateError::SameDefaultItems);
        }
        Ok(Self {
            name,
            genre,
            default_item,
            default_fallback,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn genre(&self) -> &str {
        &self.genre
    }

    /// Materializes one channel's candidate using defaults or local overrides.
    /// The caller supplies readiness for the selected assets; no media is staged here.
    pub fn instantiate(
        &self,
        channel: ChannelId,
        revision: Revision,
        station: StationRevisions,
        overrides: ChannelPlanOverrides,
        item_readiness: MediaReadiness,
        fallback_readiness: MediaReadiness,
    ) -> Result<PlayoutPlan, PlanError> {
        PlayoutPlan::new(
            channel,
            revision,
            station,
            (
                overrides.item.unwrap_or_else(|| self.default_item.clone()),
                item_readiness,
            ),
            (
                overrides
                    .fallback
                    .unwrap_or_else(|| self.default_fallback.clone()),
                fallback_readiness,
            ),
        )
    }
}

impl PlayoutPlan {
    /// Builds a candidate for a channel only after both assets are staged.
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

/// A complete set of candidate plans for the station's configured channels.
/// Each plan is still independent; this value does not start or synchronize feeds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StationPlayoutPlans {
    plans: BTreeMap<ChannelId, PlayoutPlan>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StationPlanError {
    NoConfiguredChannels,
    DuplicateConfiguredChannel(ChannelId),
    DuplicatePlan(ChannelId),
    UnexpectedPlan(ChannelId),
    MissingPlan(ChannelId),
}

impl StationPlayoutPlans {
    /// Checks that every configured station channel has exactly one candidate.
    /// The configured roster is supplied locally; its Oob mapping is still open.
    pub fn new(
        configured_channels: impl IntoIterator<Item = ChannelId>,
        plans: impl IntoIterator<Item = PlayoutPlan>,
    ) -> Result<Self, StationPlanError> {
        let mut configured = BTreeSet::new();
        for channel in configured_channels {
            if !configured.insert(channel.clone()) {
                return Err(StationPlanError::DuplicateConfiguredChannel(channel));
            }
        }
        if configured.is_empty() {
            return Err(StationPlanError::NoConfiguredChannels);
        }

        let mut by_channel = BTreeMap::new();
        for plan in plans {
            let channel = plan.channel.clone();
            if !configured.contains(&channel) {
                return Err(StationPlanError::UnexpectedPlan(channel));
            }
            if by_channel.insert(channel.clone(), plan).is_some() {
                return Err(StationPlanError::DuplicatePlan(channel));
            }
        }
        if let Some(missing) = configured
            .into_iter()
            .find(|id| !by_channel.contains_key(id))
        {
            return Err(StationPlanError::MissingPlan(missing));
        }
        Ok(Self { plans: by_channel })
    }

    pub fn get(&self, channel: &ChannelId) -> Option<&PlayoutPlan> {
        self.plans.get(channel)
    }

    pub fn channels(&self) -> impl Iterator<Item = &ChannelId> {
        self.plans.keys()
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

    #[test]
    fn station_requires_one_plan_for_each_configured_channel() {
        let first = candidate(MediaReadiness::Staged, MediaReadiness::Staged).unwrap();
        let second_channel = ChannelId::new("channel-2").unwrap();
        let second = PlayoutPlan::new(
            second_channel.clone(),
            Revision::new(1).unwrap(),
            first.station(),
            (ItemId::new("program-2").unwrap(), MediaReadiness::Staged),
            (ItemId::new("fallback-2").unwrap(), MediaReadiness::Staged),
        )
        .unwrap();
        let roster = [first.channel().clone(), second_channel.clone()];
        let plans = StationPlayoutPlans::new(roster.clone(), [first.clone(), second]).unwrap();
        assert_eq!(plans.channels().count(), 2);
        assert_eq!(
            plans.get(&second_channel).unwrap().item().as_str(),
            "program-2"
        );
        assert_eq!(
            StationPlayoutPlans::new(roster.clone(), [first.clone()]),
            Err(StationPlanError::MissingPlan(second_channel))
        );
        assert_eq!(
            StationPlayoutPlans::new(roster.clone(), [first.clone(), first.clone()]),
            Err(StationPlanError::DuplicatePlan(first.channel().clone()))
        );
        assert_eq!(
            StationPlayoutPlans::new(
                [first.channel().clone(), first.channel().clone()],
                [first.clone()]
            ),
            Err(StationPlanError::DuplicateConfiguredChannel(
                first.channel().clone()
            ))
        );
        assert_eq!(
            StationPlayoutPlans::new([], [first.clone()]),
            Err(StationPlanError::NoConfiguredChannels)
        );
        assert_eq!(
            StationPlayoutPlans::new([ChannelId::new("other").unwrap()], [first.clone()]),
            Err(StationPlanError::UnexpectedPlan(first.channel().clone()))
        );
    }

    #[test]
    fn template_defaults_and_overrides_are_independent_per_channel() {
        let station = candidate(MediaReadiness::Staged, MediaReadiness::Staged)
            .unwrap()
            .station();
        let template = ChannelPlanTemplate::new(
            "Mystery evening",
            "Mystery",
            ItemId::new("mystery-pilot").unwrap(),
            ItemId::new("mystery-loop").unwrap(),
        )
        .unwrap();
        let first = template
            .instantiate(
                ChannelId::new("mystery-1").unwrap(),
                Revision::new(1).unwrap(),
                station,
                ChannelPlanOverrides::default(),
                MediaReadiness::Staged,
                MediaReadiness::Staged,
            )
            .unwrap();
        let second = template
            .instantiate(
                ChannelId::new("mystery-2").unwrap(),
                Revision::new(1).unwrap(),
                station,
                ChannelPlanOverrides {
                    item: Some(ItemId::new("local-premiere").unwrap()),
                    fallback: None,
                },
                MediaReadiness::Staged,
                MediaReadiness::Staged,
            )
            .unwrap();
        assert_eq!(first.item().as_str(), "mystery-pilot");
        assert_eq!(second.item().as_str(), "local-premiere");
        assert_eq!(second.fallback().as_str(), "mystery-loop");
        assert_eq!(template.genre(), "Mystery");
        assert_eq!(
            StationPlayoutPlans::new(
                [first.channel().clone(), second.channel().clone()],
                [first, second]
            )
            .unwrap()
            .channels()
            .count(),
            2
        );
    }

    #[test]
    fn template_validates_metadata_and_instantiated_readiness() {
        let item = ItemId::new("item").unwrap();
        assert_eq!(
            ChannelPlanTemplate::new(" ", "Reality", item.clone(), ItemId::new("loop").unwrap()),
            Err(TemplateError::EmptyName)
        );
        assert_eq!(
            ChannelPlanTemplate::new("Cartoons", " ", item.clone(), ItemId::new("loop").unwrap()),
            Err(TemplateError::EmptyGenre)
        );
        assert_eq!(
            ChannelPlanTemplate::new("Cartoons", "Cartoons", item.clone(), item),
            Err(TemplateError::SameDefaultItems)
        );
        let template = ChannelPlanTemplate::new(
            "Cartoons",
            "Cartoons",
            ItemId::new("episode").unwrap(),
            ItemId::new("loop").unwrap(),
        )
        .unwrap();
        let station = candidate(MediaReadiness::Staged, MediaReadiness::Staged)
            .unwrap()
            .station();
        assert_eq!(
            template.instantiate(
                ChannelId::new("kids").unwrap(),
                Revision::new(1).unwrap(),
                station,
                ChannelPlanOverrides::default(),
                MediaReadiness::Pending,
                MediaReadiness::Staged
            ),
            Err(PlanError::ItemNotStaged)
        );
        let custom = template.instantiate(
            ChannelId::new("kids").unwrap(),
            Revision::new(1).unwrap(),
            station,
            ChannelPlanOverrides {
                item: Some(ItemId::new("loop").unwrap()),
                fallback: None,
            },
            MediaReadiness::Staged,
            MediaReadiness::Staged,
        );
        assert_eq!(custom, Err(PlanError::FallbackIsItem));
    }
}
