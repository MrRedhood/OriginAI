//! One fully detailed region in a population ledger. The ledger retains census
//! counts and historical IDs. District slots track local generations separately.
//! Do not add the active count into the census again.
use super::*;
use crate::world_v3::population::{Population, Stock, MAX_DAY};
use std::collections::BTreeMap;

pub struct RegionalWorld {
    ledger: Population,
    local: District,
    region: u32,
}
impl RegionalWorld {
    pub fn activate(
        mut ledger: Population,
        region: u32,
        a: Assets,
        timber: u64,
        tools: u64,
    ) -> Result<Self, Stop> {
        let count = *ledger.census().regions.get(&region).ok_or(Stop::Invalid)?;
        if count > 100000 {
            return Err(Stop::Limit);
        }
        ledger
            .supply(region, Stock::default())
            .map_err(|_| Stop::Limit)?;
        let s = ledger.stock(region);
        let p = Projection {
            seed: ledger.seed,
            start_day: ledger.day(),
            years: 0,
            regions: vec![super::super::Region {
                id: region,
                people: count,
                assets: a,
                food: s.food,
                water: s.water,
            }],
        };
        p.validate()?;
        let local = p.district(
            region,
            1,
            count as u32,
            a,
            Stores {
                food: s.food,
                water: s.water,
                timber,
                tools,
            },
        )?;
        Ok(Self {
            local,
            ledger,
            region,
        })
    }
    pub fn population(&self) -> &Population {
        &self.ledger
    }
    pub fn set_magic_mode(&mut self, mode: magic::Mode) -> Result<(), Stop> {
        if self.local.elapsed != 0 || !self.local.workplaces().is_empty() {
            return Err(Stop::Invalid);
        }
        self.local.workforce.magic = magic::Magic::new(mode);
        Ok(())
    }
    pub fn world_seed(&self) -> i64 {
        self.local.seed as i64
    }
    pub fn district(&self) -> &District {
        &self.local
    }
    pub fn post(&mut self, p: careers::Post) -> Result<(), Stop> {
        self.local.post(p)
    }
    pub fn set_workplace(&mut self, id: u32, open: bool) -> Result<(), Stop> {
        self.local.set_workplace(id, open)
    }
    pub fn supply(&mut self, region: u32, s: Stock) -> Result<(), Stop> {
        self.ledger.supply(region, s).map_err(|_| Stop::Limit)?;
        self.sync();
        Ok(())
    }
    fn sync(&mut self) {
        let s = self.ledger.stock(self.region);
        self.local.stores.food = s.food;
        self.local.stores.water = s.water;
    }
    pub fn tick(&mut self, threads: usize) -> Result<(Report, BTreeMap<u32, [u128; 2]>), Stop> {
        if self.ledger.day() >= MAX_DAY {
            return Err(Stop::Limit);
        }
        let report = self.local.tick_with_threads(threads)?;
        let mut missing = BTreeMap::new();
        for (id, n) in self.ledger.census().regions {
            let mut s = self.ledger.stock(id);
            let shortage = if id == self.region {
                s.food = report.stores.food;
                s.water = report.stores.water;
                [n - report.meals, n - report.drinks]
            } else {
                let q = [n.saturating_sub(s.food), n.saturating_sub(s.water)];
                s.food = s.food.saturating_sub(n);
                s.water = s.water.saturating_sub(n);
                q
            };
            if let Some(entry) = self.ledger.stock.get_mut(&id) {
                *entry = s
            }
            if shortage != [0, 0] {
                missing.insert(id, shortage.map(u128::from));
            }
        }
        self.ledger.day += 1;
        Ok((report, missing))
    }
    pub fn save(&self) -> Result<Vec<u8>, Stop> {
        let a = self.ledger.save().map_err(|_| Stop::Limit)?;
        let b = self.local.save()?;
        let mut data = b"ORW1".to_vec();
        data.extend((a.len() as u32).to_le_bytes());
        data.extend(a);
        data.extend(b);
        data.extend(Sha256::digest(&data));
        Ok(data)
    }
    pub fn load(data: &[u8]) -> Result<Self, Stop> {
        if data.len() < 40
            || data.len() > 2 * super::super::MAX_BYTES + 40
            || !data.starts_with(b"ORW1")
        {
            return Err(Stop::Corrupt);
        }
        let (body, digest) = data.split_at(data.len() - 32);
        if &Sha256::digest(body)[..] != digest {
            return Err(Stop::Corrupt);
        }
        let n = u32::from_le_bytes(body[4..8].try_into().unwrap()) as usize;
        if n > body.len() - 8 {
            return Err(Stop::Corrupt);
        }
        let ledger = Population::load(&body[8..8 + n]).map_err(|_| Stop::Corrupt)?;
        let local = District::load(&body[8 + n..])?;
        let region = local.residents[0].identity.region;
        let stock = ledger.stock(region);
        if local.seed != ledger.seed
            || local.day() != u128::from(ledger.day())
            || !ledger.stock.contains_key(&region)
            || stock.food != local.stores.food
            || stock.water != local.stores.water
            || local.residents[0].identity.slot != 1
            || ledger.census().regions.get(&region) != Some(&(local.residents.len() as u64))
        {
            return Err(Stop::Corrupt);
        }
        Ok(Self {
            region,
            local,
            ledger,
        })
    }
}
