use std::collections::HashMap;

use ::anyhow::Result;

fn sorted_amounts(ids: &[i32]) -> Vec<(i32, i32)> {
    let mut buckets: HashMap<i32, i32> = HashMap::new();
    for id in ids {
        buckets.insert(*id, buckets.get(&id).unwrap_or(&0) + 1);
    }

    let mut as_tuples: Vec<(i32, i32)> = buckets.into_iter().collect();
    as_tuples.sort_by_key(|(_, n)| *n);
    return as_tuples;
}

pub fn part_one(data: &str) -> Result<i32> {
    let ids = data
        .lines()
        .map(|line| line.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;

    let mut as_tuples = sorted_amounts(&ids);
    as_tuples.reverse();

    Ok(as_tuples[0].0 * as_tuples[1].0 * as_tuples[2].0)
}

pub fn part_two(data: &str) -> Result<i32> {
    let ids = data
        .lines()
        .map(|line| line.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;

    let mut as_tuples = sorted_amounts(&ids);

    Ok(as_tuples[0].0 * as_tuples[1].0 * as_tuples[2].0)
}
