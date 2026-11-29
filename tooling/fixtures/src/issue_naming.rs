use std::collections::HashMap;

#[derive(Debug)]
struct Accumulator {
    total: i32,
}

impl Accumulator {
    fn add_value(&mut self, value: i32) {
        self.total += value;
    }

    fn get_total(&self) -> i32 {
        self.total
    }

    fn add_then_get(&mut self, value: i32) -> i32 {
        self.add_value(value);
        self.get_total()
    }
}

fn make(value: i32) -> i32 {
    value + 1
}

fn new(value: i32) -> i32 {
    value * 2
}

fn precedence(c: bool, option: Option<i32>, a: i32, b: bool) {
    println!("if operand = {:?}", (if c { 1 } else { 2 }) + 1);
    println!("unwrap operand = {:?}", option.unwrap_or(0) * 2);
    println!("comparison chain = {:?}", (a == 1) == c);
    let map = HashMap::from([("a", 4)]);
    let total = 3;
    println!(
        "map operand = {:?}",
        total + map.get("a").copied().unwrap_or(0)
    );
    let x = 3i32;
    println!("negative pow = {:?}", -x.pow(2));
    println!("boolean precedence = {:?}", !(c && b) || a > 0);
    let small = 250u8;
    println!("cast arithmetic = {:?}", i32::from(small) + 10);
    println!("cast grouped = {:?}", (a as f64 + 0.5) * 2.0);
}

fn shadowing() -> (i32, i32, i32) {
    let value = 1;
    let value = value + 2;
    {
        let value = value * 3;
        println!("inner shadow = {:?}", value);
    }
    let value = value + 4;
    (value, make(value), new(value))
}

pub fn main() {
    let mut accumulator = Accumulator { total: 0 };
    accumulator.add_value(5);
    println!("method on value = {:?}", accumulator.get_total());
    println!("method through self = {:?}", accumulator.add_then_get(7));

    precedence(true, Some(3), 1, false);
    precedence(false, None, 2, true);

    let _x = 3;
    println!("leading underscore read = {:?}", _x + 1);
    let x_1 = 10;
    let x1 = 20;
    println!("x_1 x1 = {:?}", (x_1, x1));
    let foo_bar = 30;
    println!("foo_bar control = {:?}", foo_bar);
    println!("shadowing = {:?}", shadowing());
    println!("make new = {:?}", (make(4), new(4)));

    let arguments = 1;
    let eval = 2;
    let this = 3;
    let class = 4;
    let function = 5;
    let var = 6;
    let delete = 7;
    let r#typeof = 8;
    let r#yield = 9;
    let r#await = 10;
    println!(
        "reserved locals = {:?}",
        (
            arguments, eval, this, class, function, var, delete, r#typeof, r#yield, r#await
        )
    );
}
