use std::{collections::{HashMap, HashSet}};

use adventofcode26;

#[derive(Debug, Clone)]
enum Command<'a> {
    At((i32, i32)),
    From((i32, i32), &'a str),
    Between(&'a str, &'a str)
}

fn preprocess_input(input: &str) -> Vec<(&str, Command<'_>)> {
    input.trim()
        .lines()
        .map( |line| {
            let (pos, command_str) = line.split_once("is").unwrap();
            let command_parts = command_str.trim().split(' ').collect::<Vec<_>>();
            let command = match command_parts[0] {
                "at" => {
                    let x = command_parts[1].split(',').collect::<Vec<_>>();
                    Command::At((x[0].parse().unwrap(), x[1].parse().unwrap()))
                },
                "between" => Command::Between(command_parts[1], command_parts[3]),
                _ => {
                    let x = command_parts[0].split(',').collect::<Vec<_>>();
                    Command::From((x[0].parse().unwrap(), x[1].parse().unwrap()), command_parts[2])
                },
            };
            (pos.trim(), command)
        }).collect()
}

fn part1(input: &str, target: &str) -> (i32, i32) {
    let commands = preprocess_input(input);

    let mut relevant_nodes: HashSet<&str> = HashSet::new();
    relevant_nodes.insert(target);

    let mut neighbors: HashMap<&str, Vec<&str>> = HashMap::new();

    let mut stack: Vec<&str> = vec![target];

    while let Some(node) = stack.pop() {
        for command in commands.iter().filter(|(a, _)| *a == node).map(|x| x.1.clone()) {
            match command {
                Command::At(_) => {
                    neighbors.insert(node, Vec::new());
                },
                Command::From(_, n) => {
                    neighbors.insert(node, vec![n]);
                    relevant_nodes.insert(n);
                    stack.push(n);
                },
                Command::Between(a, b) => {
                    neighbors.insert(node, vec![a,b]);
                    relevant_nodes.insert(a);
                    relevant_nodes.insert(b);
                    stack.push(a);
                    stack.push(b);
                }
            }

        }
    }

    let mut coordinates: HashMap<&str, (i32, i32)> = HashMap::new();
    
    let mut level: Vec<&str> = neighbors
        .clone()
        .into_iter()
        .filter(|(_, neigh)|
            neigh.iter().filter(|&n| !coordinates.contains_key(n)).count() == 0
        )
        .map(|(a, _)| a)
        .collect();

    while !level.is_empty() {
        for node in level {
            for command in commands.iter().filter(|(a, _)| *a == node).map(|x| &x.1) {
                match command {
                    Command::At(p) => {
                        coordinates.insert(node, *p);
                    },
                    Command::Between(a, b) => {
                        let (x1, y1) = coordinates.get(a).unwrap();
                        let (x2, y2) = coordinates.get(b).unwrap();
                        coordinates.insert(node, ((x1+x2)/2, (y1+y2)/2));
                    },
                    Command::From((x, y), a) => {
                        let (ax, ay) = coordinates.get(a).unwrap();
                        coordinates.insert(node, (ax+x, ay+y));
                    },   
                };
            }
        }

        level = neighbors
            .clone()
            .into_iter()
            .filter(|(node, neigh)|
                neigh.iter().filter(|&n| !coordinates.contains_key(n)).count() == 0 && !coordinates.contains_key(node)
            )
            .map(|(a, _)| a)
            .collect();

    }

    *coordinates.get(target).unwrap()
}


#[derive(Debug, PartialEq, Clone)]
struct Equation<'a> {
    coefficients: HashMap<&'a str, f64>,
    independent_term: (f64, f64)
}

impl<'a> Equation<'a> {
    fn from_command(a: &'a str, com: Command<'a>) -> Self {
        let mut c = HashMap::new();
        c.insert(a, 1.);
        let mut i = (0., 0.); 

        match com {
            Command::At((x, y)) => i = (x as f64, y as f64),
            Command::From((x, y), n) => {
                c.insert(n, -1.);
                i = (x as f64, y as f64);
            }
            Command::Between(x, y) => {
                c.extend([(x, -0.5), (y, -0.5)]);
            }
        }

        Self {
            coefficients: c,
            independent_term: i,
        }
    }


    fn reduce(&mut self, using_eq: &Equation<'a>, variable: &str) -> bool {
        if !self.coefficients.contains_key(variable) || !using_eq.coefficients.contains_key(variable) { return false }
    
        let uc = using_eq.coefficients.get(variable).unwrap();
        let cc = self.coefficients.get(variable).unwrap();
        let quotient = cc / uc;

        for (variable, coef) in &using_eq.coefficients {
            self.coefficients.entry(variable).and_modify(|c| *c -= quotient*coef ).or_insert(-quotient*coef);
            if self.coefficients.get(variable).unwrap().abs() < 1e-9 {
                self.coefficients.remove(variable);
            }
        }

        let uit = using_eq.independent_term;
        let cit = self.independent_term;
        self.independent_term = (cit.0 - quotient*uit.0, cit.1 - quotient*uit.1);

        true
    }
}

fn solve_system<'a>(equations: &mut [Equation<'a>], target: &str) -> (f64, f64) {
    let mut vars: Vec<&'a str> = {
        let mut set: HashSet<&'a str> = HashSet::new();
        for eq in equations.iter() {
            set.extend(eq.coefficients.keys().copied());
        }
        set.into_iter().collect()
    };
    vars.sort();

    let mut used_eq: HashSet<usize> = HashSet::new();

    for var in vars.iter() {
        
        let Some(pivot_idx) = equations.iter().enumerate()
            .position(|(i, eq)| !used_eq.contains(&i) && eq.coefficients.get(var).is_some_and(|&c| c.abs() > 1e-9))
        else {
            continue;
        };

        used_eq.insert(pivot_idx);
        let pivot = equations[pivot_idx].clone();


        for (i, eq) in equations.iter_mut().enumerate() {
            if i != pivot_idx {
                eq.reduce(&pivot, var);
            }
        }
    }

    let eqs = equations
        .iter()
        .filter(|e| e.coefficients.contains_key(target))
        .collect::<Vec<_>>();


    let eq = eqs[0];

    let (x, y) = eq.independent_term;
    let c = eq.coefficients.get(target).unwrap();
    
    (x / c, y /c)
}

fn part2(input:&str, target: &str) -> (i32, i32) {
    let commands = preprocess_input(input);

    let mut equations = Vec::new();
    for (n, com) in &commands {
        equations.push(Equation::from_command(n, com.clone()));
    }

    let (x, y) = solve_system(&mut equations, target);

    (x.round() as i32, y.round() as i32)
}

fn main() {
    let input = adventofcode26::read_input(7);
    let (x1, y1) = part1(&input, "SHOVEL");
    println!("Part 1: {x1},{y1}");
    let (x2, y2) = part2(&input, "X");
    println!("Part 2: {x2},{y2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test1_part1() {
        assert_eq!(part1(EXAMPLE, "SHOVEL"), (10185, 13797))
    }

    #[test]
    fn test1_reduce() {
        let mut eq1 = Equation { coefficients: HashMap::from([("x", 1.),("y", 1.)]), independent_term: (1., 1.) };        
        let eq2 = Equation { coefficients: HashMap::from([("y", 1.)]), independent_term: (1., 0.) };

        assert!(eq1.reduce(&eq2, "y"));
        assert_eq!(eq1.coefficients.get("x").unwrap(), &1.0);
        assert_eq!(eq1.independent_term, (0., 1.));
    }

    #[test]
    fn test1_solve_system(){
        let mut system: Vec<Equation> = vec![
            Equation { coefficients: HashMap::from([("x", 1.)]), independent_term: (1., 1.) },
        ];

        assert_eq!(solve_system(&mut system, "x"), (1., 1.));
    }

    #[test]
    fn test2_solve_system(){
        let mut system: Vec<Equation> = vec![
            Equation { coefficients: HashMap::from([("x", 1.),("y", 1.)]), independent_term: (1., 1.) },
            Equation { coefficients: HashMap::from([("y", 1.)]), independent_term: (1., 0.) },
        ];

        assert_eq!(solve_system(&mut system, "x"), (0., 1.));
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(EXAMPLE, "SHOVEL"), (10185, 13797));
    }

}