use memoize::memoize;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::error::Error;
use std::fmt;

const MENTOR_MAX_INTERVIEWS: usize = 8;

type TimeSlot = usize;

#[derive(PartialEq, Eq, Hash, Debug)]
pub struct Mentor {
    name: String,
    available_slots: BTreeSet<TimeSlot>,
    max_groups: usize,
    max_people: usize,
}

#[memoize]
fn harmonic(n: usize) -> f64 {
    if n == 0 {
        0.0
    } else {
        harmonic(n - 1) + (n as f64).powi(-1)
    }
}

impl Mentor {
    pub fn new(
        name: String,
        available_slots: &[TimeSlot],
        max_groups: usize,
        max_people: usize,
    ) -> Self {
        Self {
            name,
            available_slots: available_slots.iter().copied().collect(),
            max_groups,
            max_people,
        }
    }
}

impl fmt::Display for Mentor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(PartialEq, Eq, Hash, Debug)]
pub struct Group<'a> {
    name: String,
    size: usize,
    mentor_rank: Vec<&'a Mentor>,
}

impl<'a> Group<'a> {
    pub fn new(name: String, size: usize, rank: &[&'a Mentor]) -> Self {
        Self {
            name,
            size,
            mentor_rank: rank.to_vec(),
        }
    }
}

impl fmt::Display for Group<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(Debug)]
pub enum ScheduleError {
    MentorConflict,
    GroupConflict,
    MentorUnavailable,
    MentorNotRanked,
    MentorOverSubscribed,
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let output = match self {
            Self::MentorConflict => "Mentor is alredy booked",
            Self::GroupConflict => "Group is already booked",
            Self::MentorUnavailable => "Mentor is not available at this time",
            Self::MentorNotRanked => "Group did not rank this mentor for interview",
            Self::MentorOverSubscribed => "Too many interviews for mentor",
        };
        write!(f, "{}", output)
    }
}

impl Error for ScheduleError {}

pub struct Schedule<'a> {
    interviews: HashMap<(&'a Mentor, &'a Group<'a>), TimeSlot>,

    mentor_slots: HashMap<&'a Mentor, HashSet<TimeSlot>>,
    group_slots: HashMap<&'a Group<'a>, HashSet<TimeSlot>>,
}
impl<'a> Default for Schedule<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Schedule<'a> {
    pub fn new() -> Self {
        Self {
            interviews: HashMap::new(),
            mentor_slots: HashMap::new(),
            group_slots: HashMap::new(),
        }
    }

    pub fn assign(
        &mut self,
        mentor: &'a Mentor,
        group: &'a Group<'a>,
        time: TimeSlot,
    ) -> Result<Option<TimeSlot>, ScheduleError> {
        if !mentor.available_slots.contains(&time) {
            return Err(ScheduleError::MentorUnavailable);
        }

        if !group.mentor_rank.contains(&mentor) {
            return Err(ScheduleError::MentorNotRanked);
        }

        if self.group_slots.entry(group).or_default().contains(&time) {
            return Err(ScheduleError::GroupConflict);
        }

        if self.mentor_slots.entry(mentor).or_default().contains(&time) {
            return Err(ScheduleError::MentorConflict);
        }

        let prev_time = self.interviews.get(&(mentor, group));
        // remove previous scheduled time
        if let Some(t) = prev_time {
            self.group_slots.get_mut(&group).unwrap().remove(t);
            self.mentor_slots.get_mut(&mentor).unwrap().remove(t);
        } else {
            // check if mentor is overbooked
            if self.mentor_slots.get(mentor).unwrap().len() >= MENTOR_MAX_INTERVIEWS {
                return Err(ScheduleError::MentorOverSubscribed);
            }
        }

        // schedule new time slot
        self.group_slots.get_mut(&group).unwrap().insert(time);
        self.mentor_slots.get_mut(&mentor).unwrap().insert(time);

        Ok(prev_time.copied())
    }

    pub fn unassign(&mut self, mentor: &'a Mentor, group: &'a Group<'a>) -> Option<TimeSlot> {
        let prev_time = self.interviews.remove(&(mentor, group));
        if let Some(t) = prev_time {
            self.group_slots.get_mut(&group).unwrap().remove(&t);
            self.mentor_slots.get_mut(&mentor).unwrap().remove(&t);
        }

        prev_time
    }

    pub fn check(&self, mentor: &'a Mentor, group: &'a Group<'a>) -> Option<TimeSlot> {
        self.interviews.get(&(mentor, group)).copied()
    }

    fn mentor_group_load(&self, mentor: &'a Mentor) -> usize {
        self.mentor_slots.get(&mentor).map(|s| s.len()).unwrap_or(0)
    }

    fn mentor_people_load(&self, mentor: &'a Mentor) -> usize {
        let mut out = 0;

        for (ment, grp) in self.interviews.keys() {
            if *ment != mentor {
                continue;
            }
            out += grp.size
        }

        out
    }

    fn clearing_probs(&self, base_prob: f64) -> HashMap<&'a Mentor, f64> {
        


        todo!()
    }

    fn temporal_entropy(&self) -> f64 {
        let mut track = HashMap::new();
        for time in self.interviews.values() {
            *track.entry(*time).or_insert(0.0) += 1.0;
        }

        let total: f64 = track.values().sum();
        track
            .values()
            .map(|s| -s / total * (s / total).log2())
            .sum()
    }

    fn mentors_temporal_std(&self) -> f64 {
        self.mentor_slots
            .values()
            .map(|times| {
                let length = times.len() as f64;
                let mean = times.iter().sum::<usize>() as f64 / length;
                (times
                    .iter()
                    .map(|&s| (s as f64 - mean).powi(2))
                    .sum::<f64>()
                    / length)
                    .sqrt()
            })
            .sum()
    }
}
