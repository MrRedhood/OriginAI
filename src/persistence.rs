use super::{Directive, Error, State, World, ASCENSION_DAY, MAX_DIRECTIVES};
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::Path,
};
pub const MAX_BYTES: usize = 131072;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Save {
    version: u32,
    state: State,
    directives: Vec<Directive>,
    living_humans: u32,
    extinct: bool,
    state_hash: String,
    validation: String,
}
impl World {
    pub fn to_json(&self) -> Result<Vec<u8>, Error> {
        let save = Save {
            version: self.version(),
            state: self.state.clone(),
            directives: self.directives.clone(),
            living_humans: self.living(),
            extinct: self.extinct(),
            state_hash: self.hash_hex()?,
            validation: "valid".into(),
        };
        let bytes = if save.version == 2 {
            serde_json::to_vec(&save)
        } else {
            serde_json::to_vec_pretty(&save)
        }
        .map_err(|_| Error::Persistence)?;
        if bytes.len() > MAX_BYTES {
            return Err(Error::Persistence);
        }
        Ok(bytes)
    }
    pub fn from_json(bytes: &[u8]) -> Result<Self, Error> {
        let (saved, _) = verify(bytes)?;
        Ok(saved)
    }
    pub fn replay(bytes: &[u8]) -> Result<Self, Error> {
        let (_, replayed) = verify(bytes)?;
        Ok(replayed)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let bytes = self.to_json().map_err(std::io::Error::other)?;
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let tmp = dir.join(format!(".originai-{}.tmp", std::process::id()));
        let mut file = OpenOptions::new().create_new(true).write(true).open(&tmp)?;
        let result = (|| {
            file.write_all(&bytes)?;
            file.sync_all()?;
            std::fs::rename(&tmp, path)?;
            File::open(dir)?.sync_all()
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(tmp);
        }
        result
    }
    pub fn read_input(path: &Path) -> std::io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        File::open(path)?
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_BYTES {
            return Err(std::io::Error::other("input exceeds 128 KiB"));
        }
        Ok(bytes)
    }
}
fn verify(bytes: &[u8]) -> Result<(World, World), Error> {
    if bytes.len() > MAX_BYTES {
        return Err(Error::Persistence);
    }
    let save: Save = serde_json::from_slice(bytes).map_err(|_| Error::Persistence)?;
    if save.version != if save.state.society.is_some() { 2 } else { 1 }
        || save.validation != "valid"
        || save.state.day > ASCENSION_DAY
        || save.directives.len() > MAX_DIRECTIVES
    {
        return Err(Error::Invalid);
    }
    let mut replay = if save.version == 2 {
        World::autonomous(save.state.seed, save.state.scenario)
    } else {
        World::new(save.state.seed, save.state.scenario)
    };
    for &d in &save.directives {
        replay.schedule(d)?;
    }
    replay.advance(save.state.day)?;
    if let Some(s) = &save.state.society {
        replay.advance_budgeted(s.pending, 0)?;
    }
    if replay.state != save.state
        || replay.directives != save.directives
        || replay.living() != save.living_humans
        || replay.extinct() != save.extinct
        || replay.hash_hex()? != save.state_hash
    {
        return Err(Error::ReplayMismatch);
    }
    Ok((
        World {
            state: save.state,
            directives: save.directives,
        },
        replay,
    ))
}
