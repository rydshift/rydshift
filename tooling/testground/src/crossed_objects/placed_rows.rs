//! A trait object of the crate's naming a closure generic code takes as a function, whose methods
//! take a `&mut` of vectors of it nested in a vector and of a deque of it, and give back a `&mut`
//! of an inner vector, crossing to generic code and back, and such a deque handed to generic code
//! itself: what each side pushes, removes, swaps and rotates through the place, an inner vector
//! put in it and changed after among them, is the other's.

use std::collections::VecDeque;

fn step(by: u8) -> impl Fn(u8) -> u8 + Clone + 'static {
    move |value| value.wrapping_add(by)
}

trait Shelver<F: Fn(u8) -> u8> {
    fn shelve(&self, rows: &mut Vec<Vec<F>>, function: F);

    fn rotate(&self, queue: &mut VecDeque<F>);

    fn first<'rows>(&self, rows: &'rows mut Vec<Vec<F>>) -> Option<&'rows mut Vec<F>>;
}

struct Plain(u8);

impl<F: Fn(u8) -> u8> Shelver<F> for Plain {
    fn shelve(&self, rows: &mut Vec<Vec<F>>, function: F) {
        match rows.first_mut() {
            Some(first) => first.push(function),
            None => rows.push(vec![function]),
        }
        rows.push(Vec::new());
        let last = rows.len() - 1;
        rows.swap(0, last);
    }

    fn rotate(&self, queue: &mut VecDeque<F>) {
        for _ in 0..self.0 {
            if let Some(front) = queue.pop_front() {
                queue.push_back(front);
            }
        }
    }

    fn first<'rows>(&self, rows: &'rows mut Vec<Vec<F>>) -> Option<&'rows mut Vec<F>> {
        rows.retain(|row| !row.is_empty());
        rows.insert(0, Vec::new());
        rows.first_mut()
    }
}

/// Each function of each row, applied to `value`.
fn applied<F: Fn(u8) -> u8>(rows: &[Vec<F>], value: u8) -> Vec<Vec<u8>> {
    rows.iter()
        .map(|row| row.iter().map(|function| function(value)).collect())
        .collect()
}

fn shelved<F: Fn(u8) -> u8>(
    shelver: &dyn Shelver<F>,
    mut rows: Vec<Vec<F>>,
    function: F,
    more: F,
) -> Vec<Vec<u8>> {
    shelver.shelve(&mut rows, function);
    if let Some(first) = shelver.first(&mut rows) {
        first.push(more);
    }
    applied(&rows, 1)
}

fn rotated<F: Fn(u8) -> u8>(shelver: &dyn Shelver<F>, queue: &mut VecDeque<F>, function: F) {
    queue.push_front(function);
    shelver.rotate(queue);
}

fn made_shelver<F: Fn(u8) -> u8>(start: u8) -> Box<dyn Shelver<F>> {
    Box::new(Plain(start))
}

pub(super) fn placed_rows() {
    let plain = Plain(2);
    println!(
        "{:?}",
        shelved(&plain, vec![vec![step(1)], Vec::new()], step(2), step(3))
    );
    let mut queue = VecDeque::from(vec![step(4), step(5)]);
    rotated(&plain, &mut queue, step(6));
    println!(
        "{:?}",
        queue.iter().map(|function| function(0)).collect::<Vec<_>>()
    );
    let made = made_shelver(1);
    let mut rows = vec![Vec::new(), vec![step(7)]];
    made.shelve(&mut rows, step(8));
    if let Some(first) = made.first(&mut rows) {
        first.push(step(9));
        first.push(step(11));
        first.swap(0, 1);
    }
    println!("{:?}", applied(&rows, 10));
    made.rotate(&mut queue);
    println!(
        "{:?}",
        queue.iter().map(|function| function(0)).collect::<Vec<_>>()
    );
}
