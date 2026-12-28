//! Synthetic population world. Run lengths encode consecutive identities with
//! shared history. This is a separate simulation mode, never an implicit
//! addition to an existing spatial world's living-human count.
use crate::mind::Personality;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod eras;
// Seven archive key bytes. Reserve headroom for bulk arithmetic.
pub const MAX_PEOPLE: u64 = 16_000_000_000_000_000;
pub const MAX_DAY: u64 = 10_000_000_000_000;
const MAX_RUNS: usize = 65536;
const MAX_EDITS: usize = 2048;
const MAX_BYTES: usize = 32 * 1024 * 1024;
#[derive(Debug, PartialEq, Eq)]
pub enum PopulationError {
    Invalid,
    Capacity,
    Corrupt,
    Storage,
}
use PopulationError::*;
type Result<T> = std::result::Result<T, PopulationError>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    end: u64,
    region: u32,
    born: Option<u64>,
    died: Option<u64>,
}
impl Run {
    fn same(&self, other: &Self) -> bool {
        self.region == other.region && self.born == other.born && self.died == other.died
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonalRecord {
    pub name: String,
    pub occupation: String,
    pub memories: Vec<String>,
}
impl PersonalRecord {
    fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name.len() <= 96
            && self.occupation.len() <= 96
            && self.memories.len() <= 8
            && self.memories.iter().all(|m| m.len() <= 128)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: u64,
    pub region: u32,
    pub born_day: i64,
    pub age_days: u64,
    pub died_day: Option<u64>,
    pub personality: Personality,
    pub record: PersonalRecord,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Census {
    pub living: u64,
    pub deceased: u64,
    pub regions: BTreeMap<u32, u64>,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stock {
    pub food: u64,
    pub water: u64,
}
#[derive(Clone, Debug)]
pub struct Population {
    version: u8,
    seed: u64,
    day: u64,
    runs: Vec<Run>,
    records: BTreeMap<u64, PersonalRecord>,
    stock: BTreeMap<u32, Stock>,
}
// Decode key/value pairs explicitly so duplicate keys cannot overwrite history.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    version: u8,
    seed: u64,
    day: u64,
    runs: Vec<Run>,
    records: Vec<(u64, PersonalRecord)>,
    stock: Vec<(u32, Stock)>,
}
impl Population {
    pub fn synthetic(seed: u64, size: u64, region: u32) -> Result<Self> {
        if size == 0 || size > MAX_PEOPLE {
            return Err(Invalid);
        }
        Ok(Self {
            version: 1,
            seed,
            day: 0,
            runs: vec![Run {
                end: size,
                region,
                born: None,
                died: None,
            }],
            records: BTreeMap::new(),
            stock: BTreeMap::new(),
        })
    }
    pub fn day(&self) -> u64 {
        self.day
    }
    pub fn issued(&self) -> u64 {
        self.runs.last().unwrap().end
    }
    pub fn run_count(&self) -> usize {
        self.runs.len()
    }
    fn lookup(&self, id: u64) -> Option<&Run> {
        if id == 0 {
            return None;
        }
        self.runs.get(self.runs.partition_point(|r| r.end < id))
    }
    pub fn profile(&self, id: u64) -> Option<Profile> {
        let r = self.lookup(id)?;
        let key = super::mix(self.seed ^ super::mix(id));
        let born_day = r
            .born
            .map(|day| day as i64)
            .unwrap_or_else(|| -((key % (80 * 365)) as i64));
        let age_days = (r.died.unwrap_or(self.day) as i64 - born_day) as u64;
        Some(Profile {
            id,
            region: r.region,
            born_day,
            age_days,
            died_day: r.died,
            personality: Personality::seeded(key, (key % 5 + 1) as u32),
            record: self
                .records
                .get(&id)
                .cloned()
                .unwrap_or_else(|| PersonalRecord {
                    name: format!("Resident-{id}"),
                    ..Default::default()
                }),
        })
    }
    pub fn edit(&mut self, id: u64, record: PersonalRecord) -> Result<()> {
        if !record.valid() || self.lookup(id).is_none_or(|r| r.died.is_some()) {
            return Err(Invalid);
        }
        if self.records.len() >= MAX_EDITS && !self.records.contains_key(&id) {
            return Err(Capacity);
        }
        self.records.insert(id, record);
        Ok(())
    }
    pub fn census(&self) -> Census {
        let mut c = Census::default();
        let mut last = 0;
        for r in &self.runs {
            let count = r.end - last;
            last = r.end;
            if r.died.is_some() {
                c.deceased += count
            } else {
                c.living += count;
                *c.regions.entry(r.region).or_default() += count
            }
        }
        c
    }
    // External birth events only. IDs are never reused, even after extinction.
    pub fn births(&mut self, region: u32, count: u64) -> Result<u64> {
        if count == 0 || self.runs.iter().all(|r| r.died.is_some()) {
            return Err(Invalid);
        }
        let first = self.issued() + 1;
        let end = self
            .issued()
            .checked_add(count)
            .filter(|n| *n <= MAX_PEOPLE)
            .ok_or(Capacity)?;
        let r = Run {
            end,
            region,
            born: Some(self.day),
            died: None,
        };
        if self.runs.last().unwrap().same(&r) {
            self.runs.last_mut().unwrap().end = end
        } else if self.runs.len() >= MAX_RUNS {
            return Err(Capacity);
        } else {
            self.runs.push(r)
        }
        Ok(first)
    }
    pub fn migrate(&mut self, first: u64, last: u64, region: u32) -> Result<()> {
        self.change(first, last, Some(region))
    }
    pub fn deaths(&mut self, first: u64, last: u64) -> Result<()> {
        self.change(first, last, None)
    }
    fn change(&mut self, first: u64, last: u64, region: Option<u32>) -> Result<()> {
        if first == 0 || first > last || last > self.issued() {
            return Err(Invalid);
        }
        let mut next: Vec<Run> = Vec::new();
        let mut push = |r: Run| {
            if let Some(t) = next.last_mut().filter(|t| t.same(&r)) {
                t.end = r.end
            } else {
                next.push(r)
            }
        };
        let mut start = 1;
        for r in &self.runs {
            if r.end < first || start > last {
                push(r.clone())
            } else {
                if r.died.is_some() {
                    return Err(Invalid);
                }
                if start < first {
                    push(Run {
                        end: first - 1,
                        ..r.clone()
                    })
                }
                let mut mid = r.clone();
                mid.end = last.min(r.end);
                if let Some(dest) = region {
                    mid.region = dest
                } else {
                    mid.died = Some(self.day)
                }
                push(mid);
                if r.end > last {
                    push(r.clone())
                }
            }
            start = r.end + 1;
        }
        if next.len() > MAX_RUNS {
            return Err(Capacity);
        }
        self.runs = next;
        Ok(())
    }
    pub fn stock(&self, region: u32) -> Stock {
        self.stock.get(&region).copied().unwrap_or_default()
    }
    pub fn supply(&mut self, region: u32, add: Stock) -> Result<()> {
        if !self.stock.contains_key(&region) && self.stock.len() >= MAX_RUNS {
            return Err(Capacity);
        }
        let old = self.stock(region);
        let new = Stock {
            food: old.food.checked_add(add.food).ok_or(Capacity)?,
            water: old.water.checked_add(add.water).ok_or(Capacity)?,
        };
        self.stock.insert(region, new);
        Ok(())
    }
    // Aggregate daily demand only. Shortfalls are explicit, never inferred deaths.
    pub fn advance(&mut self, days: u32) -> Result<BTreeMap<u32, [u128; 2]>> {
        self.advance_days(days.into())
    }
    pub fn advance_days(&mut self, days: u64) -> Result<BTreeMap<u32, [u128; 2]>> {
        let end = self
            .day
            .checked_add(days)
            .filter(|&d| d <= MAX_DAY)
            .ok_or(Capacity)?;
        let mut shortage = BTreeMap::new();
        for (region, n) in self.census().regions {
            let demand = u128::from(n) * u128::from(days);
            let mut s = self.stock(region);
            let food = demand.min(u128::from(s.food));
            let water = demand.min(u128::from(s.water));
            s.food -= food as u64;
            s.water -= water as u64;
            if let Some(v) = self.stock.get_mut(&region) {
                *v = s
            }
            if food < demand || water < demand {
                shortage.insert(region, [demand - food, demand - water]);
            }
        }
        self.day = end;
        Ok(shortage)
    }
    pub fn save(&self) -> Result<Vec<u8>> {
        let data = serde_json::to_vec(&Snapshot {
            version: self.version,
            seed: self.seed,
            day: self.day,
            runs: self.runs.clone(),
            records: self
                .records
                .iter()
                .map(|(&id, r)| (id, r.clone()))
                .collect(),
            stock: self.stock.iter().map(|(&id, &s)| (id, s)).collect(),
        })
        .map_err(|_| Corrupt)?;
        if data.len() > MAX_BYTES {
            return Err(Capacity);
        }
        Ok(data)
    }
    pub fn load(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_BYTES {
            return Err(Capacity);
        }
        let s: Snapshot = serde_json::from_slice(bytes).map_err(|_| Corrupt)?;
        if s.version != 1
            || s.day > MAX_DAY
            || s.runs.is_empty()
            || s.runs.len() > MAX_RUNS
            || s.records.len() > MAX_EDITS
            || s.stock.len() > MAX_RUNS
        {
            return Err(Corrupt);
        }
        let mut end = 0;
        for r in &s.runs {
            if r.end <= end
                || r.end > MAX_PEOPLE
                || r.born.unwrap_or(0) > r.died.unwrap_or(s.day)
                || r.died.is_some_and(|d| d > s.day)
            {
                return Err(Corrupt);
            }
            end = r.end;
        }
        if s.runs.windows(2).any(|w| w[0].same(&w[1])) {
            return Err(Corrupt);
        }
        let mut w = Self {
            version: 1,
            seed: s.seed,
            day: s.day,
            runs: s.runs,
            records: BTreeMap::new(),
            stock: BTreeMap::new(),
        };
        for (id, r) in s.records {
            if id == 0 || id > end || !r.valid() || w.records.insert(id, r).is_some() {
                return Err(Corrupt);
            }
        }
        for (region, stock) in s.stock {
            if w.stock.insert(region, stock).is_some() {
                return Err(Corrupt);
            }
        }
        Ok(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ten_trillion_people_retain_identity_through_bulk_changes() {
        let n = 10_000_000_000_000;
        let mut w = Population::synthetic(99, n, 7).unwrap();
        assert_eq!(w.run_count(), 1);
        assert!(w.profile(0).is_none() && w.profile(n + 1).is_none());
        let id = n - 9;
        let mut old = w.profile(id).unwrap();
        assert_ne!(
            old.personality,
            w.profile(id - (1 << 32)).unwrap().personality
        );
        old.record.name = "Ari".into();
        old.record.memories.push("Arrived at the lake".into());
        w.edit(id, old.record.clone()).unwrap();
        w.migrate(n / 2 + 1, n, 8).unwrap();
        assert_eq!(w.census().regions[&8], n / 2);
        let year = n / 2 * 365;
        w.supply(
            8,
            Stock {
                food: year,
                water: year - 1,
            },
        )
        .unwrap();
        let mut split = w.clone();
        let deficits = w.advance(365).unwrap();
        assert_eq!(deficits[&7], [u128::from(year); 2]);
        assert_eq!(deficits[&8], [0, 1]);
        split.advance(30).unwrap();
        let mut restored = Population::load(&split.save().unwrap()).unwrap();
        restored.advance(335).unwrap();
        assert_eq!(restored.save().unwrap(), w.save().unwrap());
        old.region = 8;
        old.age_days += 365;
        assert_eq!(w.profile(id).unwrap(), old);
        w.deaths(id, id).unwrap();
        assert_eq!(w.births(7, 25).unwrap(), n + 1);
        w.advance(10).unwrap();
        assert_eq!(w.profile(id).unwrap().age_days, old.age_days);
        assert_eq!(w.profile(n + 1).unwrap().age_days, 10);
        assert_eq!(w.census().living, n + 24);
        assert_eq!(w.census().deceased, 1);
        let data = w.save().unwrap();
        println!(
            "{} issued, {} runs, {} bytes",
            w.issued(),
            w.run_count(),
            data.len()
        );
        assert!(data.len() < 2048);
        assert_eq!(Population::load(&data).unwrap().profile(id), w.profile(id));
        assert!(Population::load(&data[..data.len() - 1]).is_err());
    }
    #[test]
    fn population_rejects_invalid_operations_atomically() {
        let mut w = Population::synthetic(1, MAX_PEOPLE, 1).unwrap();
        w.deaths(8, 9).unwrap();
        w.supply(
            1,
            Stock {
                water: u64::MAX,
                food: 0,
            },
        )
        .unwrap();
        let before = w.save().unwrap();
        assert_eq!(w.births(1, 1), Err(Capacity));
        assert_eq!(w.migrate(2, 10, 2), Err(Invalid));
        assert_eq!(w.deaths(1, 10), Err(Invalid));
        assert_eq!(w.supply(1, Stock { food: 1, water: 1 }), Err(Capacity));
        assert_eq!(w.save().unwrap(), before);
        let mut s: Snapshot = serde_json::from_slice(&before).unwrap();
        s.runs[1].end = 3;
        assert!(Population::load(&serde_json::to_vec(&s).unwrap()).is_err());
        let d = w.advance(u32::MAX).unwrap();
        assert_eq!(d[&1][0], u128::from(MAX_PEOPLE - 2) * u128::from(u32::MAX));
        w.advance_days(MAX_DAY - u64::from(u32::MAX)).unwrap();
        assert_eq!(w.advance(1), Err(Capacity));
    }
    #[test]
    fn compare_range_changes_with_explicit_people() {
        let mut w = Population::synthetic(2, 500, 0).unwrap();
        let mut reference = [0u32; 500];
        for i in 0..1000 {
            let start = super::super::mix(i) % 500;
            let last = (start + super::super::mix(i + 1) % 30).min(499);
            let region = (i % 7) as u32;
            w.migrate(start + 1, last + 1, region).unwrap();
            reference[start as usize..=last as usize].fill(region);
        }
        for (i, r) in reference.iter().enumerate() {
            assert_eq!(w.profile(i as u64 + 1).unwrap().region, *r);
        }
        w.migrate(1, 500, 0).unwrap();
        assert_eq!(w.run_count(), 1);
        w.deaths(1, 500).unwrap();
        assert_eq!(w.census().living, 0);
        assert_eq!(w.births(0, 1), Err(Invalid));
    }
}
// Seven levels index 56 bits. OPA1 used six levels. Upgrade lazily on edit.
// Immutable files are shared between saves. Only the path of an edit changes.
// Keep the block directory alongside the checkpoint. Do not remove old blocks
// while any earlier checkpoint may still refer to them.
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
type Key = [u8; 32];
type Branch = BTreeMap<u8, Key>;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Leaf {
    id: u64,
    record: PersonalRecord,
}
pub struct Archive {
    world: Population,
    directory: PathBuf,
    root: Option<Key>,
    legacy: bool,
}
impl Archive {
    pub fn new(world: Population, directory: impl AsRef<Path>) -> Result<Self> {
        let directory = directory.as_ref().to_path_buf();
        std::fs::create_dir_all(&directory).map_err(|_| Storage)?;
        Ok(Self {
            world,
            directory,
            root: None,
            legacy: false,
        })
    }
    pub fn world(&self) -> &Population {
        &self.world
    }
    pub fn advance(&mut self, days: u32) -> Result<BTreeMap<u32, [u128; 2]>> {
        self.world.advance(days)
    }
    pub fn advance_days(&mut self, days: u64) -> Result<BTreeMap<u32, [u128; 2]>> {
        self.world.advance_days(days)
    }
    pub fn migrate(&mut self, first: u64, last: u64, region: u32) -> Result<()> {
        self.world.migrate(first, last, region)
    }
    pub fn births(&mut self, region: u32, count: u64) -> Result<u64> {
        self.world.births(region, count)
    }
    pub fn deaths(&mut self, first: u64, last: u64) -> Result<()> {
        self.world.deaths(first, last)
    }
    pub fn supply(&mut self, region: u32, amount: Stock) -> Result<()> {
        self.world.supply(region, amount)
    }

    fn path(&self, key: Key) -> PathBuf {
        use std::fmt::Write as _;
        let mut name = String::with_capacity(64);
        for byte in key {
            write!(&mut name, "{byte:02x}").unwrap();
        }
        self.directory.join(&name[..2]).join(&name[2..])
    }
    fn read(&self, key: Key) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        std::fs::File::open(self.path(key))
            .map_err(|_| Storage)?
            .take(65537)
            .read_to_end(&mut buf)
            .map_err(|_| Storage)?;
        if buf.len() > 65536 || Key::from(Sha256::digest(&buf)) != key {
            return Err(Corrupt);
        }
        Ok(buf)
    }
    fn put(&self, bytes: &[u8]) -> Result<Key> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        if bytes.len() > 65536 {
            return Err(Capacity);
        }
        let key = Key::from(Sha256::digest(bytes));
        let path = self.path(key);
        if path.exists() {
            self.read(key)?;
            return Ok(key);
        }
        let dir = path.parent().ok_or(Storage)?;
        std::fs::create_dir_all(dir).map_err(|_| Storage)?;
        let temp = path.with_extension(format!(
            "{}.{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        let mut f = std::fs::File::create_new(&temp).map_err(|_| Storage)?;
        let result = f
            .write_all(bytes)
            .and_then(|_| f.sync_all())
            .and_then(|_| std::fs::rename(&temp, &path));
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
            return Err(Storage);
        }
        #[cfg(unix)]
        std::fs::File::open(dir)
            .and_then(|f| f.sync_all())
            .map_err(|_| Storage)?;
        Ok(key)
    }
    fn branch(&self, key: Key) -> Result<Branch> {
        let data = self.read(key)?;
        let b: Branch = serde_json::from_slice(&data).map_err(|_| Corrupt)?;
        if b.is_empty() || serde_json::to_vec(&b).map_err(|_| Corrupt)? != data {
            return Err(Corrupt);
        }
        Ok(b)
    }
    pub fn profile(&self, id: u64) -> Result<Profile> {
        let mut p = self.world.profile(id).ok_or(Invalid)?;
        let mut link = self.root;
        if self.legacy && id >= 1 << 48 {
            return Ok(p);
        }
        let start = if self.legacy { 2 } else { 1 };
        for byte in &id.to_be_bytes()[start..] {
            let Some(k) = link else { return Ok(p) };
            link = self.branch(k)?.get(byte).copied();
        }
        if let Some(key) = link {
            let leaf: Leaf = serde_json::from_slice(&self.read(key)?).map_err(|_| Corrupt)?;
            if leaf.id != id || !leaf.record.valid() {
                return Err(Corrupt);
            }
            p.record = leaf.record;
        }
        Ok(p)
    }
    pub fn edit(&mut self, id: u64, record: PersonalRecord) -> Result<()> {
        if !record.valid() || self.world.lookup(id).is_none_or(|r| r.died.is_some()) {
            return Err(Invalid);
        }
        let mut stack = Vec::with_capacity(7);
        let mut link = self.root;
        for &byte in &id.to_be_bytes()[1..] {
            let b = if self.legacy && stack.is_empty() {
                self.root
                    .map(|k| Branch::from([(0, k)]))
                    .unwrap_or_default()
            } else {
                match link {
                    Some(k) => self.branch(k)?,
                    None => Branch::new(),
                }
            };
            link = b.get(&byte).copied();
            stack.push((byte, b));
        }
        let mut key = self.put(&serde_json::to_vec(&Leaf { id, record }).map_err(|_| Corrupt)?)?;
        for (byte, mut branch) in stack.into_iter().rev() {
            branch.insert(byte, key);
            key = self.put(&serde_json::to_vec(&branch).map_err(|_| Corrupt)?)?;
        }
        // No new root becomes visible on a failed write.
        self.root = Some(key);
        self.legacy = false;
        self.world.records.remove(&id);
        Ok(())
    }
    pub fn checkpoint(&self) -> Result<Vec<u8>> {
        let mut data = if self.legacy { b"OPA1" } else { b"OPA2" }.to_vec();
        if let Some(root) = self.root {
            data.push(1);
            data.extend(root)
        } else {
            data.push(0)
        }
        data.extend(self.world.save()?);
        let sum = Sha256::digest(&data);
        data.extend(sum);
        Ok(data)
    }
    pub fn restore(data: &[u8], directory: impl AsRef<Path>) -> Result<Self> {
        if data.len() < 37
            || data.len() > MAX_BYTES + 69
            || !(data.starts_with(b"OPA1") || data.starts_with(b"OPA2"))
        {
            return Err(Corrupt);
        }
        let (body, sum) = data.split_at(data.len() - 32);
        if &Sha256::digest(body)[..] != sum {
            return Err(Corrupt);
        }
        let (root, pos) = match body[4] {
            0 => (None, 5),
            1 if body.len() >= 37 => (Some(body[5..37].try_into().map_err(|_| Corrupt)?), 37),
            _ => return Err(Corrupt),
        };
        let world = Population::load(&body[pos..])?;
        let mut a = Self::new(world, directory)?;
        if let Some(k) = root {
            a.branch(k)?;
        }
        a.root = root;
        a.legacy = data.starts_with(b"OPA1");
        Ok(a)
    }
}
#[cfg(test)]
mod archive_tests {
    use super::*;
    #[test]
    fn disk_profiles_isolate_checkpoints_and_reject_corrupt_blocks() {
        let dir = std::env::temp_dir().join(format!(
            "originai-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let mut a = Archive::new(Population::synthetic(77, MAX_PEOPLE, 1).unwrap(), &dir).unwrap();
        for id in [1, 2, 257, 1 + (1u64 << 32), 1 + (1u64 << 48), MAX_PEOPLE] {
            let mut r = a.profile(id).unwrap().record;
            r.name = format!("Person {id}");
            a.edit(id, r).unwrap();
        }
        let first = a.checkpoint().unwrap();
        let mut r = a.profile(1).unwrap().record;
        r.name = "Edited".into();
        a.edit(1, r).unwrap();
        a.deaths(1, 1).unwrap();
        assert_eq!(a.edit(1, PersonalRecord::default()), Err(Invalid));
        let mut second = a.checkpoint().unwrap();
        let b = Archive::restore(&first, &dir).unwrap();
        let c = Archive::restore(&second, &dir).unwrap();
        assert_eq!(b.profile(1).unwrap().record.name, "Person 1");
        assert_eq!(c.profile(1).unwrap().record.name, "Edited");
        for id in [2, 257, 1 + (1u64 << 32), 1 + (1u64 << 48), MAX_PEOPLE] {
            assert_eq!(c.profile(id).unwrap().record.name, format!("Person {id}"));
        }
        second[5] ^= 1;
        assert!(Archive::restore(&second, &dir).is_err());
        std::fs::write(a.path(a.root.unwrap()), b"corrupt").unwrap();
        assert_eq!(a.profile(1), Err(Corrupt));
        assert!(b.profile(1).is_ok());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
