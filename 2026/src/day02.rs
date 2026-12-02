use std::{collections::HashMap, iter};

use anyhow::Result;

trait ClonableIterator: Iterator<Item = char> + Clone {}

fn run_program(waypoints: &str, program: &mut dyn Iterator<Item = char>) -> usize {
    let waypoints = iter::repeat(waypoints.chars()).flatten();
    let mut distance = 0;
    for next in program {
        distance += waypoints
            .clone()
            .skip(distance + 1)
            .take_while(|w| *w != next)
            .count()
            + 1;
    }
    distance
}

pub fn part_one(data: &str) -> Result<i32> {
    let mut program = data.trim().chars();
    Ok(run_program("roygbv", &mut program) as i32)
}

pub fn part_two(data: &str) -> Result<i32> {
    let mut priorities = HashMap::new();
    priorities.insert('r', 0);
    priorities.insert('o', 5);
    priorities.insert('y', 4);
    priorities.insert('g', 3);
    priorities.insert('b', 2);
    priorities.insert('v', 1);

    let mut program: Vec<char> = data.trim().chars().collect();
    program.sort_by_key(|c| priorities[c]);

    Ok(run_program("roygbv", &mut program.into_iter()) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn part_one_examples() -> Result<()> {
        assert_eq!(part_one("roygbv")?, 11);
        assert_eq!(part_one("vbgyor")?, 30);
        assert_eq!(part_one("vvvvvv")?, 35);
        Ok(())
    }

    #[test]
    fn part_two_examples() -> Result<()> {
        assert_eq!(part_two("rybryb")?, 32);
        assert_eq!(part_two("vrvbvg")?, 33);
        assert_eq!(part_two("groovyyoyo")?, 55);
        assert_eq!(part_two("roygbvroygbvroygbv")?, 103);
        Ok(())
    }
}
