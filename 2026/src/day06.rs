use std::collections::{HashMap, HashSet, VecDeque};

use anyhow::Result;

// NOTE: There are 1681 unique numbers in my puzzle input. 1681 == 41**2 so I'll assume the input is
// a perfect square of side length 41 with no missing entries. This means the corners are the only
// lights that will have only two connections.
// Then I can identiy the middle in a few ways:
// - Construct the entire square by pathfinding from corner to corner
// - Find the only square whos shortest distance is the same to all four corners
// - Remove every node with 2 or 3 connection (the boundary), repeat until one node is left
//
// How do I want to represent the connections?
// - Adjacency matrix
// - Bi-directional hashmap
// - [x] Node-Vec<Node> hashmap
//

fn build_graph<'a>(data: &'a str) -> HashMap<&'a str, Vec<&'a str>> {
    let mut lights: HashMap<&'a str, Vec<&'a str>> = HashMap::new();

    for connections in data.lines().map(|l| l.trim()) {
        let mut parts = connections.split('-');
        let light = parts.next().unwrap();

        if lights.get(light).is_none() {
            lights.insert(light, vec![]);
        }

        for other_light in parts.next().unwrap().split(',') {
            lights.get_mut(light).unwrap().push(other_light);

            match lights.get_mut(other_light) {
                Some(other_connections) => {
                    other_connections.push(light);
                }
                None => {
                    lights.insert(other_light, vec![light]);
                }
            }
        }
    }

    return lights;
}

pub fn part_one<'a>(data: &'a str) -> Result<i32> {
    let mut lights = build_graph(data);

    while lights.len() > 1 {
        println!(
            "2-connected {}",
            lights.values().filter(|x| x.len() == 2).count()
        );
        println!(
            "3-connected {}",
            lights.values().filter(|x| x.len() == 3).count()
        );
        println!(
            "4-connected {}",
            lights.values().filter(|x| x.len() == 4).count()
        );

        lights.retain(|_, v| v.len() == 4);
        let keys: HashSet<&'a str> = lights.keys().map(|x| *x).collect();

        for (_, v) in lights.iter_mut() {
            v.retain(|k| keys.contains(k));
        }

        println!("{}", lights.len());
    }

    Ok(lights.keys().next().unwrap().parse().unwrap())
}

#[allow(dead_code)]
fn print_grid(grid: &[&str], side_length: usize) {
    for y in 0..side_length {
        for x in 0..side_length {
            let id = grid[y * side_length + x];
            for _ in 0..(4 - id.len()) {
                print!(" ")
            }
            print!("{} ", id);
        }
        print!("\n");
    }
}

fn coords_of(grid: &[&str], side_length: usize, light: &str) -> (i32, i32) {
    for y in 0..side_length {
        for x in 0..side_length {
            if grid[y * side_length + x] == light {
                return (x as i32, y as i32);
            }
        }
    }
    unreachable!()
}

fn rotate_ccw_once(grid: Vec<&str>, side_length: usize) -> Vec<&str> {
    let mut out = vec![];

    for x in (0..side_length).rev() {
        for y in 0..side_length {
            out.push(grid[y * side_length + x]);
        }
    }

    out
}

pub fn part_two<'a>(data: &'a str) -> Result<i32> {
    let lights = build_graph(data);
    let side_length = lights.len().isqrt();

    let mut grid: Vec<&'a str> = Vec::with_capacity(lights.len());
    grid.resize(lights.len(), "");

    let corner = match lights.iter().find(|(_, v)| v.len() == 2) {
        Some((k, _)) => *k,
        None => unreachable!("There must be at least 1 corner"),
    };
    grid[0] = corner;

    // Dijkstra to find shortest path
    let mut prev: HashMap<&'a str, &'a str> = HashMap::new();
    let mut dist: HashMap<&'a str, usize> = HashMap::new();
    let mut unvisited: HashSet<&'a str> = HashSet::new();

    for light in lights.keys() {
        prev.insert(*light, "");
        dist.insert(*light, usize::MAX);
        unvisited.insert(*light);
    }
    *dist.get_mut(corner).unwrap() = 0;

    // NOTE: Intentionally avoid terminating the search at one of the corners to get a minimum
    // spanning tree from the first corner to the rest of the graph.
    while !unvisited.is_empty() {
        let (min_k, min_v) = dist
            .iter()
            .map(|(k, v)| (*k, *v))
            .filter(|(k, _)| unvisited.contains(k))
            .min_by_key(|(_, v)| *v)
            .unwrap();
        unvisited.remove(min_k);

        for other_light in &lights[min_k] {
            // NOTE: Edge lengths are always 1 in a uniform grid
            let new_dist = min_v + 1;

            if new_dist < dist[other_light] {
                *dist.get_mut(other_light).unwrap() = new_dist;
                *prev.get_mut(other_light).unwrap() = min_k;
            }
        }
    }

    // Build the x=0 and y=0 boundaries
    let mut other_corners = lights
        .iter()
        .filter(|(k, v)| v.len() == 2 && **k != corner && dist[*k] == side_length - 1)
        .map(|(k, v)| (*k, v));

    let (mut light, _) = other_corners.next().unwrap();
    let mut x = side_length - 1;
    while light != corner {
        grid[x] = light;
        x -= 1;
        light = prev[light];
    }

    let (mut light, _) = other_corners.next().unwrap();
    let mut y = side_length - 1;
    while light != corner {
        grid[y * side_length] = light;
        y -= 1;
        light = prev[light];
    }

    for y in 1..side_length {
        // Flood fill row-by-row
        for x in 1..side_length {
            let above = grid[(y - 1) * side_length + x];
            let to_be_placed = *lights[above]
                .iter()
                .filter(|light| !grid[0..(y * side_length)].contains(light))
                .next()
                .unwrap();
            grid[y * side_length + x] = to_be_placed;
        }
    }

    // WARN: As I don't want to bother implementing horizontal and vertical flips, this sultion has
    // 25% chance of working since the grid is randomly "flipped" along the x/y axis during the
    // conversion from a graph to a grid.
    for rotation in 0..4 {
        if rotation != 0 {
            grid = rotate_ccw_once(grid, side_length);
        }

        let mut base_offset = coords_of(&grid, side_length, "1");
        base_offset.0 = 47 - base_offset.0;
        base_offset.1 = 30 - base_offset.1;

        let (x2, y2) = coords_of(&grid, side_length, "2");
        if x2 + base_offset.0 == 29 && y2 + base_offset.1 == 59 {
            let (x3, y3) = coords_of(&grid, side_length, "3");
            if x3 + base_offset.0 == 56 && y3 + base_offset.1 == 35 {
                println!(
                    "{:?} {:?}",
                    coords_of(&grid, side_length, "2026"),
                    base_offset
                );
            }
        }
    }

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
