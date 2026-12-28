//! Recent step durations, so slowness can be located instead of guessed. Memory only.
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

const KEPT: usize = 300;
static RECENT: Mutex<VecDeque<(String, u64)>> = Mutex::new(VecDeque::new());

#[derive(Debug, Eq, PartialEq)]
pub struct Step {
    pub name: String,
    pub count: usize,
    pub median_ms: u64,
    pub max_ms: u64,
}

pub fn record(name: impl Into<String>, elapsed: Duration) {
    let mut recent = RECENT.lock().unwrap_or_else(PoisonError::into_inner);
    if recent.len() == KEPT {
        recent.pop_front();
    }
    recent.push_back((name.into(), u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)));
}

/// Slowest first.
pub fn summary() -> Vec<Step> {
    let recent = RECENT.lock().unwrap_or_else(PoisonError::into_inner);
    let mut by_name: BTreeMap<&str, Vec<u64>> = BTreeMap::new();
    for (name, ms) in recent.iter() {
        by_name.entry(name).or_default().push(*ms);
    }
    let mut steps: Vec<Step> = by_name
        .into_iter()
        .map(|(name, mut all)| {
            all.sort_unstable();
            Step { name: name.to_owned(), count: all.len(), median_ms: all[all.len() / 2], max_ms: all[all.len() - 1] }
        })
        .collect();
    steps.sort_by(|a, b| b.median_ms.cmp(&a.median_ms));
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_grouped_with_median_and_slowest_first() {
        for ms in [30, 10, 20] {
            record("timing test slow", Duration::from_millis(ms + 90_000));
        }
        record("timing test fast", Duration::from_millis(1));
        let steps = summary();
        let slow = steps.iter().position(|s| s.name == "timing test slow").expect("slow");
        let fast = steps.iter().position(|s| s.name == "timing test fast").expect("fast");
        assert!(slow < fast);
        assert_eq!((steps[slow].count, steps[slow].median_ms, steps[slow].max_ms), (3, 90_020, 90_030));
    }
}
