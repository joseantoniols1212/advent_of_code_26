use std::collections::HashMap;

use adventofcode26;

fn preprocess_input(input: &str) -> Vec<(u32, u32)> {
    let ids: Vec<u32> = input.split("\n").filter_map(|x| x.parse().ok()).collect();
    
    ids.into_iter()
        .fold(HashMap::new(),|mut acc, id| 
            {
                *acc.entry(id).or_insert(0) += 1;
                acc
            }
        )
        .into_iter()
        .collect::<Vec<(u32, u32)>>()    
}

fn part1(input: &str) -> u32 {
    let mut key_value_pairs = preprocess_input(input);
    key_value_pairs.sort_by(|a, b| b.1.cmp(&a.1));

    key_value_pairs.into_iter()
        .take(3)
        .map(|(a, _)| a)
        .product()    
}

fn part2(input: &str) -> u32 {
    let mut key_value_pairs = preprocess_input(input);
    key_value_pairs.sort_by(|a, b| a.1.cmp(&b.1));

    key_value_pairs.into_iter()
        .take(3)
        .map(|(a, _)| a)
        .product()    
}

fn main() {
    let input = adventofcode26::read_input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
    ";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276)
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050)
    }
}