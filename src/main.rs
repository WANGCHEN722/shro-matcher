use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::BufRead;
use std::io::{self, BufReader, Write};
use std::num::ParseIntError;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Result, anyhow};
use rand::prelude::*;

mod schedule;
use schedule::{Group, Mentor, Schedule};

const EARLY_STOP_ITER: usize = 10_000;

fn input(prompt: &str) -> Result<String> {
    print!("{}", prompt);
    io::stdout().flush()?;
    let mut output = String::new();
    io::stdin().read_line(&mut output)?;
    Ok(output.trim_end().into())
}

fn mentors_from_csv(data: File) -> Result<HashMap<String, Mentor>> {
    let mut csv = BufReader::new(data);
    let mut line = String::new();
    let mut output = HashMap::new();

    while csv.read_line(&mut line)? != 0 {
        let mut data = line.split(',').map(|s| s.trim());
        let name = data.next().ok_or(anyhow!("Mentor no name"))?.to_string();
        let slots: Result<Vec<usize>, ParseIntError> = data
            .next()
            .ok_or(anyhow!("No time slots"))?
            .split(";")
            .map(|s| s.trim().parse())
            .collect();

        if output
            .insert(
                name.clone(),
                Mentor::new(
                    name,
                    &slots?,
                    data.next().ok_or(anyhow!("No max groups"))?.parse()?,
                    data.next().ok_or(anyhow!("No max people"))?.parse()?,
                    data.next()
                        .ok_or(anyhow!("Did not indicate recording or not"))?
                        .to_lowercase()
                        .parse()?,
                ),
            )
            .is_some()
        {
            return Err(anyhow!("Two mentors with the same name"));
        }
        line.clear();
    }

    Ok(output)
}

fn groups_from_csv<'a>(
    data: File,
    mentor_list: &'a HashMap<String, Mentor>,
) -> Result<HashMap<String, Group<'a>>> {
    let mut output = HashMap::new();
    let mut csv = BufReader::new(data);
    let mut line = String::new();

    while csv.read_line(&mut line)? != 0 {
        let mut data = line.split(',').map(|s| s.trim());
        let name = data.next().ok_or(anyhow!("No name"))?.to_string();
        let num = data.next().ok_or(anyhow!("No group size"))?.parse()?;
        let rank: Result<Vec<&Mentor>> = data
            .next()
            .ok_or(anyhow!("No mentor rank"))?
            .split(';')
            .map(|s| s.trim())
            .filter(|&s| !s.is_empty())
            .map(|s| mentor_list.get(s).ok_or(anyhow!("Mentor not found")))
            .collect();

        if output
            .insert(name.clone(), Group::new(name, num, rank?))
            .is_some()
        {
            return Err(anyhow!("Two groups with same name"));
        }

        line.clear();
    }

    Ok(output)
}

fn main() -> Result<()> {
    let mentors = mentors_from_csv(File::open(input("Path to mentors csv: ")?)?)?;
    let groups = groups_from_csv(File::open(input("Path to groups csv: ")?)?, &mentors)?;

    let mut schedule = Schedule::empty_with(
        mentors.values(),
        groups.values(),
        input("Max Inerviews per Mentor: ")?.parse()?,
    );

    let mut rng = StdRng::seed_from_u64(input("RNG Seed: ")?.parse()?);
    let mut best_schedule = schedule.clone();
    let mut best_score = f64::NEG_INFINITY;

    let tol: f64 = input("Max Tolerance: ")?.parse()?;
    let base_prob: f64 = input("Base Acceptance Probability: ")?.parse()?;
    let ineq: f64 = input("Inequality Aversion: ")?.parse()?;
    let tspb: f64 = input("Top Slot Utilities per Bit: ")?.parse()?;
    let tspir: f64 = input("Top Slot Utility per Mentor Interview Time Range: ")?.parse()?;
    let mut no_changes = 0;

    let mut log = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(format!(
            "logs/log_{}.txt",
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()
        ))?;

    let _size = mentors.len() * groups.len();
    for (count, threshold) in (0..1_000_000)
        .map(|s| tol * (1.0f64 - 1e-5).powi(s))
        .enumerate()
    {
        // mutate the schedule
        let mut changed = false;
        let old = schedule.clone();

        while !changed {
            let ment = mentors.values().choose(&mut rng).unwrap();
            let grp = groups.values().choose(&mut rng).unwrap();

            changed = if schedule.check(ment, grp).is_some() {
                schedule.unassign(ment, grp).is_some()
            } else {
                schedule
                    .assign(
                        ment,
                        grp,
                        *ment
                            .available()
                            .iter()
                            .choose(&mut rng)
                            .expect("Mentor is not available at any time"),
                    )
                    .is_ok()
            }
        }

        let prev = old.objective(base_prob, ineq).calculate(tspb, tspir);
        let new = schedule.objective(base_prob, ineq).calculate(tspb, tspir);
        if new - prev < -threshold {
            schedule = old;
            no_changes += 1;
        } else {
            no_changes = 0;
        }

        if new > best_score {
            best_schedule = schedule.clone();
            best_score = best_schedule
                .objective(base_prob, ineq)
                .calculate(tspb, tspir);
        }

        if count % 10000 == 0 {
            write!(
                log,
                "\n\nIteration: {} Temperature: {}\n{}\n{}",
                count,
                threshold,
                best_schedule.objective(base_prob, 0.0),
                best_schedule
            )?;
        }

        if no_changes > EARLY_STOP_ITER {
            break;
        }
    }

    write!(
        log,
        "\n\nBest found\n{}\n\n{}",
        best_schedule.objective(base_prob, 0.0),
        best_schedule
    )?;

    Ok(())
}
