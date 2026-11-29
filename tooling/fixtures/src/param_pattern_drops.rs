//! Parameters, loop items and closure parameters that are patterns binding values with a
//! destructor: each parameter's bindings are dropped before what its pattern leaves of it, and
//! the parameters in the reverse of their order.

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn spread(first: Loud, (bound, _): (Loud, Loud), last: Loud) {
    println!("body {} {} {}", first.0, bound.0, last.0);
}

fn both((left, right): (Loud, Loud)) {
    println!("body {} {}", left.0, right.0);
}

fn kept((value, _): (Loud, u32)) -> Loud {
    value
}

pub fn main() {
    spread(Loud("first"), (Loud("bound"), Loud("rest")), Loud("last"));
    both((Loud("left"), Loud("right")));
    let value = kept((Loud("kept"), 7));
    println!("returned {}", value.0);
    drop(value);
    for (left, _) in [(Loud("l1"), Loud("r1")), (Loud("l2"), Loud("r2"))] {
        println!("item {}", left.0);
    }
    for (index, item) in vec![Loud("a"), Loud("b")].into_iter().enumerate() {
        if index == 1 {
            break;
        }
        println!("item {index} {}", item.0);
    }
    let closure = |(taken, _): (Loud, Loud)| println!("closure {}", taken.0);
    closure((Loud("p"), Loud("q")));
    println!("end");
}
