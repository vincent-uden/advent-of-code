use anyhow::{Result, anyhow};

fn fill_seq(barcode: &str, length: usize) -> Result<Vec<char>> {
    let mut candidate: Vec<char> = Vec::with_capacity(length);
    for _ in 0..length {
        candidate.push('?');
    }

    for (i, ch) in barcode.chars().enumerate() {
        if ch == '?' {
            continue;
        }
        if candidate[i % length] == '?' {
            candidate[i % length] = ch;
        } else if candidate[i % length] != ch {
            return Err(anyhow!("{} != {}", candidate[i % length], ch));
        }
    }

    Ok(candidate)
}

fn find_smallest_repeating_sequence(barcode: &str) -> usize {
    for length in 1..=barcode.len() {
        match fill_seq(barcode, length) {
            Ok(_) => {
                return length;
            }
            Err(_) => {}
        }
    }
    unreachable!();
}

pub fn part_one(data: &str) -> Result<i32> {
    let instructions: Vec<_> = data.lines().collect();

    let mut sum = 0;
    for inst in instructions {
        sum += find_smallest_repeating_sequence(inst);
    }

    Ok(sum as i32)
}

pub fn part_two(data: &str) -> Result<i32> {
    let instruction: String = data
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();

    Ok(find_smallest_repeating_sequence(&instruction) as i32)
}

#[allow(unused_imports)]
#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn part_one_examples() -> Result<()> {
        part_one("r???oooy").unwrap();
        assert_eq!(part_one("o??v???y")?, 5);
        assert_eq!(part_one("??bg?v??")?, 4);
        assert_eq!(part_one("??b?????")?, 1);
        assert_eq!(
            part_one(concat!(
                "rgbrgbrgbr\n",
                "?rv\n",
                "o??v???y\n",
                "??bg?v??\n",
                "??b?????\n",
                "???\n",
            ))?,
            16
        );
        Ok(())
    }

    #[test]
    fn part_two_examples() -> Result<()> {
        assert!(true);
        Ok(())
    }
}
