use originai::{Directive, Scenario, World};
use std::{collections::BTreeMap, io::Write, path::Path};

mod spatial_cli;

type Failure = Box<dyn std::error::Error>;
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("originai-cli: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
fn run() -> Result<(), Failure> {
    let mut args = std::env::args().skip(1);
    let command = args
        .next()
        .ok_or("expected simulate, replay, validate or resume")?;
    let mut flags = BTreeMap::new();
    while let Some(flag) = args.next() {
        let value = args.next().ok_or("option requires a value")?;
        if !flag.starts_with("--") || value.starts_with("--") || flags.insert(flag, value).is_some()
        {
            return Err("invalid or duplicate option".into());
        }
    }
    if command.starts_with("spatial-") {
        return spatial_cli::run(&command, flags);
    }
    let mut world = match command.as_str() {
        "simulate" => {
            let scenario = match flags.remove("--scenario").as_deref() {
                Some("five_founders") => Scenario::FiveFounders,
                Some("drought") => Scenario::Drought,
                _ => return Err("expected --scenario five_founders or drought".into()),
            };
            let create = match flags.remove("--model").as_deref() {
                Some("2") => World::autonomous,
                None | Some("1") => World::new,
                _ => return Err("expected --model 1 or 2".into()),
            };
            create(
                flags.remove("--seed").ok_or("missing --seed")?.parse()?,
                scenario,
            )
        }
        "validate" | "replay" | "resume" => {
            let input = flags.remove("--input").ok_or("missing --input")?;
            let bytes = World::read_input(Path::new(&input))?;
            if command == "replay" {
                World::replay(&bytes)?
            } else {
                World::from_json(&bytes)?
            }
        }
        _ => return Err("unknown command".into()),
    };
    if command == "simulate" || command == "resume" {
        if let Some(file) = flags.remove("--commands") {
            let orders: Vec<Directive> =
                serde_json::from_slice(&World::read_input(Path::new(&file))?)?;
            for d in orders {
                world.schedule(d)?;
            }
        }
        let days = flags.remove("--days").ok_or("missing --days")?.parse()?;
        if let Some(budget) = flags.remove("--budget") {
            let progress = world.advance_budgeted(days, budget.parse()?)?;
            eprintln!(
                "advanced={} pending={}",
                progress.advanced, progress.pending
            );
        } else {
            world.advance(days)?;
        }
    }
    let output = flags.remove("--output");
    if !flags.is_empty() {
        return Err("unknown option for command".into());
    }
    if let Some(file) = output {
        world.save(Path::new(&file))?;
    } else {
        std::io::stdout().write_all(&world.to_json()?)?;
    }
    Ok(())
}
