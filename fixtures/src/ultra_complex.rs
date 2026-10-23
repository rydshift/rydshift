use std::cell::RefCell;
use std::fmt::{Debug, Display};
use std::rc::Rc;

// ---------- 1. Enums + pattern matching + recursion ----------

#[derive(Clone, Debug)]
enum Expr<T> {
    Number(T),
    Add(Box<Expr<T>>, Box<Expr<T>>),
    Mul(Box<Expr<T>>, Box<Expr<T>>),
    Neg(Box<Expr<T>>),
    Var(String),
}

impl<T> Expr<T>
where
    T: Copy + Default,
{
    fn map<U, F>(self, mut f: F) -> Expr<U>
    where
        F: FnMut(T) -> U,
    {
        self.map_with(&mut f)
    }

    fn map_with<U, F>(self, f: &mut F) -> Expr<U>
    where
        F: FnMut(T) -> U,
    {
        use Expr::*;
        match self {
            Number(n) => Number(f(n)),
            Add(left, right) => Add(Box::new(left.map_with(f)), Box::new(right.map_with(f))),
            Mul(left, right) => Mul(Box::new(left.map_with(f)), Box::new(right.map_with(f))),
            Neg(expression) => Neg(Box::new(expression.map_with(f))),
            Var(name) => Var(name),
        }
    }
}

// ---------- 2. Traits, associated types, blanket impls ----------

trait ToOutput {
    type Output;

    fn to_output(&self) -> Self::Output;
}

impl ToOutput for i32 {
    type Output = String;

    fn to_output(&self) -> Self::Output {
        format!("i32: {self}")
    }
}

impl<T> ToOutput for Vec<T>
where
    T: Display,
{
    type Output = String;

    fn to_output(&self) -> Self::Output {
        self.iter()
            .enumerate()
            .map(|(i, v)| format!("#{i} = {v}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

// GAT-like pattern via associated types on a trait used as a bound
trait Container {
    type Item;

    fn len(&self) -> usize;
    fn get(&self, idx: usize) -> Option<&Self::Item>;
}

impl<T> Container for Vec<T> {
    type Item = T;

    fn len(&self) -> usize {
        Vec::len(self)
    }

    fn get(&self, idx: usize) -> Option<&Self::Item> {
        <[T]>::get(self, idx)
    }
}

fn describe_container<C>(c: &C) -> String
where
    C: Container,
    C::Item: Debug,
{
    let mut s = format!("len = {}", c.len());
    if let Some(first) = c.get(0) {
        s.push_str(&format!(", first = {:?}", first));
    }
    s
}

// ---------- 3. Trait objects + dynamic dispatch ----------

trait Shape: Debug {
    fn area(&self) -> f64;
}

#[derive(Debug)]
struct Circle {
    r: f64,
}

#[derive(Debug)]
struct Rect {
    w: f64,
    h: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// ---------- 4. Closures, captures, mutability ----------

fn closure_weirdness() -> usize {
    let mut counter = 0;
    let mut f = || {
        counter += 1;
        counter
    };

    let a = f();
    let b = f();

    let captured = String::from("move me");
    let g = move || captured.len() + counter;

    a + b + g()
}

// ---------- 5. Interior mutability & shared ownership ----------

#[derive(Clone)]
struct SharedState {
    inner: Rc<RefCell<i32>>,
}

impl SharedState {
    fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(0)),
        }
    }

    fn inc(&self) {
        *self.inner.borrow_mut() += 1;
    }

    fn get(&self) -> i32 {
        *self.inner.borrow()
    }
}

// ---------- 6. RAII / Drop semantics ----------

struct Tracker<'a> {
    label: &'a str,
    log: Rc<RefCell<Vec<String>>>,
}

impl<'a> Drop for Tracker<'a> {
    fn drop(&mut self) {
        self.log
            .borrow_mut()
            .push(format!("Dropping: {}", self.label));
    }
}

fn scoped_drop_example(log: Rc<RefCell<Vec<String>>>) {
    {
        let _t1 = Tracker {
            label: "inner-1",
            log: log.clone(),
        };
        let _t2 = Tracker {
            label: "inner-2",
            log: log.clone(),
        };
        // Dropped at end of this block
    }

    // Another one dropped at end of function
    let _t3 = Tracker {
        label: "outer",
        log,
    };
}

// ---------- 7. Async/await mixing with lifetimes-ish things ----------

async fn async_add(x: i32, y: i32) -> i32 {
    x + y
}

async fn async_chain(xs: Vec<i32>) -> i32 {
    let sum1 = async_add(xs.iter().sum(), 10).await;

    async_add(sum1, xs.len() as i32).await
}

// ---------- 8. Macros generating tricky code ----------

macro_rules! weird_match {
    ($expr:expr) => {{
        let value = $expr;
        match value {
            Some(x) if x > 10 => format!("big: {x}"),
            Some(x @ 1..=10) => format!("small: {x}"),
            Some(_) => "other".to_string(),
            None => "none".to_string(),
        }
    }};
}

macro_rules! make_container_fn {
    ($name:ident, $t:ty) => {
        fn $name(v: Vec<$t>) -> impl Iterator<Item = $t> {
            v.into_iter().filter(|x| x.to_string().len() % 2 == 0)
        }
    };
}

make_container_fn!(even_len_strings, String);
make_container_fn!(even_len_ints, i32);

// ---------- 9. Labelled loops, breaks, continues ----------

fn labelled_loops(xs: &[i32]) -> i32 {
    'outer: for (i, x) in xs.iter().enumerate() {
        let mut y = *x;
        'inner: loop {
            if y == 0 {
                continue 'outer;
            }
            if y == 1 {
                break 'inner;
            }
            y -= 1;
        }
        if i == 2 {
            break 'outer;
        }
    }
    xs.iter().sum()
}

// ---------- 10. Iterator chains + ? + type inference ----------

fn parse_and_sum(xs: &[&str]) -> Result<i32, String> {
    xs.iter()
        .map(|s| s.parse::<i32>().map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()
        .map(|nums| nums.iter().map(|x| x * 2).sum())
}

// Use of `_` in let and turbofish in same function:
fn inference_fun() {
    let v = [1, 2, 3];
    let _: Vec<_> = v.iter().map(|x| x * 2).collect();

    let s = "42";
    let _n = s.parse::<i32>().unwrap();
}

// ---------- main: exercise everything so the compiler has to touch it ----------

pub fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    let mut pinned_future = std::pin::pin!(future);
    loop {
        match pinned_future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => return output,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    }
}

pub fn main() {
    // 1. Expr + map
    let expr: Expr<i32> = Expr::Add(
        Box::new(Expr::Number(1)),
        Box::new(Expr::Mul(
            Box::new(Expr::Number(2)),
            Box::new(Expr::Number(3)),
        )),
    );
    let expr_doubled = expr.clone().map(|x| x * 2);
    println!("expr = {:?}, doubled = {:?}", expr, expr_doubled);
    println!(
        "expr neg = {:?}",
        Expr::Neg(Box::new(Expr::<i32>::Number(2)))
    );
    println!("expr var = {:?}", Expr::<i32>::Var("x".to_string()));

    // 2. Traits, associated types, blanket impls
    let nums = vec![10, 20, 30];
    println!("nums to_output: {}", nums.to_output());
    println!("7.to_output() = {:?}", 7.to_output());
    println!("describe_container(nums): {}", describe_container(&nums));

    // 3. Trait objects
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { r: 2.0 }),
        Box::new(Rect { w: 3.0, h: 4.0 }),
    ];
    println!("total_area = {}", total_area(&shapes));

    // 4. Closures and captures
    println!("closure_weirdness = {}", closure_weirdness());

    // 5. SharedState with interior mutability
    let state = SharedState::new();
    let state2 = state.clone();
    state.inc();
    state2.inc();
    println!("shared state = {}", state.get());

    // 6. Drop / RAII
    let log = Rc::new(RefCell::new(Vec::new()));
    scoped_drop_example(log.clone());
    println!("drop log: {:?}", log.borrow());

    // 7. Async/await
    println!(
        "block_on(async_add(2, 3)) = {:?}",
        block_on(async_add(2, 3))
    );
    println!(
        "block_on(async_chain(...)) = {:?}",
        block_on(async_chain(vec![1, 2, 3, 4]))
    );

    // 8. Macros
    println!("weird_match(Some(5))  = {}", weird_match!(Some(5)));
    println!("weird_match(Some(20)) = {}", weird_match!(Some(20)));
    println!("weird_match(None)     = {}", weird_match!(None));

    let strs = vec!["hi".to_string(), "hello".to_string(), "rust".to_string()];
    let ints = vec![1, 22, 333, 4444];
    println!(
        "even_len_strings: {:?}",
        even_len_strings(strs).collect::<Vec<_>>()
    );
    println!(
        "even_len_ints: {:?}",
        even_len_ints(ints).collect::<Vec<_>>()
    );

    // 9. Labelled loops
    println!("labelled_loops = {}", labelled_loops(&[1, 2, 3, 4]));

    // 10. Iterator chains + ? + inference
    match parse_and_sum(&["1", "2", "3"]) {
        Ok(sum) => println!("parse_and_sum ok = {}", sum),
        Err(e) => println!("parse_and_sum err = {}", e),
    }
    println!("parse_and_sum error = {:?}", parse_and_sum(&["1", "bad"]));

    inference_fun();
}
