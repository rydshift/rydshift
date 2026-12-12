//! Const arguments carried by values into drop glue: distinct instantiations hand their
//! destructor distinct values, including one forwarded through a generic function, one of a value
//! inside another, one its impl lists in another order, and one of an impl's `Self`.

pub struct Buffer<const N: usize> {
    label: &'static str,
}

impl<const N: usize> Drop for Buffer<N> {
    fn drop(&mut self) {
        println!("drop {} of {}", self.label, N);
    }
}

fn make<const N: usize>(label: &'static str) -> Buffer<N> {
    Buffer { label }
}

/// A destructor whose impl lists its constants in another order than the type does.
struct Span<const FROM: u8, const TO: i32>;

impl<const END: i32, const START: u8> Drop for Span<START, END> {
    fn drop(&mut self) {
        println!("drop {START} to {END}");
    }
}

/// A value of a constant inside a type generic over that constant and over what else it holds.
struct Cased<const N: usize, Held> {
    _buffer: Buffer<N>,
    _held: Held,
}

fn nested<const N: usize, const M: usize>() {
    let pair = (make::<N>("first of two"), make::<M>("second of two"));
    drop(Some(pair));
    drop(vec![[make::<M>("in an array")], [make::<M>("beside it")]]);
    drop(Cased::<N, _> {
        _buffer: make("own"),
        _held: (make::<M>("held"), make::<7>("fixed")),
    });
    drop(Span::<1, -2>);
    drop(Box::new((Span::<3, 4>, N)));
}

/// A trait an impl of which names a constant inside its `Self`, called through a bound.
trait Kept {
    fn kept(self) -> &'static str;
}

impl<const N: usize> Kept for (Buffer<N>, u8) {
    fn kept(self) -> &'static str {
        self.0.label
    }
}

impl<const N: usize, Held: FnOnce()> Kept for (Buffer<N>, Held) {
    fn kept(self) -> &'static str {
        (self.1)();
        self.0.label
    }
}

fn keep<Value: Kept>(value: Value, unused: Value) {
    let kept = value.kept();
    println!("kept {kept}");
    drop(unused);
}

fn kept_at<const N: usize>() {
    keep((make::<N>("kept"), 1), (make("unused"), 2));
    let said = || println!("said");
    keep((make::<N>("called"), said), (make("uncalled"), said));
}

pub fn main() {
    let small = make::<3>("small");
    let large = make::<64>("large");
    drop(small);
    drop(large);
    nested::<5, 6>();
    kept_at::<8>();
}
