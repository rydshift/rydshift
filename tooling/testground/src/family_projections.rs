//! Covers: fixtures::associated_families.
//! A trait whose associated type is generic over a type of its own, as nom's `Mode` is: generic
//! code holds and drops values of the family at a type it names, calls a method of the trait that
//! makes one at a type parameter of the method's own, and reaches impls written in another module;
//! and a provided method whose signature names an associated type, called through a bound on an
//! impl that fixes that type; and a trait whose associated type is bound by `Mode`, as nom's
//! `OutputMode` is, whose impl fixes it at a parameter of its own, with a value of the family that
//! type makes held and dropped in generic code.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Mode {
    type Output<T>;

    fn bind<T, F: FnOnce() -> T>(make: F) -> Self::Output<T>;

    fn describe<T>(output: &Self::Output<T>) -> &'static str;
}

mod modes {
    use super::Mode;

    /// Makes what it is asked for.
    pub struct Emit;

    /// Makes nothing, and never calls what would make it.
    pub struct Check;

    impl Mode for Emit {
        type Output<T> = T;

        fn bind<T, F: FnOnce() -> T>(make: F) -> T {
            make()
        }

        fn describe<T>(_output: &T) -> &'static str {
            "emitted"
        }
    }

    impl Mode for Check {
        type Output<T> = ();

        fn bind<T, F: FnOnce() -> T>(_make: F) {}

        fn describe<T>(_output: &()) -> &'static str {
            "checked"
        }
    }
}

/// Holds a value of the family across a drop of its own.
fn hold<M: Mode>(name: &'static str) -> M::Output<Noisy> {
    let made = M::bind(|| Noisy(name));
    println!("holding {}", M::describe(&made));
    let dropped = M::bind(|| Noisy("dropped at once"));
    println!("made {}", M::describe(&dropped));
    made
}

/// Maps one value of the family to another, at a parameter of its own.
fn relabel<M: Mode, T>(value: T, label: impl FnOnce(T) -> Noisy) -> M::Output<Noisy> {
    M::bind(move || label(value))
}

trait Measured {
    type Unit: std::fmt::Display;

    fn unit(&self) -> Self::Unit;

    fn measure(&self, count: u32) -> (u32, Self::Unit) {
        (count, self.unit())
    }
}

struct Ruler;

impl Measured for Ruler {
    type Unit = &'static str;

    fn unit(&self) -> &'static str {
        "cm"
    }
}

fn measured<M: Measured>(measured: &M) -> String {
    let (count, unit) = measured.measure(3);
    format!("{count} {unit}")
}

trait OutputMode {
    type Output: Mode;
}

/// What nom's `OutputM` is: a mode of its output, and of nothing else.
struct OutputM<M: Mode>(std::marker::PhantomData<M>);

impl<M: Mode> OutputMode for OutputM<M> {
    type Output = M;
}

/// Makes and drops a value of the family its mode's output makes.
fn through<OM: OutputMode>(name: &'static str) -> &'static str {
    let made = <OM::Output as Mode>::bind(|| Noisy(name));
    <OM::Output as Mode>::describe(&made)
}

pub fn main() {
    println!("{}", through::<OutputM<modes::Emit>>("through emitted"));
    println!("{}", through::<OutputM<modes::Check>>("through checked"));
    let emitted = hold::<modes::Emit>("emitted value");
    println!("kept {}", emitted.0);
    hold::<modes::Check>("checked value");
    let relabeled = relabel::<modes::Emit, u8>(7, |value| {
        println!("relabel {value}");
        Noisy("relabeled")
    });
    relabel::<modes::Check, u8>(8, |_| Noisy("never made"));
    drop(relabeled);
    println!("{}", measured(&Ruler));
    drop(emitted);
}
