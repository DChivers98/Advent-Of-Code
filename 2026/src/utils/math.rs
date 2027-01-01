use std::cmp::Ord;
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Mul;

pub fn multiply<T>(nums: &[T]) -> T
where
    T: Copy + Mul<Output = T> + From<u8>,
{
    nums.iter().fold(1.into(), |total, &n| total * n)
}

pub fn top_x<T>(nums: &[T], x: usize) -> Vec<T>
where
    T: Copy + Eq + Hash + Ord,
{
    let mut counts = HashMap::new();

    for &item in nums {
        *counts.entry(item).or_insert(0usize) += 1;
    }

    let mut sorted: Vec<T> = counts.keys().copied().collect();

    sorted.sort_by(|a, b| counts[b].cmp(&counts[a]).then_with(|| a.cmp(b)));

    sorted.truncate(x);
    sorted
}

pub fn bottom_x<T>(nums: &[T], x: usize) -> Vec<T>
where
    T: Copy + Eq + Hash + Ord,
{
    let mut counts = HashMap::new();

    for &item in nums {
        *counts.entry(item).or_insert(0usize) += 1;
    }

    let mut sorted: Vec<T> = counts.keys().copied().collect();

    sorted.sort_by(|a, b| counts[a].cmp(&counts[b]).then_with(|| a.cmp(b)));

    sorted.truncate(x);
    sorted
}
