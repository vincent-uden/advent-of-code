use std::{
    collections::{HashMap, HashSet},
    fmt::{Display, Error},
    str::FromStr,
};

use anyhow::{Result, anyhow};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Op {
    Append(char),
    Multiply(char),
    Divide(char),
    /// (From, To)
    Replace(char, char),
    Octal,
    Backspace,
}

impl FromStr for Op {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        if s == "[oct]" {
            return Ok(Op::Octal);
        } else if s == "[bksp]" {
            return Ok(Op::Backspace);
        }

        let no_braces: Vec<char> = s.chars().filter(|ch| *ch != '[' && *ch != ']').collect();

        if no_braces[0] == '*' {
            return Ok(Op::Multiply(no_braces[1]));
        } else if no_braces[0] == '/' {
            return Ok(Op::Divide(no_braces[1]));
        } else if no_braces.len() == 1 {
            return Ok(Op::Append(no_braces[0]));
        } else if no_braces.len() == 4 {
            return Ok(Op::Replace(no_braces[0], no_braces[3]));
        }

        Err(anyhow!("Couldn't parse {}", s))
    }
}

fn execute<T: Into<String> + PartialEq + Display>(value: T, op: Op) -> String {
    let value = value.to_string();
    match op {
        Op::Append(a) => {
            if value == "0" {
                a.to_string()
            } else {
                format!("{}{}", value, a)
            }
        }
        Op::Multiply(a) => format!(
            "{}",
            value.parse::<u32>().unwrap() * a.to_digit(10).unwrap()
        ),
        Op::Divide(a) => format!(
            "{}",
            value.parse::<u32>().unwrap() / a.to_digit(10).unwrap()
        ),
        Op::Replace(a, b) => value
            .chars()
            .map(|ch| if ch == a { b } else { ch })
            .collect(),
        Op::Octal => format!("{:o}", value.parse::<i32>().unwrap()),
        Op::Backspace => {
            if value.len() == 1 {
                "0".to_string()
            } else {
                let mut out = value.to_string();
                out.pop();
                out
            }
        }
    }
}

pub fn part_one(data: &str) -> Result<i32> {
    let operations: Vec<Op> = data
        .trim()
        .split(" ")
        .map(Op::from_str)
        .collect::<Result<_>>()?;

    let mut reachable: HashSet<i32> = HashSet::new();
    for x in 0..operations.len() {
        for y in 0..operations.len() {
            for z in 0..operations.len() {
                let op_codes = [operations[x], operations[y], operations[z]];
                let final_value = op_codes
                    .iter()
                    .fold("0".to_string(), |acc, op| execute(acc, *op));
                reachable.insert(final_value.parse::<i32>().unwrap());
            }
        }
    }

    Ok(reachable.iter().sum())
}

pub fn part_two(data: &str) -> Result<i32> {
    let operations: Vec<Op> = data
        .trim()
        .split(" ")
        .map(Op::from_str)
        .collect::<Result<_>>()?;

    let mut discovered: HashSet<(String, Op)> = HashSet::new();

    let mut stack = vec![];
    for op in &operations {
        stack.push(("0".to_string(), *op));
    }

    while !stack.is_empty() {
        let next = stack.pop().unwrap();

        if discovered.contains(&next) {
            continue;
        }
        discovered.insert(next.clone());

        let (value, op) = next;
        let new_value = execute(value.clone(), op);

        // There is no need to visit the old value again. All its copies are already in the stack
        if new_value.len() <= 4 {
            for op in &operations {
                stack.push((new_value.clone(), *op));
            }
        }
    }

    let mut unique: HashSet<String> = HashSet::new();
    for (value, _) in &discovered {
        unique.insert(value.clone());
    }

    Ok(unique.iter().map(|x| x.parse::<i32>().unwrap()).sum())
}

#[allow(unused_imports)]
#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn part_one_examples() -> Result<()> {
        assert_eq!(execute("0", Op::Append('3')), "3");
        assert_eq!(
            execute(&execute("0", Op::Append('3')), Op::Append('3')),
            "33"
        );
        assert_eq!(execute("0", Op::Multiply('3')), "0");
        assert_eq!(execute("123", Op::Multiply('3')), "369");
        assert_eq!(execute("0", Op::Divide('7')), "0");
        assert_eq!(execute("118", Op::Divide('7')), "16");
        assert_eq!(execute("16", Op::Divide('7')), "2");
        assert_eq!(execute("101", Op::Replace('1', '8')), "808");
        assert_eq!(execute("0", Op::Replace('0', '8')), "8");
        assert_eq!(execute("123", Op::Octal), "173");
        assert_eq!(execute("173", Op::Octal), "255");
        assert_eq!(execute("26", Op::Backspace), "2");
        assert_eq!(execute("2", Op::Backspace), "0");

        assert_eq!("[9]".parse::<Op>().unwrap(), Op::Append('9'));
        assert_eq!("[*9]".parse::<Op>().unwrap(), Op::Multiply('9'));
        assert_eq!("[/2]".parse::<Op>().unwrap(), Op::Divide('2'));
        assert_eq!("[1->9]".parse::<Op>().unwrap(), Op::Replace('1', '9'));
        assert_eq!("[oct]".parse::<Op>().unwrap(), Op::Octal);
        assert_eq!("[bksp]".parse::<Op>().unwrap(), Op::Backspace);

        assert_eq!(part_one("[9] [*9] [/2] [1->9] [oct] [bksp]")?, 4268);

        Ok(())
    }

    #[test]
    fn part_two_examples() -> Result<()> {
        assert_eq!(part_two("[9] [*9] [/2] [1->9] [oct] [bksp]")?, 35332647);

        Ok(())
    }
}
