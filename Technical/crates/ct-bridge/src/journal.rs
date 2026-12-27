//! What agents changed, so that it can be shown, explained and taken back.

use ct_core::now_ms;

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
    pub reverted_for_level: bool,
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
    /// Changed by someone else since; left alone.
    pub keep: Vec<usize>,
}

impl Journal {
    pub fn add(&mut self, client: &str, reason: &str, moves: Vec<(usize, f32, f32)>) -> &Tx {
        self.count += 1;
        if self.list.len() == KEEP {
            self.list.remove(0);
        }
        let (client, reason) = (client.to_string(), reason.to_string());
        self.list.push(Tx { id: format!("tx-{}", self.count), client, reason, at_ms: now_ms(), moves, reverted_for_level: false });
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
    /// their value stays. `force` goes back regardless.
    pub fn plan(&self, id: Option<&str>, now: &[f32], force: bool) -> Plan {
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
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn journal(moves: &[&[(usize, f32, f32)]]) -> Journal {
        let mut j = Journal::default();
        for m in moves {
            j.add("test", "", m.to_vec());
        }
        j
    }

    #[test]
    fn undoes_one_and_all() {
        let j = journal(&[&[(0, 0.1, 0.5)], &[(0, 0.5, 0.7), (1, 0.0, 1.0)]]);
        assert_eq!(j.plan(Some("tx-2"), &[0.7, 1.0], false).restore, [(0, 0.5), (1, 0.0)]);
        assert_eq!(j.plan(None, &[0.7, 1.0], false).restore, [(0, 0.1), (1, 0.0)]);
    }

    #[test]
    fn leaves_what_the_user_moved() {
        let j = journal(&[&[(0, 0.1, 0.5), (1, 0.2, 0.3)]]);
        let p = j.plan(Some("tx-1"), &[0.9, 0.3], false);
        assert_eq!((p.restore, p.keep), (vec![(1, 0.2)], vec![0]));
        assert_eq!(j.plan(Some("tx-1"), &[0.9, 0.3], true).restore, [(0, 0.1), (1, 0.2)]);
    }

    /// Agent, user, agent: undoing everything returns to what the user chose, not further.
    #[test]
    fn a_user_edit_between_two_transactions_survives() {
        let j = journal(&[&[(0, 0.1, 0.5)], &[(0, 0.8, 0.9)]]);
        assert_eq!(j.plan(None, &[0.9], false).restore, [(0, 0.8)]);
    }

    #[test]
    fn a_second_undo_changes_nothing() {
        let mut j = journal(&[&[(0, 0.1, 0.5)]]);
        j.add("test", "undo", vec![(0, 0.5, 0.1)]);
        assert_eq!(j.plan(Some("tx-1"), &[0.1], false), Plan::default());
        assert_eq!(j.plan(None, &[0.1], false), Plan::default());
        assert_eq!(j.plan(Some("tx-2"), &[0.1], false).restore, [(0, 0.5)]);
    }

    #[test]
    fn knows_who_set_a_value() {
        let j = journal(&[&[(0, 0.1, 0.5)]]);
        assert_eq!(j.author(0, 0.5).map(|t| t.id.as_str()), Some("tx-1"));
        assert!(j.author(0, 0.6).is_none() && j.author(1, 0.5).is_none());
    }
}
