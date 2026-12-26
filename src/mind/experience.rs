use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Personality {
    pub curiosity: u8,
    pub courage: u8,
    pub sociability: u8,
    pub empathy: u8,
    pub cooperation: u8,
    pub independence: u8,
    pub ambition: u8,
    pub patience: u8,
    pub adaptability: u8,
    pub risk_tolerance: u8,
    pub sensitivity: u8,
    pub trust_disposition: u8,
}
impl Personality {
    pub(crate) fn seeded(seed: u64, id: u32) -> Self {
        // Fixed archetype centers, with an independent stream per founder.
        let centers = [
            [95, 81, 54, 53, 54, 80, 86, 40, 85, 80, 51, 57],
            [47, 73, 69, 94, 87, 61, 60, 91, 64, 27, 69, 67],
            [78, 56, 85, 77, 76, 60, 61, 70, 91, 52, 60, 77],
            [80, 64, 37, 51, 47, 95, 90, 87, 74, 37, 43, 42],
            [65, 60, 91, 81, 86, 63, 68, 79, 75, 42, 82, 74],
        ];
        let mut values = centers[(id - 1) as usize];
        let mut stream = seed ^ (u64::from(id) * 0x9e3779b9);
        for x in &mut values {
            stream = stream
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            *x += ((stream >> 32) % 11) as i32 - 5;
        }
        let [curiosity, courage, sociability, empathy, cooperation, independence, ambition, patience, adaptability, risk_tolerance, sensitivity, trust_disposition] =
            values.map(|v| v as u8);
        Self {
            curiosity,
            courage,
            sociability,
            empathy,
            cooperation,
            independence,
            ambition,
            patience,
            adaptability,
            risk_tolerance,
            sensitivity,
            trust_disposition,
        }
    }
    pub(crate) fn inputs(&self) -> [u8; 12] {
        [
            self.curiosity,
            self.courage,
            self.sociability,
            self.empathy,
            self.cooperation,
            self.independence,
            self.ambition,
            self.patience,
            self.adaptability,
            self.risk_tolerance,
            self.sensitivity,
            self.trust_disposition,
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Emotions {
    pub happiness: u8,
    pub sadness: u8,
    pub fear: u8,
    pub anger: u8,
    pub stress: u8,
    pub hope: u8,
    pub trust: u8,
    pub loneliness: u8,
    pub confidence: u8,
    pub grief: u8,
}
pub(crate) fn shift(x: &mut u8, delta: i16) {
    *x = (i16::from(*x) + delta).clamp(0, 100) as u8;
}
impl Emotions {
    pub(crate) fn initial(p: &Personality) -> Self {
        Self {
            happiness: 45,
            sadness: 5,
            fear: 12,
            anger: 0,
            stress: 15,
            hope: 55,
            trust: p.trust_disposition,
            loneliness: 10,
            confidence: 50,
            grief: 0,
        }
    }
    pub(crate) fn inputs(&self) -> [u8; 10] {
        [
            self.happiness,
            self.sadness,
            self.fear,
            self.anger,
            self.stress,
            self.hope,
            self.trust,
            self.loneliness,
            self.confidence,
            self.grief,
        ]
    }
    pub(crate) fn morning(&mut self, p: &Personality, scarce: bool, isolated: bool) {
        let base = Self::initial(p).inputs();
        for (v, target) in [
            &mut self.happiness,
            &mut self.sadness,
            &mut self.fear,
            &mut self.anger,
            &mut self.stress,
            &mut self.hope,
            &mut self.trust,
            &mut self.loneliness,
            &mut self.confidence,
            &mut self.grief,
        ]
        .into_iter()
        .zip(base)
        {
            shift(v, (i16::from(target) - i16::from(*v)).signum());
        }
        if scarce {
            shift(&mut self.stress, 3 + i16::from(p.sensitivity / 20));
            shift(&mut self.hope, -2);
        }
        if isolated {
            shift(&mut self.loneliness, 2 + i16::from(p.sociability / 25));
        }
    }
    pub(crate) fn react(&mut self, event: Kind, p: &Personality) {
        let weight = 2 + i16::from(p.sensitivity / 20);
        match event {
            Kind::Harvest => {
                shift(&mut self.confidence, 3);
                shift(&mut self.hope, 2);
            }
            Kind::Empty => {
                shift(&mut self.stress, weight);
                shift(&mut self.confidence, -3);
            }
            Kind::Warning => shift(&mut self.fear, weight),
            Kind::Aid => {
                shift(&mut self.happiness, 3);
                shift(&mut self.trust, 2);
                shift(&mut self.loneliness, -5);
            }
            Kind::Rejected => {
                shift(&mut self.trust, -weight);
                shift(&mut self.anger, 3);
                shift(&mut self.sadness, 2);
            }
            Kind::Loss => {
                shift(&mut self.grief, 3 * weight);
                shift(&mut self.sadness, 2 * weight);
                shift(&mut self.happiness, -weight);
            }
            Kind::Tip | Kind::Lesson => {
                shift(&mut self.loneliness, -3);
                shift(&mut self.hope, 2);
            }
            Kind::Discovery => shift(&mut self.confidence, 2),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Harvest,
    Empty,
    Discovery,
    Tip,
    Warning,
    Aid,
    Rejected,
    Lesson,
    Loss,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Memory {
    pub id: u64,
    pub kind: Kind,
    pub other: Option<u32>,
    pub place: u8,
    pub first: u32,
    pub last: u32,
    pub significance: i8,
    pub confidence: u8,
    pub occurrences: u32,
}
pub const MEMORY_LIMIT: usize = 24;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct History {
    pub entries: Vec<Memory>,
    next: u32,
}
impl History {
    pub(crate) fn remember(
        &mut self,
        owner: u32,
        day: u32,
        kind: Kind,
        other: Option<u32>,
        place: u8,
    ) {
        // One permanent loss per peer and one discovery per site, leaving at least 18 episodic slots.
        let permanent = matches!(kind, Kind::Loss | Kind::Discovery);
        if let Some(m) = self.entries.iter_mut().find(|m| {
            m.kind == kind && m.other == other && (m.place == place || kind == Kind::Loss)
        }) {
            m.last = day;
            m.occurrences += 1;
            m.confidence = (m.confidence + 12).min(100);
            return;
        }
        if self.entries.len() == MEMORY_LIMIT {
            let Some((idx, _)) = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, m)| !matches!(m.kind, Kind::Loss | Kind::Discovery))
                .min_by_key(|(_, m)| (m.confidence + m.significance.unsigned_abs(), m.last, m.id))
            else {
                return;
            };
            self.entries.remove(idx);
        }
        let significance = match kind {
            Kind::Loss => -90,
            Kind::Warning => -30,
            Kind::Rejected | Kind::Empty => -18,
            Kind::Discovery => 60,
            Kind::Aid => 25,
            _ => 12,
        };
        self.next += 1;
        self.entries.push(Memory {
            id: (u64::from(owner) << 32) | u64::from(self.next),
            kind,
            other,
            place,
            first: day,
            last: day,
            significance,
            confidence: if permanent { 100 } else { 60 },
            occurrences: 1,
        });
    }
    pub(crate) fn decay(&mut self) {
        for m in &mut self.entries {
            if !matches!(m.kind, Kind::Loss | Kind::Discovery) {
                m.confidence = m.confidence.saturating_sub(2);
            }
        }
    }
    /// Structural validation for v3 reuse; does not change legacy memory
    /// insertion, eviction, serialization or replay semantics.
    pub(crate) fn valid_for_owner(&self, owner: u32, latest: u32) -> bool {
        if self.entries.len() > MEMORY_LIMIT || self.next > 10_000_000 {
            return false;
        }
        let mut seen = std::collections::BTreeSet::new();
        self.entries.iter().all(|m| {
            let serial = m.id as u32;
            let significance = match m.kind {
                Kind::Loss => -90,
                Kind::Warning => -30,
                Kind::Rejected | Kind::Empty => -18,
                Kind::Discovery => 60,
                Kind::Aid => 25,
                _ => 12,
            };
            (m.id >> 32) == u64::from(owner)
                && serial > 0
                && serial <= self.next
                && seen.insert(serial)
                && m.first <= m.last
                && m.last <= latest
                && m.occurrences > 0
                && m.occurrences <= 10_000_000
                && m.confidence <= 100
                && m.significance == significance
                && m.other != Some(owner)
        })
    }

    pub(crate) fn strength(&self, kind: Kind, place: Option<u8>) -> u8 {
        self.entries
            .iter()
            .filter(|m| m.kind == kind && place.is_none_or(|p| p == m.place))
            .map(|m| m.confidence)
            .max()
            .unwrap_or(0)
    }
}
