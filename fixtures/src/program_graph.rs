use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Debug, Clone)]
struct Graph {
    adjacency: Vec<Vec<(usize, u64)>>,
}

impl Graph {
    fn from_edges(node_count: usize, edges: &[(usize, usize, u64)]) -> Self {
        let mut adjacency = vec![Vec::new(); node_count];
        for &(from, to, weight) in edges {
            adjacency[from].push((to, weight));
        }
        for neighbors in &mut adjacency {
            neighbors.sort_by_key(|&(node, weight)| (node, weight));
        }
        Self { adjacency }
    }

    fn undirected(node_count: usize, edges: &[(usize, usize, u64)]) -> Self {
        let mut doubled = Vec::new();
        for &(left, right, weight) in edges {
            doubled.push((left, right, weight));
            doubled.push((right, left, weight));
        }
        Self::from_edges(node_count, &doubled)
    }

    fn bfs(&self, start: usize) -> Vec<usize> {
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

    fn dfs(&self, start: usize) -> Vec<usize> {
        fn visit(graph: &Graph, node: usize, visited: &mut [bool], order: &mut Vec<usize>) {
            if visited[node] {
                return;
            }
            visited[node] = true;
            order.push(node);
            for &(neighbor, _) in &graph.adjacency[node] {
                visit(graph, neighbor, visited, order);
            }
        }

        let mut visited = vec![false; self.adjacency.len()];
        let mut order = Vec::new();
        visit(self, start, &mut visited, &mut order);
        order
    }

    fn topological_sort(&self) -> Option<Vec<usize>> {
        let mut incoming = vec![0; self.adjacency.len()];
        for neighbors in &self.adjacency {
            for &(neighbor, _) in neighbors {
                incoming[neighbor] += 1;
            }
        }
        let mut ready = BinaryHeap::new();
        for (node, &degree) in incoming.iter().enumerate() {
            if degree == 0 {
                ready.push(Reverse(node));
            }
        }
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

    fn dijkstra(&self, start: usize) -> Vec<Option<u64>> {
        let mut distances = vec![None; self.adjacency.len()];
        let mut queue: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
        distances[start] = Some(0);
        queue.push(Reverse((0, start)));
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

#[derive(Debug)]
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
        let mut left_root = self.find(left);
        let mut right_root = self.find(right);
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

    fn groups(&mut self) -> Vec<Vec<usize>> {
        let mut groups = vec![Vec::new(); self.parent.len()];
        for node in 0..self.parent.len() {
            let root = self.find(node);
            groups[root].push(node);
        }
        groups.retain(|group| !group.is_empty());
        groups.sort_by_key(|group| group[0]);
        groups
    }
}

fn minimum_spanning_forest(
    node_count: usize,
    edges: &[(usize, usize, u64)],
) -> (u64, Vec<(usize, usize, u64)>) {
    let mut sorted = edges.to_vec();
    sorted.sort_by_key(|&(left, right, weight)| (weight, left, right));
    let mut sets = UnionFind::new(node_count);
    let mut chosen = Vec::new();
    let mut total = 0;
    for (left, right, weight) in sorted {
        if sets.union(left, right) {
            total += weight;
            chosen.push((left, right, weight));
        }
    }
    (total, chosen)
}

pub fn main() {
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
    let graph = Graph::from_edges(7, &edges);
    println!("bfs {:?}", graph.bfs(0));
    println!("dfs {:?}", graph.dfs(0));
    println!("distances {:?}", graph.dijkstra(0));
    println!("topological {:?}", graph.topological_sort());

    let cyclic = Graph::from_edges(3, &[(0, 1, 1), (1, 2, 1), (2, 0, 1)]);
    println!("cycle topological {:?}", cyclic.topological_sort());

    let undirected_edges = [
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
    let undirected = Graph::undirected(7, &undirected_edges);
    println!("undirected bfs {:?}", undirected.bfs(0));
    println!("mst {:?}", minimum_spanning_forest(7, &undirected_edges));

    let mut sets = UnionFind::new(8);
    for &(left, right) in &[(0, 1), (1, 2), (3, 4), (6, 7), (4, 5)] {
        println!("union {left}-{right} {}", sets.union(left, right));
    }
    println!("duplicate union {}", sets.union(0, 2));
    let component_count = sets.components;
    let groups = sets.groups();
    println!("components {component_count} {groups:?}");
}
