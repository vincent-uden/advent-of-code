use std::collections::HashMap;

use anyhow::Result;

// NOTE: There are 1681 unique numbers in my puzzle input. 1681 == 41**2 so I'll assume the input is
// a perfect square of side length 41 with no missing entries. This means the corners are the only
// lights that will have only two connections.
// Then I can identiy the middle in a few ways:
// - Construct the entire square by pathfinding from corner to corner
// - Find the only square whos shortest distance is the same to all four corners

pub fn part_one(data: &str) -> Result<i32> {
    let mut lights = HashMap::new();

    for connections in data.lines().map(|l| l.trim()) {
        for light in connections.split(['-', ',']) {
            lights.insert(light, ());
        }
    }

    println!("{}", lights.len());

    Ok((0))
}

pub fn part_two(data: &str) -> Result<i32> {
    todo!()
}

#[allow(unused_imports)]
#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn part_one_examples() -> Result<()> {
        assert_eq!(
            part_one(concat!(
                "7-8\n",
                "6-9,8\n",
                "1-4,6\n",
                "5-7,6,2\n",
                "9-2,4\n",
                "3-1\n",
                "8-3\n",
            ))?,
            6
        );
        Ok(())
    }

    #[test]
    fn part_two_examples() -> Result<()> {
        assert!(true);
        Ok(())
    }
}
