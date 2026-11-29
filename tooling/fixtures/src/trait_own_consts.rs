// A trait's methods with const parameters of their own: a default that reads its own, an impl's
// method whose array is as long as its own says, called through a bound and generic code that
// hands on its own scalar or structural const parameter, and a trait with its own constant.

trait Scaled {
    fn value(&self) -> u32;

    fn scaled<const N: u32>(&self) -> u32 {
        self.value() * N
    }

    fn padded<const N: usize>(&self) -> [u32; N];
}

struct Plain(u32);

#[derive(PartialEq, Eq, std::marker::ConstParamTy)]
struct Increment {
    amount: u32,
}

struct Increased<const BY: Increment>(u32);

impl<const BY: Increment> Scaled for Increased<BY> {
    fn value(&self) -> u32 {
        self.0 + BY.amount
    }

    fn padded<const N: usize>(&self) -> [u32; N] {
        [self.value(); N]
    }
}

impl Scaled for Plain {
    fn value(&self) -> u32 {
        self.0
    }

    fn padded<const N: usize>(&self) -> [u32; N] {
        [self.0; N]
    }
}

/// Scales by its own `N` before adding, its default overridden.
struct Offset(u32);

impl Scaled for Offset {
    fn value(&self) -> u32 {
        self.0
    }

    fn scaled<const N: u32>(&self) -> u32 {
        self.0 * N + 1
    }

    fn padded<const N: usize>(&self) -> [u32; N] {
        std::array::from_fn(|index| self.0 + u32::try_from(index).unwrap_or(u32::MAX))
    }
}

fn through<S: Scaled>(scaled: &S) -> (u32, [u32; 2]) {
    (scaled.scaled::<3>(), scaled.padded::<2>())
}

fn handed_on<S: Scaled, const N: u32>(scaled: &S) -> u32 {
    scaled.scaled::<N>()
}

fn structural<const BY: Increment>(value: &Increased<BY>) -> u32 {
    value.scaled::<2>()
}

/// A trait generic over a constant whose method has one of its own.
trait Stepped<const STEP: u32> {
    fn start(&self) -> u32;

    fn stepped<const TIMES: u32>(&self) -> u32 {
        self.start() + STEP * TIMES
    }
}

impl Stepped<5> for Plain {
    fn start(&self) -> u32 {
        self.0
    }
}

pub fn main() {
    let plain = Plain(7);
    println!("{} {:?}", plain.scaled::<2>(), plain.padded::<3>());
    println!("{:?} {:?}", through(&plain), through(&Offset(4)));
    println!(
        "{} {}",
        handed_on::<Plain, 6>(&plain),
        handed_on::<Offset, 6>(&Offset(2))
    );
    let taken: fn(&Plain) -> u32 = Plain::scaled::<4>;
    println!("{}", taken(&plain));
    println!("{}", Stepped::<5>::stepped::<3>(&plain));
    let increased = Increased::<{ Increment { amount: 5 } }>(7);
    println!("{} {}", increased.scaled::<2>(), structural(&increased));
}
