use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct ListNode {
    value: i32,
    next: Option<Box<ListNode>>,
}

#[derive(Debug, Default)]
struct List {
    head: Option<Box<ListNode>>,
    len: usize,
}

impl List {
    fn push(&mut self, value: i32) {
        self.head = Some(Box::new(ListNode {
            value,
            next: self.head.take(),
        }));
        self.len += 1;
    }

    fn pop(&mut self) -> Option<i32> {
        self.head.take().map(|mut node| {
            self.head = node.next.take();
            self.len -= 1;
            node.value
        })
    }

    fn reverse(&mut self) {
        let mut current = self.head.take();
        let mut reversed = None;
        while let Some(mut node) = current {
            current = node.next.take();
            node.next = reversed;
            reversed = Some(node);
        }
        self.head = reversed;
    }
}

struct ListIter<'a> {
    next: Option<&'a ListNode>,
}

impl<'a> Iterator for ListIter<'a> {
    type Item = &'a i32;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.value
        })
    }
}

struct ListIterMut<'a> {
    next: Option<&'a mut ListNode>,
}

impl<'a> Iterator for ListIterMut<'a> {
    type Item = &'a mut i32;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.take().map(|node| {
            self.next = node.next.as_deref_mut();
            &mut node.value
        })
    }
}

struct ListIntoIter(List);

impl Iterator for ListIntoIter {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop()
    }
}

impl<'a> IntoIterator for &'a List {
    type Item = &'a i32;
    type IntoIter = ListIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        ListIter {
            next: self.head.as_deref(),
        }
    }
}

impl<'a> IntoIterator for &'a mut List {
    type Item = &'a mut i32;
    type IntoIter = ListIterMut<'a>;

    fn into_iter(self) -> Self::IntoIter {
        ListIterMut {
            next: self.head.as_deref_mut(),
        }
    }
}

impl IntoIterator for List {
    type Item = i32;
    type IntoIter = ListIntoIter;

    fn into_iter(self) -> Self::IntoIter {
        ListIntoIter(self)
    }
}

#[derive(Debug)]
struct TreeNode<T> {
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

#[derive(Debug, Default)]
struct SearchTree<T> {
    root: Option<Box<TreeNode<T>>>,
}

impl<T: Ord> SearchTree<T> {
    fn insert(&mut self, value: T) -> bool {
        let mut link = &mut self.root;
        loop {
            match link {
                Some(node) => match value.cmp(&node.value) {
                    std::cmp::Ordering::Less => link = &mut node.left,
                    std::cmp::Ordering::Greater => link = &mut node.right,
                    std::cmp::Ordering::Equal => return false,
                },
                None => {
                    *link = Some(Box::new(TreeNode {
                        value,
                        left: None,
                        right: None,
                    }));
                    return true;
                }
            }
        }
    }

    fn contains(&self, value: &T) -> bool {
        let mut link = self.root.as_deref();
        while let Some(node) = link {
            if value < &node.value {
                link = node.left.as_deref();
            } else if value > &node.value {
                link = node.right.as_deref();
            } else {
                return true;
            }
        }
        false
    }

    fn values(&self) -> Vec<&T> {
        fn walk<'a, T>(node: Option<&'a TreeNode<T>>, values: &mut Vec<&'a T>) {
            if let Some(node) = node {
                walk(node.left.as_deref(), values);
                values.push(&node.value);
                walk(node.right.as_deref(), values);
            }
        }
        let mut values = Vec::new();
        walk(self.root.as_deref(), &mut values);
        values
    }

    fn height(&self) -> usize {
        fn height<T>(node: Option<&TreeNode<T>>) -> usize {
            node.map_or(0, |node| {
                1 + height(node.left.as_deref()).max(height(node.right.as_deref()))
            })
        }
        height(self.root.as_deref())
    }

    fn min(&self) -> Option<&T> {
        let mut node = self.root.as_deref()?;
        while let Some(left) = node.left.as_deref() {
            node = left;
        }
        Some(&node.value)
    }

    fn max(&self) -> Option<&T> {
        let mut node = self.root.as_deref()?;
        while let Some(right) = node.right.as_deref() {
            node = right;
        }
        Some(&node.value)
    }

    fn remove(&mut self, value: &T) -> bool {
        fn take_min<T>(link: &mut Option<Box<TreeNode<T>>>) -> T {
            if link.as_ref().is_some_and(|node| node.left.is_none()) {
                let mut node = link.take().expect("minimum node exists");
                *link = node.right.take();
                node.value
            } else {
                take_min(&mut link.as_mut().expect("subtree exists").left)
            }
        }

        fn remove_node<T: Ord>(link: &mut Option<Box<TreeNode<T>>>, value: &T) -> bool {
            let Some(node) = link else { return false };
            if value < &node.value {
                return remove_node(&mut node.left, value);
            }
            if value > &node.value {
                return remove_node(&mut node.right, value);
            }
            let mut removed = link.take().expect("matched node exists");
            match (removed.left.take(), removed.right.take()) {
                (None, right) => *link = right,
                (left, None) => *link = left,
                (left, right @ Some(_)) => {
                    removed.left = left;
                    removed.right = right;
                    removed.value = take_min(&mut removed.right);
                    *link = Some(removed);
                }
            }
            true
        }
        remove_node(&mut self.root, value)
    }
}

#[derive(Debug)]
struct FamilyNode {
    name: String,
    parent: Weak<RefCell<FamilyNode>>,
    children: Vec<Rc<RefCell<FamilyNode>>>,
}

fn family_node(name: &str) -> Rc<RefCell<FamilyNode>> {
    Rc::new(RefCell::new(FamilyNode {
        name: name.to_owned(),
        parent: Weak::new(),
        children: Vec::new(),
    }))
}

fn add_child(parent: &Rc<RefCell<FamilyNode>>, child: Rc<RefCell<FamilyNode>>) {
    child.borrow_mut().parent = Rc::downgrade(parent);
    parent.borrow_mut().children.push(child);
}

fn path_to_root(start: &Rc<RefCell<FamilyNode>>) -> Vec<String> {
    let mut path = Vec::new();
    let mut current = Some(Rc::clone(start));
    while let Some(node) = current {
        path.push(node.borrow().name.clone());
        current = node.borrow().parent.upgrade();
    }
    path
}

fn sibling_count(node: &Rc<RefCell<FamilyNode>>) -> usize {
    node.borrow()
        .parent
        .upgrade()
        .map_or(0, |parent| parent.borrow().children.len().saturating_sub(1))
}

pub fn main() {
    let mut list = List::default();
    for value in 1..=5 {
        list.push(value);
    }
    println!(
        "list {:?} len {}",
        (&list).into_iter().copied().collect::<Vec<_>>(),
        list.len
    );
    for value in &mut list {
        *value *= 10;
    }
    list.reverse();
    println!(
        "reversed {:?}",
        (&list).into_iter().copied().collect::<Vec<_>>()
    );
    println!("pop {:?} remaining {}", list.pop(), list.len);
    println!("owned {:?}", list.into_iter().collect::<Vec<_>>());

    let mut tree = SearchTree::default();
    for value in [8, 3, 10, 1, 6, 14, 4, 7, 13] {
        println!("insert {value} {}", tree.insert(value));
    }
    println!("duplicate {}", tree.insert(6));
    println!("tree {:?}", tree.values());
    println!("contains {} {}", tree.contains(&7), tree.contains(&9));
    println!(
        "bounds {:?} {:?} height {}",
        tree.min(),
        tree.max(),
        tree.height()
    );
    for value in [1, 14, 3, 8] {
        println!("remove {value} {} {:?}", tree.remove(&value), tree.values());
    }

    let root = family_node("root");
    let left = family_node("left");
    let right = family_node("right");
    let leaf = family_node("leaf");
    add_child(&root, Rc::clone(&left));
    add_child(&root, Rc::clone(&right));
    add_child(&left, Rc::clone(&leaf));
    println!(
        "path {:?} siblings {}",
        path_to_root(&leaf),
        sibling_count(&left)
    );
    println!(
        "counts root {} {}",
        Rc::strong_count(&root),
        Rc::weak_count(&root)
    );
    println!(
        "counts left {} {}",
        Rc::strong_count(&left),
        Rc::weak_count(&left)
    );
    root.borrow_mut().children.remove(0);
    drop(left);
    println!(
        "detached parent {} path {:?}",
        leaf.borrow().parent.upgrade().is_some(),
        path_to_root(&leaf)
    );
}
