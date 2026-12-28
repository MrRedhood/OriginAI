//! Offline synthetic population commands. Run with cargo run --release --example population -- ...
//! Keep every checkpoint together with its sibling "profiles" directory.
//! Writes require an unused checkpoint filename in the same directory.
use originai::world_v3::population::{Archive, Population, Stock};
use std::{
    env, fs,
    io::{Read, Write},
    path::Path,
    str::FromStr,
};
const HELP:&str="population DIR COMMAND ...\n  new OUT SEED COUNT REGION\n  census IN\n  profile IN ID\n  edit IN OUT ID NAME OCCUPATION MEMORY\n  migrate IN OUT FIRST LAST REGION\n  births IN OUT REGION COUNT\n  deaths IN OUT FIRST LAST\n  supply IN OUT REGION FOOD WATER\n  advance IN OUT DAYS";
fn num<T: FromStr>(s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("invalid number {s}"))
}
fn checkpoint(dir: &Path, s: &str) -> Result<std::path::PathBuf, String> {
    if s.is_empty()
        || s.len() > 80
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("use letters, digits, underscores or hyphens for checkpoint names".into());
    }
    Ok(dir.join(format!("{s}.opa")))
}
fn err(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}
fn run(args: &[String]) -> Result<(), String> {
    let [folder, command, input, rest @ ..] = args else {
        return Err(HELP.into());
    };
    let dir = Path::new(folder);
    let blocks = dir.join("profiles");
    let (a, out) = if command == "new" {
        let [seed, count, region] = rest else {
            return Err(HELP.into());
        };
        let world = Population::synthetic(num(seed)?, num(count)?, num(region)?).map_err(err)?;
        (Archive::new(world, &blocks).map_err(err)?, input)
    } else {
        let mut data = Vec::new();
        fs::File::open(checkpoint(dir, input)?)
            .map_err(err)?
            .take(34 * 1024 * 1024)
            .read_to_end(&mut data)
            .map_err(err)?;
        let mut a = Archive::restore(&data, &blocks).map_err(err)?;
        let cmd = command.as_str();
        if cmd == "profile" {
            let [id] = rest else { return Err(HELP.into()) };
            println!("{:#?}", a.profile(num(id)?).map_err(err)?);
            return Ok(());
        }
        if cmd == "census" && rest.is_empty() {
            println!("Day {} {:?}", a.world().day(), a.world().census());
            return Ok(());
        }
        let [out, params @ ..] = rest else {
            return Err(HELP.into());
        };
        let path = checkpoint(dir, out)?;
        if path.try_exists().map_err(err)? {
            return Err("checkpoint already exists".into());
        }
        match (cmd, params) {
            ("advance", [days]) => println!(
                "Shortfalls [food, water] {:?}",
                a.advance_days(num(days)?).map_err(err)?
            ),
            ("migrate", [first, last, region]) => a
                .migrate(num(first)?, num(last)?, num(region)?)
                .map_err(err)?,
            ("deaths", [first, last]) => a.deaths(num(first)?, num(last)?).map_err(err)?,
            ("births", [region, count]) => println!(
                "First ID {}",
                a.births(num(region)?, num(count)?).map_err(err)?
            ),
            ("supply", [region, food, water]) => a
                .supply(
                    num(region)?,
                    Stock {
                        food: num(food)?,
                        water: num(water)?,
                    },
                )
                .map_err(err)?,
            ("edit", [id, name, job, memory]) => {
                let id = num(id)?;
                let mut r = a.profile(id).map_err(err)?.record;
                r.name = name.clone();
                r.occupation = job.clone();
                if !memory.is_empty() {
                    r.memories.push(memory.clone())
                }
                a.edit(id, r).map_err(err)?;
            }
            _ => return Err(HELP.into()),
        }
        (a, out)
    };
    let path = checkpoint(dir, out)?;
    let bytes = a.checkpoint().map_err(err)?;
    let mut f = fs::File::create_new(&path).map_err(err)?;
    if let Err(e) = f.write_all(&bytes).and_then(|_| f.sync_all()) {
        drop(f);
        let _ = fs::remove_file(&path);
        return Err(err(e));
    }
    println!(
        "Saved {} at day {} with {} living",
        path.display(),
        a.world().day(),
        a.world().census().living
    );
    Ok(())
}
fn main() {
    if let Err(e) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
