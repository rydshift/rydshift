//! Mutable references to an enum whose variants hold nothing. A value of one is only which
//! variant it is, and what is assigned through a reference to it is what its owner has after.

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Debug)]
struct Ship {
    heading: Direction,
    log: Vec<Direction>,
}

fn turn(direction: &mut Direction) {
    *direction = match direction {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
    };
}

fn turn_twice(direction: &mut Direction) {
    turn(direction);
    turn(direction);
}

fn set(direction: &mut Direction, to: Direction) -> Direction {
    std::mem::replace(direction, to)
}

fn swap(left: &mut Direction, right: &mut Direction) {
    std::mem::swap(left, right);
}

fn turn_if_north(direction: &mut Direction) -> bool {
    if *direction == Direction::North {
        *direction = Direction::South;
        true
    } else {
        false
    }
}

fn turn_all(directions: &mut [Direction]) {
    for direction in directions.iter_mut() {
        turn(direction);
    }
}

fn turn_present(direction: &mut Option<Direction>) {
    if let Some(direction) = direction {
        turn(direction);
    }
}

impl Ship {
    fn come_about(&mut self) {
        self.log.push(self.heading);
        turn_twice(&mut self.heading);
    }

    fn heading_mut(&mut self) -> &mut Direction {
        &mut self.heading
    }
}

pub fn main() {
    let mut direction = Direction::North;
    turn(&mut direction);
    println!("turn: {direction:?}");
    turn_twice(&mut direction);
    println!("turn twice: {direction:?}");
    let before = set(&mut direction, Direction::North);
    println!("set: {before:?} then {direction:?}");
    let mut other = Direction::South;
    swap(&mut direction, &mut other);
    println!("swap: {direction:?} {other:?}");
    let turned = turn_if_north(&mut other);
    println!("turn if north: {turned} {other:?}");
    let turned = turn_if_north(&mut other);
    println!("and again: {turned} {other:?}");
    let mut directions = [Direction::North, Direction::West];
    turn_all(&mut directions);
    println!("turn all: {directions:?}");
    turn(&mut directions[0]);
    println!("turn one: {directions:?}");
    let mut list = vec![Direction::East; 2];
    turn_all(&mut list);
    if let Some(last) = list.last_mut() {
        turn(last);
    }
    println!("turn a vector: {list:?}");
    let mut present = Some(Direction::East);
    turn_present(&mut present);
    let mut absent = None;
    turn_present(&mut absent);
    println!("turn present: {present:?} {absent:?}");
    let mut ship = Ship {
        heading: Direction::West,
        log: Vec::new(),
    };
    ship.come_about();
    turn(&mut ship.heading);
    *ship.heading_mut() = Direction::North;
    turn(ship.heading_mut());
    println!("ship: {ship:?}");
    let mut pair = (Direction::North, 1);
    turn(&mut pair.0);
    println!("in a tuple: {pair:?}");
    let reference = &mut direction;
    *reference = Direction::West;
    turn(reference);
    println!("through a binding: {direction:?}");
}
