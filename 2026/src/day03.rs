use anyhow::Result;

#[allow(dead_code)]
fn print_kernel(grid: &Vec<Vec<char>>, x: usize, y: usize, kernel_size: usize) {
    for j in 0..(kernel_size) {
        for i in 0..(kernel_size) {
            print!("{}", grid[y + j][x + i]);
        }
        print!("\n");
    }
}

pub fn part_one(data: &str) -> Result<i32> {
    let grid: Vec<Vec<char>> = data.lines().map(|l| l.chars().collect()).collect();
    let mut square_count = 0;

    let height = grid.len();
    let width = grid[0].len();

    for kernel_size in 2..=(height.min(width)) {
        for y in 0..=(height - kernel_size) {
            for x in 0..=(width - kernel_size) {
                if grid[y + 0][x + 0] == '#'
                    && grid[y + kernel_size - 1][x + 0] == '#'
                    && grid[y + kernel_size - 1][x + kernel_size - 1] == '#'
                    && grid[y + 0][x + kernel_size - 1] == '#'
                {
                    square_count += 1;
                }
            }
        }
    }

    Ok(square_count)
}

#[allow(dead_code)]
fn print_rotated_boundary(bdry: &[char], offset: usize) {
    for i in 0..bdry.len() {
        print!("{}", bdry[(i + offset) % bdry.len()]);
    }
    println!("");
}

pub fn part_two(data: &str) -> Result<i32> {
    let grid: Vec<Vec<char>> = data.lines().map(|l| l.chars().collect()).collect();
    let mut square_count = 0;

    let height = grid.len();
    let width = grid[0].len();

    for kernel_size in 2..=(height.min(width)) {
        for y in 0..=(height - kernel_size) {
            for x in 0..=(width - kernel_size) {
                let mut boundary = String::new();
                boundary.extend(&grid[y][x..x + kernel_size]);
                for j in 1..(kernel_size - 1) {
                    boundary.push(grid[y + j][x + kernel_size - 1]);
                }
                boundary.extend(grid[y + kernel_size - 1][x..x + kernel_size].iter().rev());
                for j in (1..(kernel_size - 1)).rev() {
                    boundary.push(grid[y + j][x]);
                }
                let boundary: Vec<_> = boundary.chars().collect();

                for offset in 0..(kernel_size - 1) {
                    let mut tree_corners = true;
                    for corner in [
                        0,
                        kernel_size - 1,
                        2 * (kernel_size - 1),
                        3 * (kernel_size - 1),
                    ] {
                        if boundary[(corner + offset) % boundary.len()] != '#' {
                            tree_corners = false;
                        }
                    }
                    if tree_corners {
                        square_count += 1
                    }
                }
            }
        }
    }

    Ok(square_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn part_one_examples() -> Result<()> {
        assert_eq!(
            part_one(concat!(
                "#.#.#\n", ".....\n", "#.#.#\n", ".....\n", "#.#.#\n",
            ))?,
            5
        );
        assert_eq!(
            part_one(concat!(
                "#####\n", "#####\n", "#####\n", "#####\n", "#####\n",
            ))?,
            30
        );
        Ok(())
    }

    #[test]
    fn part_two_examples() -> Result<()> {
        assert_eq!(
            part_two(concat!(
                "#...#\n", ".....\n", ".....\n", ".....\n", "#...#\n",
            ))?,
            1
        );
        assert_eq!(
            part_two(concat!(
                "....#..\n",
                ".......\n",
                "#......\n",
                ".......\n",
                "......#\n",
                ".......\n",
                "..#....\n",
            ))?,
            1
        );
        assert_eq!(
            part_two(concat!(
                "#..#..#\n",
                ".......\n",
                ".......\n",
                "#..#..#\n",
                ".......\n",
                ".......\n",
                "#..#..#\n",
            ))?,
            6
        );
        Ok(())
    }
}
