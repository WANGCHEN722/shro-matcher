use core::panic;
use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    fmt::Display,
    hash::Hash,
};

use std::error::Error;

struct HarmonicNumber {
    cache: Option<HashMap<usize, f64>>,
}

impl HarmonicNumber {
    const fn new() -> Self {
        HarmonicNumber { cache: None }
    }
    fn get(&mut self, n: usize) -> f64 {
        if self.cache.is_none() {
            self.cache = Some(HashMap::new());
        }

        if let Some(num) = self.cache.as_ref().unwrap().get(&n) {
            return *num;
        }

        let this = if n > 0 {
            self.get(n - 1) + (n as f64).powi(-1)
        } else {
            0.0
        };

        self.cache.as_mut().unwrap().insert(n, this);
        this
    }
}

static HARMONIC: HarmonicNumber = HarmonicNumber::new();

#[derive(PartialEq, Eq, Hash)]
struct Mentor {
    name: String,
    max_groups: i16,
    max_people: i16,
    available: Vec<Timeslot>,
}

#[derive(PartialEq, Eq, Hash)]
struct Group<'a> {
    name: String,
    size: i16,
    ranking: Vec<&'a Mentor>,
}

type Timeslot = usize;

struct Schedule<'a> {
    interviews: HashMap<(&'a Mentor, &'a Group<'a>), Timeslot>,
    mentor_schedule: HashMap<&'a Mentor, HashSet<Timeslot>>,
    group_schedule: HashMap<&'a Group<'a>, HashSet<Timeslot>>,
}

#[derive(Debug)]
enum InvalidSchedule {
    DoubleBooked,
    GroupNotInterested,
}

impl Display for InvalidSchedule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InvalidSchedule::DoubleBooked => write!(f, "Double booking"),
            InvalidSchedule::GroupNotInterested => write!(f, "Group does not want to pitch"),
        }
    }
}

impl Error for InvalidSchedule {}

impl<'a> Schedule<'a> {
    fn new() -> Self {
        Schedule {
            interviews: HashMap::new(),
            mentor_schedule: HashMap::new(),
            group_schedule: HashMap::new(),
        }
    }

    fn schedule(
        &mut self,
        mentor: &'a Mentor,
        group: &'a Group,
        time: Timeslot,
    ) -> Result<(), InvalidSchedule> {
        // check if group is interested in mentor
        if !group.ranking.contains(&mentor) {
            return Err(InvalidSchedule::GroupNotInterested);
        }

        // check if mentor or group already scheduled at that time
        // note: this will error on repeat booking
        if self
            .mentor_schedule
            .entry(mentor)
            .or_default()
            .contains(&time)
            || self
                .group_schedule
                .entry(group)
                .or_default()
                .contains(&time)
        {
            return Err(InvalidSchedule::DoubleBooked);
        }

        // if already paired remove the old timeslot
        if let Entry::Occupied(slot) = self.interviews.entry((mentor, group)) {
            self.mentor_schedule
                .get_mut(mentor)
                .unwrap()
                .remove(slot.get());
            self.group_schedule
                .get_mut(group)
                .unwrap()
                .remove(slot.get());
        }

        // insert the new times and pairings
        self.mentor_schedule.get_mut(&mentor).unwrap().insert(time);
        self.group_schedule.get_mut(&group).unwrap().insert(time);
        self.interviews.insert((mentor, group), time);

        Ok(())
    }

    fn unschedule(&mut self, mentor: &'a Mentor, group: &'a Group) -> Option<Timeslot> {
        self.interviews.remove(&(mentor, group)).inspect(|s| {
            self.mentor_schedule.get_mut(mentor).unwrap().remove(s);
            self.group_schedule.get_mut(group).unwrap().remove(s);
        })
    }

    fn check(&self, mentor: &'a Mentor, group: &'a Group) -> Option<Timeslot> {
        self.interviews.get(&(mentor, group)).copied()
    }

    fn mentor_load(&self, mentor: &'a Mentor) -> (usize, usize, usize) {
        let mut output = (0, 0, 0);

        for &(ment, group) in self.interviews.keys() {
            if ment != mentor {
                continue;
            }

            match group.size {
                1 => output.0 += 1,
                2 => output.1 += 1,
                3 => output.2 += 1,
                i => panic!("Invalid group size of {} for {}", i, group.name),
            }
        }

        output
    }
}

fn objective(schedule: Schedule) -> f64 {
    // calculate mentor load
    let mut prob = HashMap::new();
    for key in schedule.interviews.keys() {
        *prob.entry(key.0).or_insert(0.0) += 1.0;
    }

    // calculate per mentor accept prob
    for (ment, val) in prob.iter_mut() {
        let conjestion_val = 1.0 + (*val - 1.0) * ACCEPT_PROB;
        *val = ACCEPT_PROB * (ment.max_groups as f64 / conjestion_val).min(1.0)
    }

    todo!()
}

const ACCEPT_PROB: f64 = 0.2;

fn main() {}
