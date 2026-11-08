//! Covers: fixtures::program_structures, fixtures::program_tokenizer.
//! Data structures as programs: a linked list of boxes with iterators over shared, mutable and
//! owned elements behind `IntoIterator` for each; a search tree walked and edited through
//! `&mut Option<Box<_>>` links by nested functions; a family tree of `Rc` children and `Weak`
//! parents; and a tokenizer and recursive-descent parser whose errors implement `Error`.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

#[derive(Default)]
struct List {
    head: Option<Box<Node>>,
    len: usize,
}

impl List {
    fn push(&mut self, value: i32) {
        self.head = Some(Box::new(Node {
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

struct Iter<'a>(Option<&'a Node>);

impl<'a> Iterator for Iter<'a> {
    type Item = &'a i32;

    fn next(&mut self) -> Option<&'a i32> {
        self.0.map(|node| {
            self.0 = node.next.as_deref();
            &node.value
        })
    }
}

struct IterMut<'a>(Option<&'a mut Node>);

impl<'a> Iterator for IterMut<'a> {
    type Item = &'a mut i32;

    fn next(&mut self) -> Option<&'a mut i32> {
        self.0.take().map(|node| {
            self.0 = node.next.as_deref_mut();
            &mut node.value
        })
    }
}

struct IntoIter(List);

impl Iterator for IntoIter {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        self.0.pop()
    }
}

impl<'a> IntoIterator for &'a List {
    type Item = &'a i32;
    type IntoIter = Iter<'a>;

    fn into_iter(self) -> Iter<'a> {
        Iter(self.head.as_deref())
    }
}

impl<'a> IntoIterator for &'a mut List {
    type Item = &'a mut i32;
    type IntoIter = IterMut<'a>;

    fn into_iter(self) -> IterMut<'a> {
        IterMut(self.head.as_deref_mut())
    }
}

impl IntoIterator for List {
    type Item = i32;
    type IntoIter = IntoIter;

    fn into_iter(self) -> IntoIter {
        IntoIter(self)
    }
}

struct TreeNode<T> {
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

type Link<T> = Option<Box<TreeNode<T>>>;

fn insert<T: Ord>(mut link: &mut Link<T>, value: T) -> bool {
    loop {
        match link {
            Some(node) => match value.cmp(&node.value) {
                Ordering::Less => link = &mut node.left,
                Ordering::Greater => link = &mut node.right,
                Ordering::Equal => return false,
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

fn walk<'a, T>(node: Option<&'a TreeNode<T>>, values: &mut Vec<&'a T>) -> usize {
    let Some(node) = node else { return 0 };
    let left = walk(node.left.as_deref(), values);
    values.push(&node.value);
    1 + left.max(walk(node.right.as_deref(), values))
}

fn take_min<T>(link: &mut Link<T>) -> Option<T> {
    if link.as_ref().is_some_and(|node| node.left.is_none()) {
        let mut node = link.take()?;
        *link = node.right.take();
        Some(node.value)
    } else {
        take_min(&mut link.as_mut()?.left)
    }
}

fn remove<T: Ord>(link: &mut Link<T>, value: &T) -> bool {
    let Some(node) = link else { return false };
    match value.cmp(&node.value) {
        Ordering::Less => return remove(&mut node.left, value),
        Ordering::Greater => return remove(&mut node.right, value),
        Ordering::Equal => {}
    }
    let Some(mut removed) = link.take() else {
        return false;
    };
    match (removed.left.take(), removed.right.take()) {
        (None, right) => *link = right,
        (left, None) => *link = left,
        (left, right @ Some(_)) => {
            removed.left = left;
            removed.right = right;
            if let Some(smallest) = take_min(&mut removed.right) {
                removed.value = smallest;
            }
            *link = Some(removed);
        }
    }
    true
}

struct Family {
    name: String,
    parent: Weak<RefCell<Family>>,
    children: Vec<Rc<RefCell<Family>>>,
}

fn family(name: &str) -> Rc<RefCell<Family>> {
    Rc::new(RefCell::new(Family {
        name: name.to_owned(),
        parent: Weak::new(),
        children: Vec::new(),
    }))
}

fn adopt(parent: &Rc<RefCell<Family>>, child: &Rc<RefCell<Family>>) {
    child.borrow_mut().parent = Rc::downgrade(parent);
    parent.borrow_mut().children.push(Rc::clone(child));
}

fn path_to_root(start: &Rc<RefCell<Family>>) -> Vec<String> {
    let mut path = Vec::new();
    let mut current = Some(Rc::clone(start));
    while let Some(node) = current {
        path.push(node.borrow().name.clone());
        current = node.borrow().parent.upgrade();
    }
    path
}

fn structures() {
    let mut list = List::default();
    for value in 1..=5 {
        list.push(value);
    }
    println!(
        "{:?} {}",
        (&list).into_iter().copied().collect::<Vec<_>>(),
        list.len
    );
    for value in &mut list {
        *value *= 10;
    }
    list.reverse();
    println!("{:?}", (&list).into_iter().collect::<Vec<_>>());
    println!("{:?} {}", list.pop(), list.len);
    println!("{:?}", list.into_iter().collect::<Vec<_>>());
    let mut tree = None;
    let inserted = [8, 3, 10, 1, 6, 14, 4, 7, 13, 6].map(|value| insert(&mut tree, value));
    let mut values = Vec::new();
    let height = walk(tree.as_deref(), &mut values);
    println!("{inserted:?} {values:?} {height}");
    for value in [1, 14, 3, 8, 99] {
        let removed = remove(&mut tree, &value);
        let mut values = Vec::new();
        walk(tree.as_deref(), &mut values);
        println!("remove {value} {removed} {values:?}");
    }
    let root = family("root");
    let left = family("left");
    let leaf = family("leaf");
    adopt(&root, &left);
    adopt(&root, &family("right"));
    adopt(&left, &leaf);
    let siblings = left
        .borrow()
        .parent
        .upgrade()
        .map_or(0, |parent| parent.borrow().children.len().saturating_sub(1));
    println!(
        "{:?} {siblings} {} {} {} {}",
        path_to_root(&leaf),
        Rc::strong_count(&root),
        Rc::weak_count(&root),
        Rc::strong_count(&left),
        Rc::weak_count(&left)
    );
    root.borrow_mut().children.remove(0);
    drop(left);
    println!(
        "{} {:?}",
        leaf.borrow().parent.upgrade().is_some(),
        path_to_root(&leaf)
    );
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(i64),
    Name(String),
    Plus,
    Minus,
    Star,
    Slash,
    Open,
    Close,
}

#[derive(Debug, PartialEq)]
enum ParseError {
    Character { character: char, position: usize },
    End,
    Unexpected(Token),
    Trailing(Token),
    DivisionByZero,
    Unknown(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Character {
                character,
                position,
            } => write!(
                formatter,
                "unexpected character '{character}' at {position}"
            ),
            Self::End => write!(formatter, "unexpected end of input"),
            Self::Unexpected(token) => write!(formatter, "unexpected token {token:?}"),
            Self::Trailing(token) => write!(formatter, "trailing token {token:?}"),
            Self::DivisionByZero => write!(formatter, "division by zero"),
            Self::Unknown(name) => write!(formatter, "unknown variable {name}"),
        }
    }
}

impl Error for ParseError {}

fn lex(source: &str) -> Result<Vec<Token>, ParseError> {
    let characters: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut position = 0;
    while let Some(&character) = characters.get(position) {
        let start = position;
        position += 1;
        let token = match character {
            ' ' => continue,
            '0'..='9' => {
                while characters.get(position).is_some_and(char::is_ascii_digit) {
                    position += 1;
                }
                let digits: String = characters[start..position].iter().collect();
                Token::Number(
                    digits
                        .parse()
                        .map_err(|_| ParseError::Unexpected(Token::Name(digits.clone())))?,
                )
            }
            letter if letter.is_alphabetic() => {
                while characters
                    .get(position)
                    .is_some_and(|next| next.is_alphanumeric() || *next == '_')
                {
                    position += 1;
                }
                Token::Name(characters[start..position].iter().collect())
            }
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '(' => Token::Open,
            ')' => Token::Close,
            _ => {
                return Err(ParseError::Character {
                    character,
                    position: start,
                });
            }
        };
        tokens.push(token);
    }
    Ok(tokens)
}

#[derive(Debug)]
enum Expr {
    Number(i64),
    Variable(String),
    Negate(Box<Expr>),
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
}

struct Parser {
    tokens: std::iter::Peekable<std::vec::IntoIter<Token>>,
}

impl Parser {
    fn binary(
        &mut self,
        operators: [Token; 2],
        next: fn(&mut Self) -> Result<Expr, ParseError>,
    ) -> Result<Expr, ParseError> {
        let mut left = next(self)?;
        while let Some(operator) = self.tokens.next_if(|token| operators.contains(token)) {
            left = Expr::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(next(self)?),
            };
        }
        Ok(left)
    }

    fn expression(&mut self) -> Result<Expr, ParseError> {
        self.binary([Token::Plus, Token::Minus], Self::term)
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        self.binary([Token::Star, Token::Slash], Self::unary)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        match self.tokens.next() {
            Some(Token::Minus) => Ok(Expr::Negate(Box::new(self.unary()?))),
            Some(Token::Number(value)) => Ok(Expr::Number(value)),
            Some(Token::Name(name)) => Ok(Expr::Variable(name)),
            Some(Token::Open) => {
                let expression = self.expression()?;
                match self.tokens.next() {
                    Some(Token::Close) => Ok(expression),
                    Some(token) => Err(ParseError::Unexpected(token)),
                    None => Err(ParseError::End),
                }
            }
            Some(token) => Err(ParseError::Unexpected(token)),
            None => Err(ParseError::End),
        }
    }
}

fn evaluate(expression: &Expr, environment: &HashMap<&str, i64>) -> Result<i64, ParseError> {
    match expression {
        Expr::Number(value) => Ok(*value),
        Expr::Variable(name) => environment
            .get(name.as_str())
            .copied()
            .ok_or_else(|| ParseError::Unknown(name.clone())),
        Expr::Negate(inner) => Ok(-evaluate(inner, environment)?),
        Expr::Binary {
            left,
            operator,
            right,
        } => {
            let (left, right) = (evaluate(left, environment)?, evaluate(right, environment)?);
            match operator {
                Token::Plus => Ok(left + right),
                Token::Minus => Ok(left - right),
                Token::Star => Ok(left * right),
                Token::Slash if right == 0 => Err(ParseError::DivisionByZero),
                Token::Slash => Ok(left / right),
                _ => unreachable!("the parser builds only binary operators"),
            }
        }
    }
}

fn calculate(source: &str, environment: &HashMap<&str, i64>) -> Result<i64, ParseError> {
    let mut parser = Parser {
        tokens: lex(source)?.into_iter().peekable(),
    };
    let expression = parser.expression()?;
    if let Some(token) = parser.tokens.next() {
        return Err(ParseError::Trailing(token));
    }
    evaluate(&expression, environment)
}

fn tokenizer() {
    let environment = HashMap::from([("apples", 12), ("boxes", 4), ("tax", 3)]);
    for source in [
        "2 + 3 * 4",
        "(2 + 3) * 4",
        "apples / boxes + tax",
        "-apples + boxes * 5",
        "missing + 1",
        "8 / (3 - 3)",
        "1 +",
        "2 3",
        "1 @ 2",
        "(1 2",
    ] {
        println!(
            "{source:?} => {:?}",
            calculate(source, &environment).map_err(|error| error.to_string())
        );
    }
}

pub fn main() {
    structures();
    tokenizer();
}

pub fn panic_case_parse_error() {
    if let Err(error) = calculate("(1 + 2", &HashMap::new()) {
        panic!("{error}");
    }
}
