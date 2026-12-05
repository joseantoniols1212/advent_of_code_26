use adventofcode26;

fn preprocess_input1(input: &str) -> Vec<Vec<(u32, char)>> {
    input.lines()
        .map(|line| {
            line
                .chars()
                .enumerate()
                .filter(|(_, c)| *c != '?' )
                .map(|(i, c)| (i as u32, c))
                .collect()
        })
        .collect()
}

fn part1(input: &str) -> u32 {
    let processed_input = preprocess_input1(input);

    let mut res = 0;

    for line in processed_input {
        let max = line.iter().map(|x| x.0).max().unwrap_or(1);

        for k in 1..=(max+1) {
            let mut v: Vec<Option<char>> = vec![None ;k as usize];
            let mut flag = true;
            for (i, c) in &line {
                let r = i.rem_euclid(k) as usize;
                
                if let Some(a) = v[r] {
                    if a != *c {
                        flag = false;
                        break
                    };
                } else {
                    v[r] = Some(*c);
                }
            }

            if flag {
                res += k;
                break;
            }
        }
    }

    res
}


fn preprocess_input2(input: &str) -> Vec<(u32, char)> {
    input.chars()
        .filter(|x| !x.is_whitespace())
        .enumerate()
        .filter(|(_, x)| *x != '?')
        .map(|(i, x)| (i as u32, x))
        .collect()
}

fn part2(input: &str) -> u32 {
    let processed_input = preprocess_input2(input);
    let max = processed_input.iter().map(|x| x.0).max().unwrap_or(1);

    let mut res = 0;

    for k in 1..=(max+1) {
        let mut v: Vec<Option<char>> = vec![None ;k as usize];
        let mut flag = true;
        for (i, c) in &processed_input {
            let r = i.rem_euclid(k) as usize;
            
            if let Some(a) = v[r] {
                if a != *c {
                    flag = false;
                    break
                };
            } else {
                v[r] = Some(*c);
            }
        }

        if flag {
            res += k;
            break;
        }
    }

    res
}

fn main() {
    let input = adventofcode26::read_input(4);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE2: &str = "??b?????";
    const EXAMPLE3: &str = "??bg?v??";
    const EXAMPLE4: &str = "o??v???y";
    const EXAMPLE5: &str = "rgbrgbrgbr";
    const EXAMPLE6: &str = "?rv";
    const EXAMPLE7: &str = "???";
    
    #[test]
    fn test1_part1() {
        assert_eq!(part1(EXAMPLE1), 16);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(EXAMPLE2), 1);
    }
    
    #[test]
    fn test3_part1() {
        assert_eq!(part1(EXAMPLE3), 4);
    }

    #[test]
    fn test4_part1() {
        assert_eq!(part1(EXAMPLE4), 5);
    }
    
    #[test]
    fn test5_part1() {
        assert_eq!(part1(EXAMPLE5), 3);
    }

    #[test]
    fn test6_part1() {
        assert_eq!(part1(EXAMPLE6), 2);
    }

    #[test]
    fn test7_part1() {
        assert_eq!(part1(EXAMPLE7), 1);
    }


    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test1_part2() {
        assert_eq!(part2(EXAMPLE_2), 16);
    }


}