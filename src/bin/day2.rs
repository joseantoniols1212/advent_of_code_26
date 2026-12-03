use std::collections::HashMap;

use adventofcode26;

const MAPPING: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn preprocess_input(input: &str) -> Vec<i32> {
    input
        .trim()
        .chars()
        .filter_map(|x| {
            MAPPING
                .iter()
                .position(|&y| x == y)
                .and_then(|idx| idx.try_into().ok())
            }).collect()
}

fn part1(input: &str) -> u32 {
    preprocess_input(input)
        .iter().fold((0, 0), |acc, &i| {
        let diff: u32 = (i + if i <= acc.1 {6} else {0} - acc.1).try_into().unwrap();
        (acc.0+diff, i)
    }).0.try_into().unwrap()
}

fn part2(input: &str) -> u32 {
    let processed_input = preprocess_input(input)
        .iter().fold(HashMap::new(), |mut acc:HashMap<_, _> , &i| {
            *acc.entry(i).or_insert(0) += 1;
            acc
        });
    
    let order: [i32; 6] = [0, 5, 4, 3, 2, 1];
    let mut prev = 0;
    let mut res = 0;

    for color in order {
        if let Some(&count) = processed_input.get(&color) {
            if count > 0 {
                let first_step: u32 = match (color - prev).rem_euclid(6) {
                    0 => 6,
                    d => d as u32,
                };

                res += first_step + (count-1)*6;
                prev = color;
            }
        }
    }

    res
}

fn main() {
    let input = adventofcode26::read_input(2);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "roygbv";
    const EXAMPLE2: &str = "vbgyor";
    const EXAMPLE3: &str = "vvvvvv";

    const EXAMPLE4: &str = "vrvbvg";
    const EXAMPLE5: &str = "groovyyoyo";
    const EXAMPLE6: &str = "roygbvroygbvroygbv";

    #[test]
    fn test1_part1() {
        assert_eq!(part1(EXAMPLE1), 11)
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(EXAMPLE2), 30)
    }

    #[test]
    fn test3_part1() {
        assert_eq!(part1(EXAMPLE3), 35)
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(EXAMPLE4), 33)
    }
    #[test]
    fn test2_part2() {
        assert_eq!(part2(EXAMPLE5), 55)
    }
    #[test]
    fn test3_part2() {
        assert_eq!(part2(EXAMPLE6), 103)
    }
}