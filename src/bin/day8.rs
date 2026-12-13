use adventofcode26;

fn preprocess_input(input: &str) -> (Vec<char>, usize, usize) {
    let v = input.trim()
        .lines()
        .map(|line|
            line.split(':').last().unwrap().trim()
        )
        .collect::<Vec<_>>();

    (v[0].chars().collect(), v[1].parse().unwrap(), v[2].parse().unwrap())
}

fn part1(input: &str) -> String {
    let (seed, start, len) = preprocess_input(input);

    let mut s = seed.clone();
    let mut n: usize = 1;

    while s.len() < start + len {
        let pick = &mut s[(n-1)..(2*n-1)] ;
        
        let mut extension = Vec::try_from(pick).ok().unwrap();
        extension.reverse();
        
        s.extend(extension.iter());

        n += 1;
    }

    String::from_iter(&s[(start-1)..(start+len-1)])
}

fn find_n(i: usize, s_len: usize) -> usize {
    // S = 1 + ... + final_n -> 2*S = n*(n+1)
    if i < s_len { return 0 };
    ((-1. + (1.+4.*2.*(i+1-s_len) as f64).sqrt())/2.).ceil() as usize
}

fn starting_i(n: usize, s_len: usize) -> usize {
    s_len+(n-1)*((n-1)+1)/2
}

fn find_i(i: usize, s_len: usize) -> usize {
    let mut n = find_n(i, s_len);
    let mut j = i;

    while n > 0 {
        let si = starting_i(n, s_len);
        let off = j - si;
        j = (n-1)+(n-1)-off;
        n = find_n(j, s_len);
    }

    return j;
}

fn part2(input: &str) -> String {
    let (seed, mut start, len) = preprocess_input(input);
    start += 100000000000000;

    ((start-1)..(start+len-1))
        .map(|x| find_i(x, seed.len()))
        .map(|i| seed[i])
        .collect()
}

fn main() {
    let input = adventofcode26::read_input(8);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }

    #[test]
    fn test0_find_n() {
        assert_eq!(find_n(0, 5), 0);
        assert_eq!(find_n(4, 5), 0);
    }

    #[test]
    fn test1_find_n() {
        assert_eq!(find_n(5, 5), 1);
    }

    #[test]
    fn test2_find_n() {
        assert_eq!(find_n(6, 5), 2);
        assert_eq!(find_n(7, 5), 2);
    }

    #[test]
    fn test3_find_n() {
        assert_eq!(find_n(8, 5), 3);
        assert_eq!(find_n(10, 5), 3);
    }    

    #[test]
    fn test1_find_i() {
        assert_eq!(find_i(7, 5), 1);
    }

        #[test]
    fn test2_find_i() {
        assert_eq!(find_i(10, 5), 2);
    }


    #[test]
    fn test3_find_i() {
        assert_eq!(find_i(4, 5), 4);
    }

    #[test]
    fn test4_find_i() {
        assert_eq!(find_i(5, 5), 0);
    }

    #[test]
    fn test5_find_i() {
        assert_eq!(find_i(6, 5), 2);
    }

    #[test]
    fn test6_find_i() {
        assert_eq!(find_i(8, 5), 4);
    }

    #[test]
    fn test7_find_i() {
        assert_eq!(find_i(9, 5), 3);
    }
}