use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    fmt::Display,
    hash::Hash,
};

use std::error::Error;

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
    mentor_schedule: HashMap<Timeslot, HashSet<&'a Mentor>>,
    group_schedule: HashMap<Timeslot, HashSet<&'a Group<'a>>>,
}

#[derive(Debug)]
struct DoubleBooking {}

impl Display for DoubleBooking {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid Schedule: Double Booking")
    }
}

impl Error for DoubleBooking {}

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
    ) -> Result<(), DoubleBooking> {
        // check if mentor or group already scheduled at that time
        // note: this will error on repeat booking
        if self
            .mentor_schedule
            .entry(time)
            .or_default()
            .contains(mentor)
            || self.group_schedule.entry(time).or_default().contains(group)
        {
            return Err(DoubleBooking {});
        }

        // if already paired remove the old time
        if let Entry::Occupied(slot) = self.interviews.entry((mentor, group)) {
            self.mentor_schedule
                .get_mut(slot.get())
                .unwrap()
                .remove(mentor);
            self.group_schedule
                .get_mut(slot.get())
                .unwrap()
                .remove(group);
        }

        // insert the new times and pairings
        self.mentor_schedule.get_mut(&time).unwrap().insert(mentor);
        self.group_schedule.get_mut(&time).unwrap().insert(group);
        self.interviews.insert((mentor, group), time);

        Ok(())
    }

    fn unschedule(&mut self, mentor: &'a Mentor, group: &'a Group) -> Option<Timeslot> {
        self.interviews.remove(&(mentor, group))
    }
}

fn main() {}
