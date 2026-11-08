//! Covers: fixtures::program_graph, fixtures::program_matrix.
//! Graphs and matrices as programs: breadth- and depth-first orders, topological order and
//! shortest paths over binary heaps of `Reverse`, union-find and a spanning forest; and a generic
//! matrix with indexing, operators, `Display` and a shape check.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::fmt;
use std::ops::{Add, Index, IndexMut, Mul};

struct Graph {
    adjacency: Vec<Vec<(usize, u64)>>,
}

impl Graph {
    fn from_edges(node_count: usize, edges: &[(usize, usize, u64)], undirected: bool) -> Self {
        let mut adjacency = vec![Vec::new(); node_count];
        for &(from, to, weight) in edges {
            adjacency[from].push((to, weight));
            if undirected {
                adjacency[to].push((from, weight));
            }
        }
        for neighbors in &mut adjacency {
            neighbors.sort_by_key(|&(node, weight)| (node, weight));
        }
        Self { adjacency }
    }

    fn breadth_first(&self, start: usize) -> Vec<usize> {
        let mut visited = vec![false; self.adjacency.len()];
        let mut queue = VecDeque::from([start]);
        let mut order = Vec::new();
        visited[start] = true;
        while let Some(node) = queue.pop_front() {
            order.push(node);
            for &(neighbor, _) in &self.adjacency[node] {
                if !visited[neighbor] {
                    visited[neighbor] = true;
                    queue.push_back(neighbor);
                }
            }
        }
        order
    }

    fn depth_first(&self, node: usize, visited: &mut [bool], order: &mut Vec<usize>) {
        if visited[node] {
            return;
        }
        visited[node] = true;
        order.push(node);
        for &(neighbor, _) in &self.adjacency[node] {
            self.depth_first(neighbor, visited, order);
        }
    }

    fn topological(&self) -> Option<Vec<usize>> {
        let mut incoming = vec![0; self.adjacency.len()];
        for &(neighbor, _) in self.adjacency.iter().flatten() {
            incoming[neighbor] += 1;
        }
        let mut ready: BinaryHeap<Reverse<usize>> = incoming
            .iter()
            .enumerate()
            .filter(|&(_, &degree)| degree == 0)
            .map(|(node, _)| Reverse(node))
            .collect();
        let mut order = Vec::new();
        while let Some(Reverse(node)) = ready.pop() {
            order.push(node);
            for &(neighbor, _) in &self.adjacency[node] {
                incoming[neighbor] -= 1;
                if incoming[neighbor] == 0 {
                    ready.push(Reverse(neighbor));
                }
            }
        }
        (order.len() == self.adjacency.len()).then_some(order)
    }

    fn shortest(&self, start: usize) -> Vec<Option<u64>> {
        let mut distances = vec![None; self.adjacency.len()];
        let mut queue = BinaryHeap::from([Reverse((0, start))]);
        distances[start] = Some(0);
        while let Some(Reverse((distance, node))) = queue.pop() {
            if distances[node].is_some_and(|known| distance > known) {
                continue;
            }
            for &(neighbor, weight) in &self.adjacency[node] {
                let candidate = distance + weight;
                if distances[neighbor].is_none_or(|known| candidate < known) {
                    distances[neighbor] = Some(candidate);
                    queue.push(Reverse((candidate, neighbor)));
                }
            }
        }
        distances
    }
}

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl UnionFind {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
            components: count,
        }
    }

    fn find(&mut self, node: usize) -> usize {
        if self.parent[node] != node {
            self.parent[node] = self.find(self.parent[node]);
        }
        self.parent[node]
    }

    fn union(&mut self, left: usize, right: usize) -> bool {
        let (mut left_root, mut right_root) = (self.find(left), self.find(right));
        if left_root == right_root {
            return false;
        }
        if self.size[left_root] < self.size[right_root] {
            std::mem::swap(&mut left_root, &mut right_root);
        }
        self.parent[right_root] = left_root;
        self.size[left_root] += self.size[right_root];
        self.components -= 1;
        true
    }
}

fn graphs() {
    let edges = [
        (0, 1, 4),
        (0, 2, 1),
        (2, 1, 2),
        (1, 3, 1),
        (2, 3, 5),
        (3, 4, 3),
        (1, 4, 7),
        (4, 5, 2),
    ];
    let graph = Graph::from_edges(7, &edges, false);
    let mut order = Vec::new();
    graph.depth_first(0, &mut [false; 7], &mut order);
    println!(
        "{:?} {order:?} {:?} {:?}",
        graph.breadth_first(0),
        graph.shortest(0),
        graph.topological()
    );
    println!(
        "{:?}",
        Graph::from_edges(3, &[(0, 1, 1), (1, 2, 1), (2, 0, 1)], false).topological()
    );
    let undirected = [
        (0, 1, 7),
        (0, 3, 5),
        (1, 2, 8),
        (1, 3, 9),
        (1, 4, 7),
        (2, 4, 5),
        (3, 4, 15),
        (3, 5, 6),
        (4, 5, 8),
        (4, 6, 9),
        (5, 6, 11),
    ];
    let mut sorted = undirected.to_vec();
    sorted.sort_by_key(|&(left, right, weight)| (weight, left, right));
    let mut sets = UnionFind::new(7);
    let chosen: Vec<_> = sorted
        .into_iter()
        .filter(|&(left, right, _)| sets.union(left, right))
        .collect();
    println!(
        "{:?} {} {chosen:?} {}",
        Graph::from_edges(7, &undirected, true).breadth_first(0),
        chosen.iter().map(|edge| edge.2).sum::<u64>(),
        sets.components
    );
}

#[derive(Clone, Debug, PartialEq)]
struct Matrix<T> {
    rows: usize,
    columns: usize,
    values: Vec<T>,
}

impl<T> Matrix<T> {
    fn new(rows: usize, columns: usize, values: Vec<T>) -> Self {
        assert_eq!(rows * columns, values.len(), "matrix shape mismatch");
        Self {
            rows,
            columns,
            values,
        }
    }
}

impl<T: Copy> Matrix<T> {
    fn transpose(&self) -> Self {
        let values = (0..self.columns)
            .flat_map(|column| (0..self.rows).map(move |row| (row, column)))
            .map(|place| self[place])
            .collect();
        Self::new(self.columns, self.rows, values)
    }

    fn map<U, F: FnMut(T) -> U>(&self, mut transform: F) -> Matrix<U> {
        Matrix::new(
            self.rows,
            self.columns,
            self.values.iter().copied().map(&mut transform).collect(),
        )
    }
}

impl<T: Copy + Default + From<u8>> Matrix<T> {
    fn identity(size: usize) -> Self {
        let mut matrix = Self::new(size, size, vec![T::default(); size * size]);
        for index in 0..size {
            matrix[(index, index)] = T::from(1);
        }
        matrix
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;

    fn index(&self, (row, column): (usize, usize)) -> &T {
        assert!(
            row < self.rows && column < self.columns,
            "matrix index out of bounds"
        );
        &self.values[row * self.columns + column]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (row, column): (usize, usize)) -> &mut T {
        assert!(
            row < self.rows && column < self.columns,
            "matrix index out of bounds"
        );
        &mut self.values[row * self.columns + column]
    }
}

impl<T: Copy + Add<Output = T>> Add for Matrix<T> {
    type Output = Self;

    fn add(self, right: Self) -> Self {
        assert_eq!(
            (self.rows, self.columns),
            (right.rows, right.columns),
            "matrix addition shape mismatch"
        );
        let values = self
            .values
            .into_iter()
            .zip(right.values)
            .map(|(left, right)| left + right)
            .collect();
        Self::new(self.rows, self.columns, values)
    }
}

impl<T: Copy + Add<Output = T> + Mul<Output = T> + Default> Mul for Matrix<T> {
    type Output = Self;

    fn mul(self, right: Self) -> Self {
        assert_eq!(
            self.columns, right.rows,
            "matrix multiplication shape mismatch"
        );
        let mut values = Vec::with_capacity(self.rows * right.columns);
        for row in 0..self.rows {
            for column in 0..right.columns {
                values.push((0..self.columns).fold(T::default(), |total, offset| {
                    total + self[(row, offset)] * right[(offset, column)]
                }));
            }
        }
        Self::new(self.rows, right.columns, values)
    }
}

impl<T: fmt::Display> fmt::Display for Matrix<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.rows {
            write!(formatter, "[")?;
            for column in 0..self.columns {
                if column > 0 {
                    write!(formatter, ", ")?;
                }
                write!(formatter, "{}", self[(row, column)])?;
            }
            write!(formatter, "]")?;
            if row + 1 < self.rows {
                writeln!(formatter)?;
            }
        }
        Ok(())
    }
}

fn trace<T: Copy + Add<Output = T> + Default>(matrix: &Matrix<T>) -> T {
    (0..matrix.rows).fold(T::default(), |total, index| total + matrix[(index, index)])
}

fn matrices() {
    let left = Matrix::new(2, 3, vec![1_i64, 2, 3, 4, 5, 6]);
    let product = left.clone() * Matrix::new(3, 2, vec![7_i64, 8, 9, 10, 11, 12]);
    let identity = Matrix::<i64>::identity(2);
    println!(
        "{left}\n{}\n{product}\n{} {}",
        left.transpose(),
        trace(&product),
        product.clone() * identity.clone() == product
    );
    println!("{}", product + identity);
    let floats = Matrix::new(2, 2, vec![1.5_f64, 2.0, -0.5, 4.0])
        * Matrix::new(2, 2, vec![2.0_f64, 0.0, 0.0, 0.5]);
    let mut edited = Matrix::<f64>::identity(3);
    edited[(0, 2)] = 2.5;
    edited[(2, 0)] = -1.25;
    println!(
        "{floats}\n{:.2}\n{}\n{edited}",
        trace(&floats),
        floats.map(f64::round)
    );
}

pub fn main() {
    graphs();
    matrices();
}

pub fn panic_case_shape_mismatch() {
    let _ = Matrix::new(1, 2, vec![1_i64, 2]) * Matrix::new(1, 2, vec![3_i64, 4]);
}
