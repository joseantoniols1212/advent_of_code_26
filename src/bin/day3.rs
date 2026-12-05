use std::{cmp::min, collections::HashSet};

use adventofcode26;

fn preprocess_input(input: &str) -> (HashSet<(u32, u32)>, u32, u32) {
    let lines: Vec<&str> = input.trim().lines().collect();
    let h = lines.len();
    let w = lines[0].len();

    let a: Vec<(u32, u32)> = lines.iter()
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars().enumerate()
                .filter(|(_, x)| *x == '#')
                .map(move |(j, _)| (i as u32, j as u32))
        })
        .collect();

    (HashSet::from_iter(a), h as u32, w as u32)
}

fn part1(input: &str) -> u32 {
    let (hs, w, h) = preprocess_input(input);

    let mut counter = 0;

    for i in 0..(w-1) {
        for j in 0..(h-1) {
            if hs.contains(&(i,j)) {
                let m = min(w-i, h-j);
                for k in 1..m {
                    if hs.contains(&(i+k, j)) && hs.contains(&(i, j+k)) && hs.contains(&(i+k, j+k)) {
                        counter += 1;
                    }
                }
            }
        }
    }

    counter
}

fn part2(input: &str) -> u32 {
    let (hs, w, h) = preprocess_input(input);

    let mut counter = 0;

    for i in 0..(w-1) {
        for j in 0..(h-1) {
            let m = min(w-i, h-j);
            for k in 1..m {
                for r in 0..k {
                    if hs.contains(&(i,j+r)) && hs.contains(&(i+r, j+k)) && hs.contains(&(i+k, j+k-r)) && hs.contains(&(i+k-r, j)) {
                        counter += 1;
                    }
                }
            }
        }
    }

    counter
}

fn main() {
    let input = adventofcode26::read_input(3);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES_1: [&str; 2] = [
"#...#
.....
.....
.....
#...#",
"#.###
.##.#
##.##
.#.#.
.##.#"
    ];

    const EXAMPLES_2: [&str; 2] = [
"#...#
.....
..#.#
.....
#.#.#",
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
    ];

    const EXAMPLES_5: [&str; 1] = [
"#.#.#
.....
#.#.#
.....
#.#.#"
];

    const EXAMPLES_30: [&str; 1] = [
"#####
#####
#####
#####
#####"
];

    const EXAMPLES_2_6: [&str; 2] = ["..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"]; 

    const EXAMPLE_2_1: &str = "#.#
...
#.#"; 


    const EXAMPLE_2_5: &str = "#.###
.##.#
##.##
.#.#.
.##.#"; 

    const EXAMPLE_2_196: &str = "#######
#######
#######
#######
#######
#######
#######"; 



    #[test]
    fn test1_part1() {
        for example in EXAMPLES_1 {
            assert_eq!(part1(example), 1);
        }
    }

    #[test]
    fn test2_part1() {
        for example in EXAMPLES_2 {
            assert_eq!(part1(example), 2);
        }
    }

    #[test]
    fn test5_part1() {
        for example in EXAMPLES_5 {
            assert_eq!(part1(example), 5);
        }
    }
    #[test]
    fn test30_part1() {
        for example in EXAMPLES_30 {
            assert_eq!(part1(example), 30);
        }
    }

    #[test]
    fn test1_part2() {
        for (i, example) in EXAMPLES_2_6.iter().enumerate() {
            assert_eq!(part2(example),6, "Item {}", i);
        }
    }
    
    #[test]
    fn test2_part2() {
        assert_eq!(part2(EXAMPLE_2_5),5);
    }
    
    #[test]
    fn test3_part2() {
        assert_eq!(part2(EXAMPLE_2_196),196);
    }


    #[test]
    fn test4_part2() {
        assert_eq!(part2(EXAMPLE_2_1),1);
    }

}