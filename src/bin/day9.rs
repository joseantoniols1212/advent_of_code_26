
use adventofcode26;

use crate::{Cell::{Blockage, DownLeft, DownRight, LeftRight, TopDown, TopLeft, TopRight, Wildcard}, Direction::{Down, Left, Up, Right}};

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    TopDown,
    LeftRight,
    TopLeft,
    TopRight,
    DownLeft,
    DownRight,
    Wildcard,
    Blockage
}

impl std::fmt::Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TopDown => write!(f, "|"),
            Self::LeftRight => write!(f, "-"),
            Self::TopLeft => write!(f, "J"),
            Self::TopRight => write!(f, "L"),
            Self::DownLeft => write!(f, "7"),
            Self::DownRight => write!(f, "F"),
            Self::Wildcard => write!(f, "."),
            Self::Blockage => write!(f, "#"),
        }
    }
}

impl Default for Cell {
    fn default() -> Self {
        Cell::Blockage
    }
}

impl Cell {
    fn from_char(c: char) -> Self {
        match c {
            'F' => DownRight,
            'J' => TopLeft,
            '7' => DownLeft,
            'L' => TopRight,
            '.' => Wildcard,
            '#' => Blockage,
            '|' => TopDown,
            '-' => LeftRight,
            _ => panic!()
        }
    }

    fn accessible_from_down(&self) -> Option<bool> {
        match self {
            Cell::Wildcard => None,
            Cell::TopDown | Cell::DownLeft | Cell::DownRight => Some(true),
            _ => Some(false)
        }
    }

    fn accessible_from_top(&self) -> Option<bool> {
        match self {
            Cell::Wildcard => None,
            Cell::TopDown | Cell::TopLeft | Cell::TopRight => Some(true),
            _ => Some(false)
        }
    }


    fn accessible_from_left(&self) -> Option<bool> {
        match self {
            Cell::Wildcard => None,
            Cell::LeftRight | Cell::TopLeft | Cell::DownLeft => Some(true),
            _ => Some(false)
        }
    }

    fn accessible_from_right(&self) -> Option<bool> {
        match self {
            Cell::Wildcard => None,
            Cell::LeftRight | Cell::DownRight | Cell::TopRight => Some(true),
            _ => Some(false)
        }
    }
}

enum Direction {
    Up,
    Down,
    Right,
    Left
}

impl Direction {
    fn get_from_idx(idx1: (usize, usize), idx2: (usize, usize)) -> Option<Self> {
        if idx1.0 == idx2.0 && idx1.1+1 == idx2.1 { return Some(Self::Up) }
        else if idx1.0 == idx2.0 && idx1.1 == idx2.1+1 { return Some(Self::Down) }
        else if idx1.0+1 == idx2.0 && idx1.1 == idx2.1 { return Some(Self::Right) }
        else if idx1.0 == idx2.0+1 && idx1.1 == idx2.1 { return Some(Self::Left) }
        None
    }

    fn delta(&self) -> (isize, isize) {
        match self {
            Up => (0,-1),
            Down => (0,1),
            Right => (1,0),
            Left => (-1,0),
        }
    }

    fn get_directions(cell: Cell) -> Vec<Direction> {
        match cell {
            TopDown => vec![Up, Down],
            LeftRight => vec![Left, Right],
            TopLeft => vec![Up, Left],
            TopRight => vec![Up, Right],
            DownLeft => vec![Down, Left],
            DownRight => vec![Down, Right],
            Wildcard => vec![Down, Up, Left, Right],
            Blockage => vec![],
        }
    }
}

#[derive(Clone, Debug)]
struct Board<T: Clone + Copy + Default> {
    width: usize,
    height: usize,
    container: Vec<T>
}

impl<T: Clone + Copy + Default + PartialEq> PartialEq for Board<T> {
    fn eq(&self, other: &Self) -> bool {
        self.width == other.width && self.height == other.height && self.container.iter().zip(other.container.iter()).take(self.width*self.height).all(|(x,y )| x == y)
    }
}

impl<T: Clone + Copy + Default> Board<T> {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            container: vec![T::default(); width*height],
        }
    }

    fn get(&self, x: usize, y: usize) -> Option<T> {
        if x >= self.width || y >= self.height {
            return None
        }

        Some(self.container[(y as usize)*self.width+(x as usize)])
    }

    fn insert(&mut self, x: usize, y: usize, item: T) {
        if x >= self.width || y >= self.height {
            panic!()
        }

        self.container[y*self.width+x] = item;
    }
}

fn position_factor(x: usize, y: usize) -> usize {
    1 + 1000*x + y
}

fn cell_value(cell: Cell) -> usize {
    match cell {
        Cell::TopDown => 2,
        Cell::LeftRight => 3,
        Cell::DownRight => 5,
        Cell::DownLeft => 7,
        Cell::TopRight => 11,
        Cell::TopLeft => 13,
        _ => 0
    }
}

fn evaluate_board(board: &Board<Cell>) -> usize {
    let mut res = 0;
    
    for x in 0..board.width {
        for y in 0..board.height {
            let cell = board.get(x, y).unwrap();
            let factor = position_factor(x, y);
            //println!("({x}, {y}) - cell: {:?} / factor: {factor}", cell);
            res += cell_value(cell) * factor;
        }
    }

    res
}

fn preprocess_input(input: &str) -> Board<Cell> {
    let v = input.trim()
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| (Cell::from_char(c), x ,y))
        })
        .collect::<Vec<_>>();
    
    let w = v.iter().map(|(_, x, _)| x).max().unwrap()+1;
    let h = v.iter().map(|(_, _, y)| y).max().unwrap()+1;

    let mut board = Board::new(w, h);

    for (c, x, y) in v {
        board.insert(x, y, c);
    }

    board
}

fn part1(input: &str) -> usize {
    let mut board = preprocess_input(input);

    loop {
        let prev_board = board.clone();
        // println!("{:?}", board);
        for i in 0..board.width {
            for j in 0..board.height {
                if let Some(Cell::Wildcard) = board.get(i, j) {
                    let top = (if j == 0 {None} else {board.get(i, j-1)}).unwrap_or_default().accessible_from_down();
                    let down = board.get(i , j+1).unwrap_or_default().accessible_from_top();
                    let left = (if i == 0 {None} else {board.get(i-1, j )}).unwrap_or_default().accessible_from_right();
                    let right = board.get(i+1, j ).unwrap_or_default().accessible_from_left();

                    match (top, down, left, right) {
                        // Solve by having two connected solved neigbors
                        (Some(true), Some(true), _, _) => board.insert(i, j, Cell::TopDown),
                        (Some(true), _, Some(true), _) => board.insert(i, j, Cell::TopLeft),
                        (Some(true), _ ,_, Some(true)) => board.insert(i, j, Cell::TopRight),
                        (_, Some(true), Some(true), _) => board.insert(i, j, Cell::DownLeft),
                        (_, Some(true), _, Some(true)) => board.insert(i, j, Cell::DownRight),
                        (_, _, Some(true), Some(true)) => board.insert(i, j, Cell::LeftRight),
                        
                        // Solve by having two non connected solved neigbors
                        (None | Some(true), None | Some(true), Some(false), Some(false)) => board.insert(i, j, Cell::TopDown),
                        (None | Some(true), Some(false), None | Some(true), Some(false)) => board.insert(i, j, Cell::TopLeft),
                        (None | Some(true), Some(false) ,Some(false), None | Some(true)) => board.insert(i, j, Cell::TopRight),
                        (Some(false), None | Some(true), None | Some(true), Some(false)) => board.insert(i, j, Cell::DownLeft),
                        (Some(false), None | Some(true), Some(false), None | Some(true)) => board.insert(i, j, Cell::DownRight),
                        (Some(false), Some(false), None | Some(true), None | Some(true)) => board.insert(i, j, Cell::LeftRight),
                        
                        // Blocked
                        (_, Some(false), Some(false), Some(false)) | (Some(false), _, Some(false), Some(false)) | (Some(false), Some(false), _, Some(false)) | (Some(false), Some(false), Some(false), _) => board.insert(i, j, Cell::Blockage),
                        
                        // Unsolved
                        _ => {},
                    }
                }
            }
        }
        if prev_board == board {
            return evaluate_board(&board);
        }
    }
}

fn part2(input: &str) -> usize {
    let mut board = preprocess_input(input);

    // First we solve as much of the board as possible (like part1)
    loop {
        let prev_board = board.clone();
        // println!("{:?}", board);
        for i in 0..board.width {
            for j in 0..board.height {
                if let Some(Cell::Wildcard) = board.get(i, j) {
                    let top = (if j == 0 {None} else {board.get(i, j-1)}).unwrap_or_default().accessible_from_down();
                    let down = board.get(i , j+1).unwrap_or_default().accessible_from_top();
                    let left = (if i == 0 {None} else {board.get(i-1, j )}).unwrap_or_default().accessible_from_right();
                    let right = board.get(i+1, j ).unwrap_or_default().accessible_from_left();

                    match (top, down, left, right) {
                        // Solve by having two connected solved neigbors
                        (Some(true), Some(true), _, _) => board.insert(i, j, Cell::TopDown),
                        (Some(true), _, Some(true), _) => board.insert(i, j, Cell::TopLeft),
                        (Some(true), _ ,_, Some(true)) => board.insert(i, j, Cell::TopRight),
                        (_, Some(true), Some(true), _) => board.insert(i, j, Cell::DownLeft),
                        (_, Some(true), _, Some(true)) => board.insert(i, j, Cell::DownRight),
                        (_, _, Some(true), Some(true)) => board.insert(i, j, Cell::LeftRight),
                        
                        // Solved by having two non connected solved neigbors
                        (None | Some(true), None | Some(true), Some(false), Some(false)) => board.insert(i, j, Cell::TopDown),
                        (None | Some(true), Some(false), None | Some(true), Some(false)) => board.insert(i, j, Cell::TopLeft),
                        (None | Some(true), Some(false) ,Some(false), None | Some(true)) => board.insert(i, j, Cell::TopRight),
                        (Some(false), None | Some(true), None | Some(true), Some(false)) => board.insert(i, j, Cell::DownLeft),
                        (Some(false), None | Some(true), Some(false), None | Some(true)) => board.insert(i, j, Cell::DownRight),
                        (Some(false), Some(false), None | Some(true), None | Some(true)) => board.insert(i, j, Cell::LeftRight),
                        
                        // Blocked
                        (_, Some(false), Some(false), Some(false)) | (Some(false), _, Some(false), Some(false)) | (Some(false), Some(false), _, Some(false)) | (Some(false), Some(false), Some(false), _) => board.insert(i, j, Cell::Blockage),
                        
                        // Unsolved
                        _ => {},
                    }
                }
            }
        }
        if prev_board == board {
            break
        }
    }

    solve(board).map(|b| evaluate_board(&b)).expect("no solution")
}

const SHAPES: [Cell; 6] = [TopDown, LeftRight, TopLeft, TopRight, DownLeft, DownRight];

/// Shapes a wildcard at (x, y) can take without contradicting its neighbours
fn options(board: &Board<Cell>, x: usize, y: usize) -> Vec<Cell> {
    let top = (if y == 0 {None} else {board.get(x, y-1)}).unwrap_or_default().accessible_from_down();
    let down = board.get(x, y+1).unwrap_or_default().accessible_from_top();
    let left = (if x == 0 {None} else {board.get(x-1, y)}).unwrap_or_default().accessible_from_right();
    let right = board.get(x+1, y).unwrap_or_default().accessible_from_left();

    let ok = |connects: bool, neighbour: Option<bool>| if connects { neighbour != Some(false) } else { neighbour != Some(true) };

    SHAPES.into_iter().filter(|s| {
        ok(s.accessible_from_top() == Some(true), top)
            && ok(s.accessible_from_down() == Some(true), down)
            && ok(s.accessible_from_left() == Some(true), left)
            && ok(s.accessible_from_right() == Some(true), right)
    }).collect()
}

/// Fill every wildcard that has a single option. Returns false on contradiction.
fn propagate(board: &mut Board<Cell>) -> bool {
    loop {
        let mut changed = false;
        for x in 0..board.width {
            for y in 0..board.height {
                if board.get(x, y) != Some(Wildcard) { continue }
                match options(board, x, y).as_slice() {
                    [] => return false,
                    [only] => { board.insert(x, y, *only); changed = true; }
                    _ => {}
                }
            }
        }
        if !changed { return true }
    }
}

/// Follows the pipes from (x, y). Returns the loop length if it closes using only solved cells.
fn closed_loop_len(board: &Board<Cell>, x: usize, y: usize, seen: &mut [bool]) -> Option<usize> {
    let (mut cx, mut cy) = (x, y);
    let mut from: Option<(usize, usize)> = None;
    let mut len = 0;
    loop {
        seen[cy * board.width + cx] = true;
        len += 1;
        let cell = board.get(cx, cy)?;
        // Pick the connection we didn't come from
        let next = Direction::get_directions(cell).into_iter()
            .filter_map(|d| { let (dx, dy) = d.delta(); Some((cx.checked_add_signed(dx)?, cy.checked_add_signed(dy)?)) })
            .find(|&n| Some(n) != from)?;
        if next == (x, y) { return Some(len) }
        if matches!(board.get(next.0, next.1), None | Some(Wildcard)) { return None }
        from = Some((cx, cy));
        (cx, cy) = next;
    }
}

/// True if there is a closed loop that doesn't go through every free cell
fn has_small_loop(board: &Board<Cell>) -> bool {
    let total = board.container.iter().filter(|&&c| c != Blockage).count();
    let mut seen = vec![false; board.width * board.height];
    for x in 0..board.width {
        for y in 0..board.height {
            let c = board.get(x, y).unwrap();
            if c == Blockage || c == Wildcard || seen[y * board.width + x] { continue }
            if let Some(len) = closed_loop_len(board, x, y, &mut seen) && len < total {
                return true;
            }
        }
    }
    false
}

/// Guess + propagate + backtrack
fn solve(mut board: Board<Cell>) -> Option<Board<Cell>> {
    if !propagate(&mut board) || has_small_loop(&board) { return None }

    // Branch on the wildcard with fewest options
    let mut best: Option<(usize, usize, Vec<Cell>)> = None;
    for x in 0..board.width {
        for y in 0..board.height {
            if board.get(x, y) != Some(Wildcard) { continue }
            let opts = options(&board, x, y);
            if best.as_ref().is_none_or(|(_, _, b)| opts.len() < b.len()) {
                best = Some((x, y, opts));
            }
        }
    }

    let Some((x, y, opts)) = best else { return Some(board) }; // all solved, single loop
    for shape in opts {
        let mut candidate = board.clone();
        candidate.insert(x, y, shape);
        if let Some(solved) = solve(candidate) { return Some(solved) }
    }
    None
}

fn main() {
    let input = adventofcode26::read_input(9);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE_1: (&str, usize, usize) = ("F-7
|#|
L-J", 50104, 50104);

    const EXAMPLE_2: (&str, usize, usize) = ("..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........", 1853455, 2663193);

    const EXAMPLE_3: (&str, usize, usize) = ("...#..
......
F...F.
L..7..
......
...#..", 290521, 662985);

    #[test]
    fn test_parse() {
        assert_eq!(
            preprocess_input(EXAMPLE_1.0), 
            Board { 
                width: 3, 
                height: 3, 
                container: vec![
                    Cell::DownRight, Cell::LeftRight, Cell::DownLeft,
                    Cell::TopDown, Cell::Blockage, Cell::TopDown,
                    Cell::TopRight, Cell::LeftRight, Cell::TopLeft
                ] 
            }
        )
    }

    #[test]
    fn test1_part1() {
        assert_eq!(part1(EXAMPLE_1.0), EXAMPLE_1.1);
    }

    #[test]
    fn test1_evaluate_board() {
        assert_eq!(evaluate_board(&preprocess_input(EXAMPLE_1.0)), EXAMPLE_1.1);
    }

    #[test]
    fn test1_position_factor() {
        assert_eq!(position_factor(0, 0), 1);
    }

    #[test]
    fn test2_position_factor() {
        assert_eq!(position_factor(2, 25), 2026);
    }

    #[test]
    fn test3_position_factor() {
        assert_eq!(cell_value(Cell::from_char('J'))*position_factor(2, 25), 26338);
    }

    #[test]
    fn test2_part1() {
        assert_eq!(part1(EXAMPLE_2.0), EXAMPLE_2.1);
    }

    #[test]
    fn test3_part1() {
        assert_eq!(part1(EXAMPLE_3.0), EXAMPLE_3.1);
    }

    #[test]
    fn test1_part2() {
        assert_eq!(part2(EXAMPLE_1.0), EXAMPLE_1.2);
    }

    #[test]
    fn test2_part2() {
        assert_eq!(part2(EXAMPLE_2.0), EXAMPLE_2.2);
    }

    #[test]
    fn test3_part2() {
        assert_eq!(part2(EXAMPLE_3.0), EXAMPLE_3.2);
    }



}