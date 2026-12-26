//! Fictional visual-generation metadata and bounded inherited predispositions.
//! This does NOT implement real genetic disease models or a fictional diversity
//! mechanism, and does not assign moral worth, intelligence, culture or career.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumanGenomeV5 {
    pub appearance_seed: u64,
    // Stature, proportion, build, pigmentation, hair texture, hair tone,
    // facial geometry, eye tone. Neutral procedural visual parameters 0..100.
    pub physical: [u8; 8],
    // Curiosity, sociability, patience, sensitivity, risk preference.
    // Weak statistical predispositions only; upbringing/experience alter mind.
    pub temperament: [u8; 5],
    // Canonical five-root genealogy marker, NOT genetic diversity/health score.
    pub founder_lineage_mask: u8,
}
const LOOK_DOMAIN: u64 = 0x8372_9914_5ec4_3eb1;
const TRAIT_DOMAIN: u64 = 0x1b49_f223_a812_b34c;
pub(super) fn initial_genome(seed: u64, id: u64, founder: bool) -> HumanGenomeV5 {
    let physical = std::array::from_fn(|i| {
        (mix(seed ^ id.rotate_left(11) ^ LOOK_DOMAIN ^ (i as u64).rotate_left(17)) % 101) as u8
    });
    let temperament = std::array::from_fn(|i| {
        (mix(seed ^ id.rotate_left(21) ^ TRAIT_DOMAIN ^ (i as u64).rotate_left(7)) % 101) as u8
    });
    HumanGenomeV5 {
        appearance_seed: mix(seed ^ id ^ LOOK_DOMAIN),
        physical,
        temperament,
        founder_lineage_mask: if founder && (1..=5).contains(&id) {
            1u8 << (id - 1)
        } else {
            0
        },
    }
}
fn inherit(seed: u64, id: u64, i: usize, a: u8, b: u8, domain: u64, variation: i16) -> u8 {
    let midpoint = (i16::from(a) + i16::from(b)) / 2;
    let delta = (mix(seed ^ id.rotate_left(13) ^ domain ^ (i as u64).rotate_left(31))
        % u64::from((variation * 2 + 1) as u16)) as i16
        - variation;
    (midpoint + delta).clamp(0, 100) as u8
}
pub(super) fn inherited_genome(
    seed: u64,
    id: u64,
    a: HumanGenomeV5,
    b: HumanGenomeV5,
) -> HumanGenomeV5 {
    HumanGenomeV5 {
        appearance_seed: mix(seed ^ id ^ LOOK_DOMAIN),
        physical: std::array::from_fn(|i| {
            inherit(seed, id, i, a.physical[i], b.physical[i], LOOK_DOMAIN, 8)
        }),
        temperament: std::array::from_fn(|i| {
            inherit(
                seed,
                id,
                i,
                a.temperament[i],
                b.temperament[i],
                TRAIT_DOMAIN,
                10,
            )
        }),
        founder_lineage_mask: a.founder_lineage_mask | b.founder_lineage_mask,
    }
}
impl WorldV3 {
    pub fn genome_v5(&self, id: u64) -> Option<HumanGenomeV5> {
        self.human_profile_v5(id).map(|p| p.genome)
    }
    /// Canonical founding bottleneck is outstanding design work. Never infer a
    /// healthy genetically diverse long-run population from the five-root mask.
    pub fn founder_bottleneck_unresolved_v5(&self) -> Option<bool> {
        self.humans_v5
            .as_ref()
            .map(|_| self.scenario == ScenarioV3::Canonical)
    }
    pub(super) fn validate_genome_v5(&self, id: u64) -> bool {
        let Some(p) = self.human_profile_v5(id) else {
            return false;
        };
        let expected = if let Some(parents) = p.parents {
            let (Some(a), Some(b)) = (self.genome_v5(parents[0]), self.genome_v5(parents[1]))
            else {
                return false;
            };
            inherited_genome(self.seed, id, a, b)
        } else {
            initial_genome(
                self.seed,
                id,
                self.scenario == ScenarioV3::Canonical && id <= 5,
            )
        };
        p.genome == expected
    }
}
// Append to genetics_v5.rs.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fictional_visual_genome_deterministic_neutral_and_not_a_diversity_solution() {
        let a = WorldV3::canonical_v5(9);
        let b = WorldV3::canonical_v5(9);
        assert_eq!(a.founder_bottleneck_unresolved_v5(), Some(true));
        for id in 1..=5 {
            assert_eq!(a.genome_v5(id), b.genome_v5(id));
            assert_eq!(a.genome_v5(id).unwrap().founder_lineage_mask, 1 << (id - 1));
        }
        let mother = a.genome_v5(2).unwrap();
        let father = a.genome_v5(1).unwrap();
        let first = inherited_genome(9, 6, mother, father);
        let second = inherited_genome(9, 7, mother, father);
        assert_ne!(first.appearance_seed, second.appearance_seed);
        assert_eq!(first.founder_lineage_mask, 3);
        assert_eq!(second.founder_lineage_mask, 3);
        for i in 0..8 {
            let midpoint = (u16::from(mother.physical[i]) + u16::from(father.physical[i])) / 2;
            assert!(
                u16::from(first.physical[i]).abs_diff(midpoint) <= 8
                    && u16::from(second.physical[i]).abs_diff(midpoint) <= 8
            );
        }
        for i in 0..5 {
            let midpoint =
                (u16::from(mother.temperament[i]) + u16::from(father.temperament[i])) / 2;
            assert!(u16::from(first.temperament[i]).abs_diff(midpoint) <= 10);
        }
        assert_eq!(
            WorldV3::synthetic_region_v5(9, 5)
                .unwrap()
                .founder_bottleneck_unresolved_v5(),
            Some(false)
        );
    }
}
