use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;
use clap::Parser;

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
#[allow(dead_code)]
mod todo;

#[derive(Parser, Debug)]
#[command(version, name = "aoc2026")]
struct Args {
    day: usize,
    part: usize,
    input: PathBuf,
}

const SOLUTIONS: &[(fn(&str) -> Result<i32>, fn(&str) -> Result<i32>)] = &[
    (day01::part_one, day01::part_two),
    (day02::part_one, day02::part_two),
    (day03::part_one, day03::part_two),
    (day04::part_one, day04::part_two),
    (day05::part_one, day05::part_two),
    (day06::part_one, day06::part_two),
];

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let contents = fs::read_to_string(args.input)?;
    let (part_one, part_two) = SOLUTIONS[args.day - 1];
    println!(
        "{}",
        match args.part {
            1 => part_one(&contents)?,
            2 => part_two(&contents)?,
            _ => panic!("Invalid part"),
        }
    );

    Ok(())
}
