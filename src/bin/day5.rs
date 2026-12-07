use std::{collections::HashSet, vec};

use adventofcode26;

use crate::Instruction::{Append, Backspace, Divide, Multiply, Octal, Replace};

#[derive(Debug)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace
}

fn parse_number(iter: impl Iterator<Item = char>) -> u32 {
    iter.collect::<String>().parse().unwrap()
}

fn append_command(n: u32, x: u32) -> u32 {
    let mut a = n.to_string();
    a.push_str(&x.to_string());
    a.parse().unwrap()
}

fn octal_command(mut n: u32) -> u32 {
    let mut i = 0;
    let mut res = 0;

    while n > 0 {
        res += (n % 8) * 10_u32.pow(i);
        n /= 8;    
        i += 1;
    }

     res
}

fn replace_command(mut n: u32, x: u32, y: u32) -> u32 {
    if n == 0 && x == 0 {
        return y
    }

    let mut i = 0;
    let mut res = 0;

    while n > 0 {
        let a = if n % 10 == x {y} else {n % 10};
        res += a * 10_u32.pow(i);
        n /= 10;    
        i += 1;
    }

    res
}

fn parse_instruction(mut iter: impl Iterator<Item = char>) -> Instruction {
    let start = iter.next();
    let mut buffer = vec![];

    if let Some(x) = start {
        if x == '*' {
            return Multiply(parse_number(iter));
        } else if x == '/' {
            return Divide(parse_number(iter));
        } else if x == 'o' {
            return Octal;
        } else if x == 'b' {
            return Backspace
        }
        buffer.push(x);
    } else {
        panic!("Some character expected");
    }

    let mut buffer2  = vec![];
    let mut first_number_flag = true;

    while let Some(x) = iter.next() {
        if x.is_numeric() && first_number_flag {
            buffer.push(x);
        } else if x.is_numeric() {
            buffer2.push(x);
        } else if first_number_flag {
            first_number_flag = false;
        }
    }

    let n1 = parse_number(buffer.into_iter());

    if first_number_flag {
        return Append(n1);
    }

    let n2 = parse_number(buffer2.into_iter());
    return Replace(n1, n2)
}


fn apply_instruction(n: u32, instruction: &Instruction) -> u32 {
    match instruction {
        Append(x) => append_command(n, *x),
        Multiply(x) => n*x,
        Divide(x) => n / x,
        Replace(x, y) => replace_command(n, *x, *y),
        Octal => octal_command(n),
        Backspace => n / 10,
    }
}

fn preprocess_input(input: &str) -> Vec<Instruction> {
    input
        .split("[")
        .skip(1)
        .map(|a| a.chars().take_while(|x| *x != ']'))
        .map(parse_instruction)
        .collect()
}


fn part1(input: &str) -> u32 {
    let instructions = preprocess_input(input);

    let mut numbers = HashSet::from([0]);

    fn rec(numbers: &mut HashSet<u32>, instructions: &Vec<Instruction>, n: u32, depth: u32) {
        numbers.insert(n);
        
        if depth == 0 {return}

        for instruction in instructions {
            let next = apply_instruction(n, &instruction);
            numbers.insert(next);
            rec(numbers, &instructions, next, depth-1);
        }
    }

    rec(&mut numbers, &instructions, 0, 3);

    numbers.into_iter().sum()
}


fn part2(input: &str) -> u32 {
    let instructions = preprocess_input(input);

    let mut numbers: [bool; 10000] = [false; 10000];

    fn rec(numbers: &mut [bool; 10000], instructions: &Vec<Instruction>, n: u32) {
        numbers[n as usize] = true;

        for instruction in instructions {
            let next = apply_instruction(n, &instruction);
            if next < 10000 && !numbers[next as usize] {
                numbers[next as usize] = true;
                rec(numbers, &instructions, next);        
            }
        }
    }

    rec(&mut numbers, &instructions, 0);

    (0..10000).into_iter()
        .filter(|i| numbers[*i])
        .map(|i| i as u32)
        .sum()
}

fn main() {
    let input = adventofcode26::read_input(5);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
use super::*;


    #[test]
    fn test1_instructions() {
        assert_eq!(apply_instruction(0, &Append(9)), 9);
        assert_eq!(apply_instruction(9, &Octal), 11);
        assert_eq!(apply_instruction(10, &Backspace), 1);
    }

    
    #[test]
    fn test1_append() {
        assert_eq!(append_command(0, 3), 3);
    }
    
    #[test]
    fn test2_append() {
        assert_eq!(append_command(3, 3), 33);
    }

    #[test]
    fn test1_replace() {
        assert_eq!(replace_command(101, 1, 8), 808);
    }


    #[test]
    fn test2_replace() {
        assert_eq!(replace_command(0, 0, 8), 8);
    }

 
    #[test]
    fn test1_octal() {
        assert_eq!(octal_command(123), 173);
    }

    #[test]
    fn test2_octal() {
        assert_eq!(octal_command(173), 255);
    }

 
    const EXAMPLE_1_1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test1_part1() {
        assert_eq!(part1(EXAMPLE_1_1), 4268);
    }


    #[test]
    fn test1_part2() {
        assert_eq!(part2(EXAMPLE_1_1), 35332647);
    }


}