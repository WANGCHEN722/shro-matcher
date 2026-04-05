use core::f64;

use rand::prelude::*;

mod schedule;
use schedule::{Group, Mentor, Schedule};

fn main() {
    let slots: Vec<usize> = (0..10).collect();

    let mentors = [
        Mentor::new("Alice".into(), &slots, 100, 300),
        Mentor::new("Bob".into(), &[0, 1, 2], 1, 3),
        Mentor::new("Charlie".into(), &[0], 3, 4),
        Mentor::new("Daniel".into(), &slots, 1, 1),
    ];

    let groups = [
        Group::new("Alpha".into(), 2, [&mentors[0], &mentors[1], &mentors[2]]),
        Group::new("Beta".into(), 1, [&mentors[1], &mentors[3]]),
        Group::new("Gamma".into(), 1, [&mentors[0], &mentors[2]]),
        Group::new("Delta".into(), 3, [&mentors[3], &mentors[0]]),
    ];

    let mut schedule = Schedule::empty_with(&mentors, &groups, 2);

    let mut rng = StdRng::seed_from_u64(12345);
    let mut best_schedule = schedule.clone();
    let mut best_score = f64::NEG_INFINITY;

    for (count, threshold) in (0..10_000_000)
        .map(|s| 5.0 * (1.0f64 - 1e-6).powi(s))
        .enumerate()
    {
        // mutate the schedule
        let mut changed = false;
        let old = schedule.clone();

        while !changed {
            let ment = mentors.choose(&mut rng).unwrap();
            let grp = groups.choose(&mut rng).unwrap();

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

        let prev = old.objective(0.2, 1.0).calculate(4.0, 0.25);
        let new = schedule.objective(0.2, 1.0).calculate(4.0, 0.25);
        if new - prev < -threshold {
            schedule = old;
        }

        if new > best_score {
            best_schedule = schedule.clone();
            best_score = best_schedule.objective(0.2, 1.0).calculate(4.0, 0.25);
        }

        if count % 100000 == 0 {
            println!("{}", count);
            println!("{}\n", schedule);
            println!("{}", best_schedule.objective(0.2, 0.0));
            println!("{}\n\n", best_schedule);
        }
    }
    println!("{}", best_schedule.objective(0.2, 0.0));
    println!("{}", best_schedule);
}
