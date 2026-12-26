//! Explicit opt-in automatic local offers on existing v6 barter ownership.
//! No prices, money, fictional force, second transaction ledger or global market.
use super::*;
pub const AUTO_BARTER_HISTORY_LIMIT_V14: u32 = 10_000;
const OFFER_INTERVAL: u32 = 7;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutoBarterV14 {
    started_day: u32,
    enabled: bool,
    total: u32,
    pub(super) last_maker: BTreeMap<u64, u32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutoBarterSummaryV14 {
    pub enabled: bool,
    pub proposed: u32,
    pub distinct_makers: u32,
    pub pending: u32,
    pub accepted: u32,
    pub closed_without_exchange: u32,
    pub history_limit: u32,
}
impl WorldV3 {
    pub fn enable_v14(&mut self) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        if self.auto_barter_v14.is_some() {
            return Ok(());
        }
        if self.spatial_version() != 13 {
            return Err(V3Error::Invalid);
        }
        self.auto_barter_v14 = Some(AutoBarterV14 {
            started_day: self.day,
            enabled: false,
            total: 0,
            last_maker: BTreeMap::new(),
        });
        Ok(())
    }
    pub fn canonical_v14(seed: u64) -> Self {
        let mut w = Self::canonical_v13(seed);
        w.enable_v14().expect("arrival");
        w
    }
    pub fn synthetic_region_v14(seed: u64, count: usize) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_v13(seed, count)?;
        w.enable_v14()?;
        Ok(w)
    }
    pub fn synthetic_region_with_record_limit_v14(
        seed: u64,
        count: usize,
        limit: u32,
    ) -> Result<Self, V3Error> {
        let mut w = Self::synthetic_region_with_record_limit_v13(seed, count, limit)?;
        w.enable_v14()?;
        Ok(w)
    }
    pub fn set_auto_barter_v14(&mut self, enabled: bool) -> Result<(), V3Error> {
        self.ensure_boundary()?;
        if self.pending_days != 0 {
            return Err(V3Error::Busy);
        }
        self.auto_barter_v14
            .as_mut()
            .ok_or(V3Error::Invalid)?
            .enabled = enabled;
        Ok(())
    }
    pub fn auto_barter_summary_v14(&self) -> Option<AutoBarterSummaryV14> {
        let b = self.auto_barter_v14.as_ref()?;
        let mut s = AutoBarterSummaryV14 {
            enabled: b.enabled,
            proposed: b.total,
            distinct_makers: b.last_maker.len() as u32,
            pending: 0,
            accepted: 0,
            closed_without_exchange: 0,
            history_limit: AUTO_BARTER_HISTORY_LIMIT_V14,
        };
        // A query only, at most existing 20k historical offers. No daily scan.
        for o in self
            .barter_offers_v6()
            .filter(|o| o.autonomous_origin.is_some())
        {
            match o.status {
                BarterStatusV6::Pending => s.pending += 1,
                BarterStatusV6::Accepted => s.accepted += 1,
                _ => s.closed_without_exchange += 1,
            }
        }
        Some(s)
    }
    pub fn auto_barter_last_offer_v14(&self, maker: u64) -> Option<u32> {
        self.auto_barter_v14
            .as_ref()?
            .last_maker
            .get(&maker)
            .copied()
    }
    pub(super) fn may_auto_barter_v14(&self, maker: u64, day: u32) -> bool {
        self.auto_barter_v14.as_ref().is_some_and(|b| {
            b.enabled
                && day > b.started_day
                && b.total < AUTO_BARTER_HISTORY_LIMIT_V14
                && (u64::from(day) % u64::from(OFFER_INTERVAL) + maker % u64::from(OFFER_INTERVAL))
                    .is_multiple_of(u64::from(OFFER_INTERVAL))
                && b.last_maker.get(&maker).is_none_or(|d| {
                    d.checked_add(OFFER_INTERVAL)
                        .is_some_and(|next| next <= day)
                })
        })
    }
    pub(super) fn commit_auto_barter_v14(&mut self, maker: u64, day: u32) {
        let b = self
            .auto_barter_v14
            .as_mut()
            .expect("prepared automatic offer");
        // may_auto_barter checked the strict 10k historical cap.
        b.total += 1;
        b.last_maker.insert(maker, day);
    }
    pub(super) fn validate_auto_barter_v14(&self, latest: u32) -> bool {
        // BarterBookV6 validation already rejects autonomous provenance in
        // a world with no explicit policy, avoid another old-domain scan.
        let Some(b) = &self.auto_barter_v14 else {
            return true;
        };
        if self.medical_aid_v13.is_none()
            || b.started_day > self.day
            || b.total > AUTO_BARTER_HISTORY_LIMIT_V14
            || b.last_maker.len() > b.total as usize
        {
            return false;
        }
        let mut computed = BTreeMap::<u64, u32>::new();
        let mut count = 0u32;
        let mut prior_day = b.started_day;
        for o in self
            .barter_offers_v6()
            .filter(|o| o.autonomous_origin.is_some())
        {
            let p = o.autonomous_origin.unwrap();
            let raw_one = |leg: BarterLegV6| {
                leg.amount == 1
                    && matches!(
                        leg.asset,
                        BarterAssetV6::Raw(Resource::Wood | Resource::Stone | Resource::Fiber)
                    )
            };
            if o.posted_day <= b.started_day
                || o.posted_day < prior_day
                || o.posted_day > latest
                || !(u64::from(o.posted_day) % u64::from(OFFER_INTERVAL)
                    + o.maker % u64::from(OFFER_INTERVAL))
                .is_multiple_of(u64::from(OFFER_INTERVAL))
                || !p.valid()
                || terrain_for(self.seed, p.chunk()).travel_cost().is_none()
                || !raw_one(o.offered)
                || !raw_one(o.requested)
                || self.entities.get(&o.maker).is_none_or(|a| {
                    a.species != SpeciesId::Human
                        || a.age_years < 18
                        || a.last_update < o.posted_day
                        || (a.last_update == o.posted_day && a.position != p)
                })
                || self
                    .entities
                    .get(&o.receiver)
                    .is_none_or(|a| a.species != SpeciesId::Human || a.age_years < 18)
                || computed.get(&o.maker).is_some_and(|d| {
                    d.checked_add(OFFER_INTERVAL)
                        .is_none_or(|next| next > o.posted_day)
                })
            {
                return false;
            }
            computed.insert(o.maker, o.posted_day);
            prior_day = o.posted_day;
            count += 1;
            if count > AUTO_BARTER_HISTORY_LIMIT_V14 {
                return false;
            }
        }
        count == b.total && computed == b.last_maker
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_barter_policy_is_explicit_and_rejects_queued_upgrade() {
        let mut old = WorldV3::synthetic_region_v13(7, 8).unwrap();
        old.advance(2, 0).unwrap();
        let h = old.hash().unwrap();
        assert_eq!(old.enable_v14(), Err(V3Error::Busy));
        assert_eq!(old.hash().unwrap(), h);
        old.advance(0, u32::MAX).unwrap();
        old.enable_v14().unwrap();
        assert!(!old.auto_barter_summary_v14().unwrap().enabled);
        let mut w = WorldV3::synthetic_region_v14(7, 8).unwrap();
        assert!(!w.may_auto_barter_v14(6, 1));
        w.set_auto_barter_v14(true).unwrap();
        assert!(w.may_auto_barter_v14(6, 1));
        // Isolate exact capacity guard, not a claim of 10k actual offers.
        let before = w.barter_offers_v6().count();
        w.auto_barter_v14.as_mut().unwrap().total = AUTO_BARTER_HISTORY_LIMIT_V14;
        assert!(!w.may_auto_barter_v14(6, 1));
        assert_eq!(w.barter_offers_v6().count(), before);
        // Forged total cannot pass full authoritative validation.
        assert!(WorldV3::from_json(&w.to_json().unwrap()).is_err());
    }
}
