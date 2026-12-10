use std::{collections::{HashMap, HashSet}, usize};

use adventofcode26;

fn preprocess_input(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut hs = HashMap::new();
    let mut edges: Vec<(u32, u32)> = Vec::new();
    
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let mut parts = line.split("-");
        let x: u32 = parts.next().unwrap().parse().unwrap();
        let ys: Vec<u32> = parts.next().unwrap()
            .split(",")
            .map(|x| x.parse().unwrap())
            .collect();
        
        let entry: &mut HashSet<u32> = hs.entry(x).or_default();
        for y in ys {
            entry.insert(y);
            edges.push((x, y));
        }
    }

    for (x, y) in edges {
        hs.entry(y).or_default().insert(x);
    }

    hs
}

fn part1(input: &str) -> u32 {
    let mut adjacency_list = preprocess_input(input);

    while adjacency_list.len() > 1 {
        let max = adjacency_list.iter()
            .map(|(_, s)| s.len())
            .max().unwrap();

        let xs: HashSet<u32> = adjacency_list.iter()
            .filter(|(_, y)| y.len() < max)
            .map(|(&x, _)| x)
            .collect();

        adjacency_list.retain(|_, s|  s.len() == max);

        adjacency_list.iter_mut()
            .for_each(|(_, s)| {
                xs.iter().for_each(|x| {
                    s.remove(x);
                });
            });
    }
    
    *adjacency_list.iter().next().unwrap().0
}


fn part2(input: &str, xs: [(i32, i32); 3], target: u32) -> (i32, i32) {
    let adjacency_list = preprocess_input(input);

    let n: usize = adjacency_list.len();
    let side: usize = (n as f64).sqrt().round() as usize;

    let mut grid: Vec<Vec<u32>> = vec![vec![0; side]; side];

    // Pick a corner (node with degree 2)
    let (&corner, _) = adjacency_list.iter()
        .filter(|(_, set)| set.len() == 2)
        .next().unwrap();

    grid[0][0] = corner;

    let find_intersection = |x: &u32, y: &u32| adjacency_list.get(x)
        .unwrap()
        .intersection(adjacency_list.get(y).unwrap());

    let mut visited: HashMap<u32, (usize, usize)> = HashMap::new();
    visited.insert(corner, (0,0));

    for i in 1..side {
        grid[i][0] = *adjacency_list.get(&grid[i-1][0]).unwrap().iter().find(
            |&x| adjacency_list.get(x).unwrap().len() < 4 && (!visited.contains_key(x))
        ).unwrap();
        visited.insert(grid[i][0], (i, 0));


        for j in 1..=(i-1) {
            grid[i][j] = *(find_intersection(&grid[i][j-1], &grid[i-1][j]))
                .find(|&x| !visited.contains_key(x)).unwrap();
            visited.insert(grid[i][j], (i,j));
        }


        
        grid[0][i] = *adjacency_list.get(&grid[0][i-1]).unwrap().iter().find(
            |&x| adjacency_list.get(x).unwrap().len() < 4 && (!visited.contains_key(x)) && x != &grid[i][0]
        ).unwrap(); 
        visited.insert(grid[0][i], (0,i));


        for j in 1..=(i-1) {
            grid[j][i] = *(find_intersection(&grid[j][i-1], &grid[j-1][i]))
                .find(|&x| !visited.contains_key(x)).unwrap();
            visited.insert(grid[j][i], (j, i));
        }


        grid[i][i] = *(find_intersection(&grid[i][i-1], &grid[i-1][i]))
            .find(|&x| !visited.contains_key(x)).unwrap();
        visited.insert(grid[i][i],(i,i));
    }

    let (tx, ty): (i32, i32) = match visited.get(&target) {
        Some((a, b)) => (*a as i32, *b as i32),
        _ => panic!(),
    };

    // Change coordinates so target_coords is (0, 0)
    let ys: Vec<(i32, i32)> = (1..=3)
        .map(|i| visited.get(&i).unwrap())
        .map(|(x, y)| (*x as i32 - tx, *y as i32 - ty))
        .collect();


    let distance = |(x1, y1): (i32, i32), (x2, y2): (i32, i32)| (x1-x2).abs() + (y1-y2).abs();
    let mut distances_ys: Vec<i32> = Vec::new();
    let mut distances_xs: Vec<i32> = Vec::new();

    for i in 0..3 {
        for j in 0..3 {
            distances_ys.push(distance(ys[i], ys[j]));
            distances_xs.push(distance(xs[i], xs[j]));
        }
    }

    if ys.len() > 3 { panic!() }

    let rotate = |(x, y): (i32, i32)| (y, -x);
    let reflect = |(x, y): (i32, i32)| (y, x);

    let matched = |y: &Vec<(i32, i32)>| {
        let (dx, dy) = (xs[0].0 - y[0].0, xs[0].1 - y[0].1);
        (0..3).map(|i| (y[i], xs[i]))
        .map(|((x1, y1), p2)| ((x1+dx, y1+dy) ,p2))
        .all(|((x1, y1), (x2, y2))| {
            x1 == x2 && y1 == y2
        })};

    let mut rotated: Vec<(i32, i32)> = ys;
    for _ in 0..4 {
        if matched(&rotated) {
            return (xs[0].0-rotated[0].0, xs[0].1-rotated[0].1)
        }
        rotated = rotated.iter().map(|&p| reflect(p)).collect();
        if matched(&rotated) {
            return (xs[0].0-rotated[0].0, xs[0].1-rotated[0].1)
        }
        rotated = rotated.iter().map(|&p| reflect(p)).collect();
        rotated = rotated.iter().map(|&p| rotate(p)).collect();
    }

    (-1, -1)
}

fn main() {
    let input = adventofcode26::read_input(6);
    println!("Part 1: {}", part1(&input));
    let res2 = part2(&input, [(47,30),(29,59),(56,35)], 2026);
    println!("Part 2: {},{}", res2.0, res2.1);
}

#[cfg(test)]
mod tests {
    use super::*;


    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test1_part() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(EXAMPLE, [(11,20),(10,22),(12,20)], 7), (12,22));
    }
}