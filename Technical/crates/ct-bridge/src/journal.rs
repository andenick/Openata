//! What agents changed, so that it can be shown, explained and taken back.

use crate::movement::{Part, changed};
use ct_core::{Movement, Sound, now_ms};

/// Hosts echo values back through their own number format, which can nudge the last digits.
pub fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

pub struct Tx {
    pub id: String,
    pub client: String,
    pub reason: String,
    pub at_ms: u64,
    /// Parameter, value before, value after.
    pub moves: Vec<(usize, f32, f32)>,
    /// Before and after, if it changed.
    pub movement: Option<Box<(Movement, Movement)>>,
    pub reverted_for_level: bool,
}
impl Tx {
    pub fn parts(&self) -> Vec<Part> {
        self.movement.as_deref().map_or(vec![], |(a, b)| changed(a, b))
    }
}

#[derive(Default)]
pub struct Journal {
    pub list: Vec<Tx>,
    count: u64,
}

const KEEP: usize = 200;

/// Result of working out an undo.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    pub restore: Vec<(usize, f32)>,
    pub movement: Option<Movement>,
    /// Changed by someone else since; left alone.
    pub keep: Vec<usize>,
    pub keep_parts: Vec<Part>,
}

impl Journal {
    pub fn add(&mut self, client: &str, reason: &str, moves: Vec<(usize, f32, f32)>, movement: Option<Box<(Movement, Movement)>>) -> &Tx {
        self.count += 1;
        if self.list.len() == KEEP {
            self.list.remove(0);
        }
        let (client, reason) = (client.to_string(), reason.to_string());
        self.list.push(Tx { id: format!("tx-{}", self.count), client, reason, at_ms: now_ms(), moves, movement, reverted_for_level: false });
        &self.list[self.list.len() - 1]
    }
    pub fn find(&self, id: &str) -> Option<&Tx> {
        self.list.iter().find(|t| t.id == id)
    }
    /// The transaction that put parameter `i` where it is now, if an agent did.
    pub fn author(&self, i: usize, now: f32) -> Option<&Tx> {
        let last = self.list.iter().rev().find(|t| t.moves.iter().any(|m| m.0 == i))?;
        last.moves.iter().any(|m| m.0 == i && same(m.2, now)).then_some(last)
    }
    pub fn touched(&self, i: usize) -> bool {
        self.list.iter().any(|t| t.moves.iter().any(|m| m.0 == i))
    }
    /// Take back one transaction, or all of them for `None`. Walking backwards, each value must
    /// still be what the transaction left behind; where it is not, somebody else has moved it and
    /// their value stays. `force` goes back regardless. The parts of a movement follow the same rule.
    pub fn plan(&self, id: Option<&str>, now: &Sound, force: bool) -> Plan {
        let (now, movement) = (&now.knobs, &now.movement);
        let mut plan = Plan::default();
        let picked = || self.list.iter().rev().filter(|t| id.is_none_or(|id| t.id == id));
        let mut params: Vec<usize> = picked().flat_map(|t| t.moves.iter().map(|m| m.0)).collect();
        params.sort();
        params.dedup();
        for i in params {
            let mut v = now[i];
            let mut blocked = false;
            for &(_, from, to) in picked().flat_map(|t| t.moves.iter()).filter(|m| m.0 == i) {
                if force || same(v, to) {
                    v = from;
                } else {
                    blocked = !same(v, from);
                    if blocked {
                        break;
                    }
                }
            }
            if !same(v, now[i]) {
                plan.restore.push((i, v));
            } else if blocked {
                plan.keep.push(i);
            }
        }
        let steps: Vec<&(Movement, Movement)> = picked().filter_map(|t| t.movement.as_deref()).collect();
        let mut parts: Vec<Part> = vec![];
        for p in steps.iter().flat_map(|(a, b)| changed(b, a)) {
            if !parts.contains(&p) {
                parts.push(p);
            }
        }
        let mut goal = *movement;
        let mut back = vec![];
        for p in parts {
            // The movement whose version of this part is the current answer.
            let mut v = movement;
            let mut blocked = false;
            for (from, to) in steps.iter().copied().filter(|(a, b)| !p.same(a, b)) {
                if force || p.same(v, to) {
                    v = from;
                } else {
                    blocked = !p.same(v, from);
                    if blocked {
                        break;
                    }
                }
            }
            if !p.same(v, movement) {
                back.push((p, v));
            } else if blocked {
                plan.keep_parts.push(p);
            }
        }
        // Routes that go make room for those that return.
        back.sort_by_key(|(p, v)| matches!(p, Part::Route(s, i) if v.depth(*s, *i as usize) != 0.0));
        for (p, v) in back {
            if !p.copy(v, &mut goal) {
                plan.keep_parts.push(p);
            }
        }
        plan.movement = (goal != *movement).then_some(goal);
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_core::Source;

    fn journal(moves: &[&[(usize, f32, f32)]]) -> Journal {
        let mut j = Journal::default();
        for m in moves {
            j.add("test", "", m.to_vec(), None);
        }
        j
    }

    fn at(knobs: &[f32]) -> Sound {
        Sound { knobs: knobs.to_vec(), movement: Movement::default() }
    }

    #[test]
    fn undoes_one_and_all() {
        let j = journal(&[&[(0, 0.1, 0.5)], &[(0, 0.5, 0.7), (1, 0.0, 1.0)]]);
        assert_eq!(j.plan(Some("tx-2"), &at(&[0.7, 1.0]), false).restore, [(0, 0.5), (1, 0.0)]);
        assert_eq!(j.plan(None, &at(&[0.7, 1.0]), false).restore, [(0, 0.1), (1, 0.0)]);
    }

    #[test]
    fn leaves_what_the_user_moved() {
        let j = journal(&[&[(0, 0.1, 0.5), (1, 0.2, 0.3)]]);
        let p = j.plan(Some("tx-1"), &at(&[0.9, 0.3]), false);
        assert_eq!((p.restore, p.keep), (vec![(1, 0.2)], vec![0]));
        assert_eq!(j.plan(Some("tx-1"), &at(&[0.9, 0.3]), true).restore, [(0, 0.1), (1, 0.2)]);
    }

    /// Agent, user, agent: undoing everything returns to what the user chose, not further.
    #[test]
    fn a_user_edit_between_two_transactions_survives() {
        let j = journal(&[&[(0, 0.1, 0.5)], &[(0, 0.8, 0.9)]]);
        assert_eq!(j.plan(None, &at(&[0.9]), false).restore, [(0, 0.8)]);
    }

    #[test]
    fn a_second_undo_changes_nothing() {
        let mut j = journal(&[&[(0, 0.1, 0.5)]]);
        j.add("test", "undo", vec![(0, 0.5, 0.1)], None);
        assert_eq!(j.plan(Some("tx-1"), &at(&[0.1]), false), Plan::default());
        assert_eq!(j.plan(None, &at(&[0.1]), false), Plan::default());
        assert_eq!(j.plan(Some("tx-2"), &at(&[0.1]), false).restore, [(0, 0.5)]);
    }

    #[test]
    fn knows_who_set_a_value() {
        let j = journal(&[&[(0, 0.1, 0.5)]]);
        assert_eq!(j.author(0, 0.5).map(|t| t.id.as_str()), Some("tx-1"));
        assert!(j.author(0, 0.6).is_none() && j.author(1, 0.5).is_none());
    }

    fn moving(edit: impl FnOnce(&mut Movement), from: &Movement) -> Movement {
        let mut m = *from;
        edit(&mut m);
        m
    }

    #[test]
    fn movement_goes_back_part_by_part() {
        let start = Movement::default();
        let agent = moving(|m| { m.lfo[0].length = 5; m.connect(Source::Lfo(0), 0, 0.3); m.connect(Source::Steps, 1, 0.2); }, &start);
        let mut j = Journal::default();
        j.add("test", "", vec![], Some(Box::new((start, agent))));
        let with = |m: Movement| Sound { knobs: vec![0.0, 0.0], movement: m };
        assert_eq!(j.plan(Some("tx-1"), &with(agent), false).movement, Some(start));
        // The user turned one route down and added another.
        let user = moving(|m| { m.connect(Source::Steps, 1, 0.1); m.connect(Source::Follow, 0, 0.5); }, &agent);
        let p = j.plan(None, &with(user), false);
        let m = p.movement.unwrap();
        assert_eq!((m.lfo[0], m.depth(Source::Lfo(0), 0), m.depth(Source::Steps, 1), m.depth(Source::Follow, 0)), (start.lfo[0], 0.0, 0.1, 0.5));
        assert_eq!(p.keep_parts, [Part::Route(Source::Steps, 1)]);
        assert_eq!(j.plan(None, &with(user), true).movement.unwrap().depth(Source::Steps, 1), 0.0);
    }

    /// Sixteen routes, one swapped for another: there is never room for seventeen.
    #[test]
    fn a_full_set_of_routes_can_be_swapped_back() {
        let full = moving(|m| (0..16).for_each(|k| assert!(m.connect(Source::Lfo(0), k, 0.1))), &Movement::default());
        let swapped = moving(|m| { m.connect(Source::Lfo(0), 3, 0.0); m.connect(Source::Lfo(1), 3, 0.2); }, &full);
        let mut j = Journal::default();
        j.add("test", "", vec![], Some(Box::new((full, swapped))));
        let p = j.plan(None, &Sound { knobs: vec![0.0; 16], movement: swapped }, false);
        assert_eq!(changed(&p.movement.unwrap(), &full), []);
        assert_eq!(p.keep_parts, []);
    }
}
