//! Which mod breaks the game: half of the suspects at each try, the player
//! says whether the problem came back, and the last try checks the answer.
//! Only decides; placing files and starting the game is up to the caller.

use std::collections::BTreeSet;

pub struct Search {
    /// Every mod that was on, to put them all back but one, and to notice
    /// that the list changed meanwhile.
    all: BTreeSet<String>,
    /// The problem came back with these and the cleared ones: one of these
    /// brings it. The likeliest first.
    suspects: Vec<String>,
    /// Seen working together: they stay on, so that a mod that only breaks
    /// next to another one is found too.
    cleared: Vec<String>,
    done: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The game works with every mod but this one.
    Found(String),
    /// Still broken without this one: several mods, or the game itself.
    NotAlone(String),
}

impl Search {
    /// `None` under two mods: playing without the only one says it all.
    pub fn new(suspects: Vec<String>) -> Option<Self> {
        (suspects.len() > 1).then(|| Search {
            all: suspects.iter().cloned().collect(),
            suspects,
            cleared: Vec::new(),
            done: 0,
        })
    }

    pub fn all(&self) -> &BTreeSet<String> {
        &self.all
    }

    pub fn suspects(&self) -> &[String] {
        &self.suspects
    }

    /// The last suspect, once only the check is left.
    pub fn accused(&self) -> Option<&str> {
        match self.suspects.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// The suspects of this try.
    fn half(&self) -> usize {
        self.suspects.len().div_ceil(2)
    }

    /// The mods to load for this try.
    pub fn on(&self) -> BTreeSet<String> {
        if let Some(accused) = self.accused() {
            let mut rest = self.all.clone();
            rest.remove(accused);
            return rest;
        }
        let half = &self.suspects[..self.half()];
        self.cleared.iter().chain(half).cloned().collect()
    }

    /// Whether the problem came back in this try. Returns the end of the
    /// search, or `None` when another try is needed.
    pub fn answer(&mut self, back: bool) -> Option<Outcome> {
        self.done += 1;
        if let Some(accused) = self.accused() {
            let accused = accused.to_string();
            return Some(if back {
                Outcome::NotAlone(accused)
            } else {
                Outcome::Found(accused)
            });
        }
        let rest = self.suspects.split_off(self.half());
        if !back {
            self.cleared
                .extend(std::mem::replace(&mut self.suspects, rest));
        }
        None
    }

    /// This try's number and how many there are at most.
    pub fn step(&self) -> (usize, usize) {
        let halvings = self.suspects.len().next_power_of_two().ilog2() as usize;
        (self.done + 1, self.done + halvings + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("m{i}")).collect()
    }

    /// Runs a search against a game that breaks when `broken` says so.
    fn run(n: usize, broken: impl Fn(&BTreeSet<String>) -> bool) -> (Outcome, usize) {
        let mut search = Search::new(names(n)).unwrap();
        let most = search.step().1;
        for tries in 1.. {
            assert!(search.step().0 == tries && tries <= most);
            if let Some(end) = search.answer(broken(&search.on())) {
                return (end, tries);
            }
        }
        unreachable!()
    }

    #[test]
    fn every_culprit_is_found_and_checked_in_few_tries() {
        for n in 2..=20 {
            let most = (n as f64).log2().ceil() as usize + 1;
            for culprit in names(n) {
                let (end, tries) = run(n, |on| on.contains(&culprit));
                assert_eq!(end, Outcome::Found(culprit));
                assert!(tries <= most, "{n} mods took {tries} tries");
            }
        }
        assert_eq!(Search::new(names(7)).unwrap().step(), (1, 4));
        assert!(Search::new(names(1)).is_none() && Search::new(names(0)).is_none());
    }

    #[test]
    fn two_mods_that_only_break_together_give_one_of_them() {
        for n in 2..=9 {
            let mods = names(n);
            for a in &mods {
                for b in mods.iter().filter(|b| *b != a) {
                    let (end, _) = run(n, |on| on.contains(a) && on.contains(b));
                    assert!(end == Outcome::Found(a.clone()) || end == Outcome::Found(b.clone()));
                }
            }
        }
    }

    #[test]
    fn nobody_is_accused_for_two_culprits_or_a_broken_game() {
        for n in 2..=9 {
            assert!(matches!(run(n, |_| true).0, Outcome::NotAlone(_)));
            let mods = names(n);
            for a in &mods {
                for b in mods.iter().filter(|b| *b != a) {
                    let (end, _) = run(n, |on| on.contains(a) || on.contains(b));
                    assert!(matches!(end, Outcome::NotAlone(_)));
                }
            }
        }
    }
}
