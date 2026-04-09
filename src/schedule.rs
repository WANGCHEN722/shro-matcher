use memoize::memoize;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::hash::Hash;
use std::iter::repeat_n;
use tabled::builder::Builder;
use tabled::settings::{Modify, Style, object::Cell};

const ITER_TOL: f64 = 1e-5;

type TimeSlot = usize;

#[derive(PartialEq, Eq, Hash, Debug)]
pub struct Mentor {
    name: String,
    available_slots: BTreeSet<TimeSlot>,
    max_groups: usize,
    max_people: usize,
    recording: bool,
}

#[memoize]
fn harmonic(n: usize) -> f64 {
    if n == 0 {
        0.0
    } else {
        harmonic(n - 1) + 1.0 / (n as f64)
    }
}

impl<'a> Mentor {
    pub fn new(
        name: String,
        available_slots: impl IntoIterator<Item = &'a TimeSlot>,
        max_groups: usize,
        max_people: usize,
        recording: bool,
    ) -> Self {
        Self {
            name,
            available_slots: available_slots.into_iter().copied().collect(),
            max_groups,
            max_people,
            recording,
        }
    }

    pub fn available(&self) -> &BTreeSet<TimeSlot> {
        &self.available_slots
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
    pub fn new(name: String, size: usize, rank: impl IntoIterator<Item = &'a Mentor>) -> Self {
        Self {
            name,
            size,
            mentor_rank: rank.into_iter().collect(),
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
    RecordingRoomInUse,
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let output = match self {
            Self::MentorConflict => "Mentor is alredy booked",
            Self::GroupConflict => "Group is already booked",
            Self::MentorUnavailable => "Mentor is not available at this time",
            Self::MentorNotRanked => "Group did not rank this mentor for interview",
            Self::MentorOverSubscribed => "Too many interviews for mentor",
            Self::RecordingRoomInUse => "Only one recording room available",
        };
        write!(f, "{}", output)
    }
}

impl Error for ScheduleError {}

pub struct Objective {
    candidate_welfare: f64,
    entropy: f64,
    std: f64,
    empty_slots: usize,
    top_slot_welfare: f64,
}

impl Objective {
    pub fn calculate(&self, top_slot_per_bit: f64, top_slot_per_interview_range: f64) -> f64 {
        self.candidate_welfare + top_slot_per_bit * self.top_slot_welfare * self.entropy
            - top_slot_per_interview_range * self.top_slot_welfare * self.std
            - self.top_slot_welfare * self.empty_slots as f64
    }
}

impl fmt::Display for Objective {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Candidate Utility: {:.3}\nTemporal Entropy: {:.3} bits\nMentor Schedule Range Sum: {:.3} interviews\nEmpty Slots: {}",
            self.candidate_welfare, self.entropy, self.std, self.empty_slots
        )
    }
}

#[derive(Debug, Clone)]
pub struct Schedule<'a> {
    interviews: HashMap<(&'a Mentor, &'a Group<'a>), TimeSlot>,

    mentor_slots: HashMap<&'a Mentor, HashSet<TimeSlot>>,
    group_slots: HashMap<&'a Group<'a>, HashSet<TimeSlot>>,

    slot_load: HashMap<TimeSlot, usize>,
    mentor_matches: HashMap<&'a Mentor, HashSet<&'a Group<'a>>>,

    recording_occupied: HashMap<TimeSlot, bool>,

    max_interview_per_mentor: usize,
}

impl fmt::Display for Schedule<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut grp: Vec<String> = self.group_slots.keys().map(|g| g.name.clone()).collect();
        grp.sort();
        let mut ment: Vec<String> = self.mentor_slots.keys().map(|m| m.name.clone()).collect();
        ment.sort();
        grp.extend(ment);

        let mut init_data = vec!["Time Slot".to_string()];
        init_data.extend(grp);

        let grp_ind: HashMap<String, usize> = init_data
            .iter()
            .enumerate()
            .map(|(a, b)| (b.clone(), a))
            .collect();

        let mut build = Builder::default();
        let l = init_data.len() - 1;
        build.push_record(init_data);

        let (min, max) = self.len();

        for i in min..=max {
            let mut row = vec![format!("{}", i)];
            row.extend(repeat_n(String::new(), l));
            build.push_record(row);
        }

        let mut table = build.build();
        for ((ment, grp), time) in &self.interviews {
            table.with(
                Modify::new(Cell::new(time + 1 - min, *grp_ind.get(&ment.name).unwrap()))
                    .with(grp.name.clone()),
            );
            table.with(
                Modify::new(Cell::new(time + 1 - min, *grp_ind.get(&grp.name).unwrap()))
                    .with(ment.name.clone()),
            );
        }
        table.with(Style::re_structured_text());
        write!(f, "{}", table)
    }
}

fn atkinson(value: f64, ineq: f64) -> f64 {
    if ineq != 1.0 {
        value.powf(1.0 - ineq) / (1.0 - ineq)
    } else {
        value.ln()
    }
}

impl<'a> Schedule<'a> {
    pub fn empty_with(
        mentors: impl IntoIterator<Item = &'a Mentor>,
        groups: impl IntoIterator<Item = &'a Group<'a>>,
        max_interview_per_mentor: usize,
    ) -> Self {
        Self {
            interviews: HashMap::new(),
            mentor_slots: mentors.into_iter().map(|m| (m, HashSet::new())).collect(),
            group_slots: groups.into_iter().map(|g| (g, HashSet::new())).collect(),
            slot_load: HashMap::new(),
            mentor_matches: HashMap::new(),
            recording_occupied: HashMap::new(),
            max_interview_per_mentor,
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

        if self.mentor_slots.get(mentor).unwrap().len()
            >= self.max_interview_per_mentor
                + (self.interviews.contains_key(&(mentor, group)) as usize)
        {
            return Err(ScheduleError::MentorOverSubscribed);
        }

        if *self.recording_occupied.entry(time).or_insert(false) && mentor.recording {
            return Err(ScheduleError::RecordingRoomInUse);
        }

        // remove previous scheduled time
        let prev = self.unassign(mentor, group);

        // schedule new time slot
        self.group_slots.get_mut(&group).unwrap().insert(time);
        self.mentor_slots.get_mut(&mentor).unwrap().insert(time);
        *self.slot_load.entry(time).or_insert(0) += 1;
        self.mentor_matches.entry(mentor).or_default().insert(group);
        *self.recording_occupied.get_mut(&time).unwrap() |= mentor.recording;
        self.interviews.insert((mentor, group), time);

        Ok(prev)
    }

    pub fn unassign(&mut self, mentor: &'a Mentor, group: &'a Group<'a>) -> Option<TimeSlot> {
        self.interviews.remove(&(mentor, group)).inspect(|t| {
            self.group_slots.get_mut(&group).unwrap().remove(t);
            self.mentor_slots.get_mut(&mentor).unwrap().remove(t);
            *self.slot_load.get_mut(t).unwrap() -= 1;
            self.mentor_matches.get_mut(&mentor).unwrap().remove(&group);
            if mentor.recording {
                *self.recording_occupied.get_mut(t).unwrap() = false;
            }
        })
    }

    pub fn check(&self, mentor: &'a Mentor, group: &'a Group<'a>) -> Option<TimeSlot> {
        self.interviews.get(&(mentor, group)).copied()
    }

    pub fn objective(&self, base_accept_prob: f64, ineq_aversion: f64) -> Objective {
        let clearing = self.clearing_probs(base_accept_prob);
        let max_util = harmonic(self.mentor_slots.len());

        let mut util = 0.0;
        for grp in self.group_slots.keys() {
            let mut reject_prob = 1.0;
            let mut this_util = 0.0;
            for (i, ment) in grp
                .mentor_rank
                .iter()
                .enumerate()
                .filter(|(_, p)| self.interviews.contains_key(&(p, grp)))
            {
                let accept = *clearing.get(ment).unwrap_or(&0.0);
                this_util += accept * reject_prob * (max_util - harmonic(i));
                reject_prob *= 1.0 - accept;
            }
            util += atkinson(this_util, ineq_aversion);
        }

        Objective {
            candidate_welfare: util,
            entropy: self.temporal_entropy(),
            std: self.mentors_temporal_range(),
            top_slot_welfare: atkinson(max_util, ineq_aversion) * base_accept_prob,
            empty_slots: 0,
            // empty_slots: 1 + self.len().1
            //     - self.len().0
            //     - self.slot_load.values().filter(|&&s| s != 0).count(),
        }
    }

    pub fn len(&self) -> (usize, usize) {
        self.slot_load
            .iter()
            .filter(|(_, s)| **s != 0)
            .fold(None, |p, (&k, _)| {
                let (min, max) = p.unwrap_or((usize::MAX, 0));
                Some((min.min(k), max.max(k)))
            })
            .unwrap_or((1, 0))
    }

    fn clearing_probs(&self, base_prob: f64) -> HashMap<&'a Mentor, f64> {
        let mut probs: HashMap<&Mentor, f64> = self
            .mentor_matches
            .iter()
            .map(|(k, v)| {
                (*k, {
                    base_prob
                        .min(k.max_groups as f64 / v.len() as f64)
                        .min(k.max_people as f64 / v.iter().map(|g| g.size).sum::<usize>() as f64)
                })
            })
            .collect();

        loop {
            let mut all_updated = true;
            let owner: Vec<&Mentor> = probs.keys().copied().collect();
            for ment in owner {
                let old = *probs.get(&ment).unwrap();

                let mut demand = 0.0;
                let mut people_demand = 0.0;

                for grp in self.mentor_matches.get(&ment).unwrap() {
                    let reach: f64 = grp
                        .mentor_rank
                        .iter()
                        .take_while(|&&m| m != ment)
                        .map(|m| 1.0 - probs.get(m).unwrap_or(&0.0))
                        .product();
                    demand += reach;
                    people_demand += grp.size as f64 * reach;
                }

                let new_prob = base_prob
                    .min(ment.max_groups as f64 / demand)
                    .min(ment.max_people as f64 / people_demand);

                if (new_prob - old).abs() > ITER_TOL {
                    all_updated = false;
                }

                probs.insert(ment, new_prob);
            }

            if all_updated {
                break;
            }
        }

        probs
    }

    fn temporal_entropy(&self) -> f64 {
        let total: f64 = self.slot_load.values().sum::<usize>() as f64;
        self.slot_load
            .values()
            .filter(|&&s| s != 0)
            .map(|&s| s as f64)
            .map(|s| -s / total * (s / total).log2())
            .sum()
    }

    fn mentors_temporal_range(&self) -> f64 {
        self.mentor_slots
            .iter()
            .filter(|(m, _)| !m.recording)
            .map(|(_, times)| {
                let o = times.iter().fold(None, |opt, &s| {
                    let (max, min) = opt.unwrap_or((0, usize::MAX));
                    Some((max.max(s), min.min(s)))
                });
                o.map(|(max, min)| max - min + 1).unwrap_or(0) as f64
            })
            .sum()
    }
}
