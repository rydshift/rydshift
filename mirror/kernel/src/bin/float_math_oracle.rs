//! Rust's own libm over a fixed set of inputs, for the Swift runtime's port to replay
//! (`FloatMath` in `mirror/swift`): one line per case, its width, the function's name as the
//! runtime's `Floating` names it, the bits of each argument and of the result, in hex. The inputs
//! are those `oracle.ts` holds the TypeScript runtime's port to: random bit patterns from a fixed
//! seed, a dense grid and the boundaries, fewer of the random ones.

use std::io::{self, BufWriter, Write};

const RANDOM: usize = 100_000;
const DENSE: i32 = 16_384;
const BOUNDARIES: [f64; 39] = [
    0.0,
    -0.0,
    f64::MIN_POSITIVE * f64::EPSILON,
    -(f64::MIN_POSITIVE * f64::EPSILON),
    f64::MAX,
    -f64::MAX,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    1.0,
    -1.0,
    0.5,
    -0.5,
    1.5,
    -1.5,
    2.0,
    -2.0,
    std::f64::consts::FRAC_PI_4,
    -std::f64::consts::FRAC_PI_4,
    std::f64::consts::FRAC_PI_2,
    -std::f64::consts::FRAC_PI_2,
    std::f64::consts::PI,
    -std::f64::consts::PI,
    1.0 / 18_014_398_509_481_984.0,
    -1.0 / 18_014_398_509_481_984.0,
    1.0 / 536_870_912.0,
    -1.0 / 536_870_912.0,
    1.0 / 268_435_456.0,
    -1.0 / 268_435_456.0,
    1.0 / 134_217_728.0,
    -1.0 / 134_217_728.0,
    1.0 / 16_384.0,
    -1.0 / 16_384.0,
    268_435_456.0,
    -268_435_456.0,
    3.273_390_607_896_142e150,
    -3.273_390_607_896_142e150,
    709.782_712_893_384,
    -745.133_219_101_941_1,
];

/// One function of each width: its name, how many arguments it takes, and the two widths' forms.
struct Function {
    name: &'static str,
    double: Form<f64>,
    single: Form<f32>,
}

enum Form<T> {
    Unary(fn(T) -> T),
    Binary(fn(T, T) -> T),
}

const FUNCTIONS: [Function; 22] = [
    Function {
        name: "powf",
        double: Form::Binary(libm::pow),
        single: Form::Binary(libm::powf),
    },
    Function {
        name: "exp",
        double: Form::Unary(libm::exp),
        single: Form::Unary(libm::expf),
    },
    Function {
        name: "exp2",
        double: Form::Unary(libm::exp2),
        single: Form::Unary(libm::exp2f),
    },
    Function {
        name: "expM1",
        double: Form::Unary(libm::expm1),
        single: Form::Unary(libm::expm1f),
    },
    Function {
        name: "ln",
        double: Form::Unary(libm::log),
        single: Form::Unary(libm::logf),
    },
    Function {
        name: "ln1p",
        double: Form::Unary(libm::log1p),
        single: Form::Unary(libm::log1pf),
    },
    Function {
        name: "log2",
        double: Form::Unary(libm::log2),
        single: Form::Unary(libm::log2f),
    },
    Function {
        name: "log10",
        double: Form::Unary(libm::log10),
        single: Form::Unary(libm::log10f),
    },
    Function {
        name: "cbrt",
        double: Form::Unary(libm::cbrt),
        single: Form::Unary(libm::cbrtf),
    },
    Function {
        name: "hypot",
        double: Form::Binary(libm::hypot),
        single: Form::Binary(libm::hypotf),
    },
    Function {
        name: "sin",
        double: Form::Unary(libm::sin),
        single: Form::Unary(libm::sinf),
    },
    Function {
        name: "cos",
        double: Form::Unary(libm::cos),
        single: Form::Unary(libm::cosf),
    },
    Function {
        name: "tan",
        double: Form::Unary(libm::tan),
        single: Form::Unary(libm::tanf),
    },
    Function {
        name: "asin",
        double: Form::Unary(libm::asin),
        single: Form::Unary(libm::asinf),
    },
    Function {
        name: "acos",
        double: Form::Unary(libm::acos),
        single: Form::Unary(libm::acosf),
    },
    Function {
        name: "atan",
        double: Form::Unary(libm::atan),
        single: Form::Unary(libm::atanf),
    },
    Function {
        name: "atan2",
        double: Form::Binary(libm::atan2),
        single: Form::Binary(libm::atan2f),
    },
    Function {
        name: "sinh",
        double: Form::Unary(libm::sinh),
        single: Form::Unary(libm::sinhf),
    },
    Function {
        name: "cosh",
        double: Form::Unary(libm::cosh),
        single: Form::Unary(libm::coshf),
    },
    Function {
        name: "tanh",
        double: Form::Unary(libm::tanh),
        single: Form::Unary(libm::tanhf),
    },
    Function {
        name: "asinh",
        double: Form::Unary(libm::asinh),
        single: Form::Unary(libm::asinhf),
    },
    Function {
        name: "acosh",
        double: Form::Unary(libm::acosh),
        single: Form::Unary(libm::acoshf),
    },
];

/// `oracle.ts`'s xorshift.
struct Words(u32);

impl Words {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
}

/// The arguments of each case of a function: two of each, of which a unary function reads the
/// first.
fn arguments() -> Vec<(f64, f64)> {
    let mut words = Words(0x9e37_79b9);
    let mut cases = Vec::new();
    for _ in 0..RANDOM {
        let first = f64::from_bits(u64::from(words.next()) | u64::from(words.next()) << 32);
        let second = f64::from_bits(u64::from(words.next()) | u64::from(words.next()) << 32);
        cases.push((first, second));
    }
    for sample in 0..DENSE {
        let first = f64::from(sample - DENSE / 2) / 256.0;
        let second = f64::from((sample * 8191) % DENSE - DENSE / 2) / 256.0;
        cases.push((first, second));
    }
    for (index, first) in BOUNDARIES.iter().enumerate() {
        let partner = (index * 7 + 3) % BOUNDARIES.len();
        cases.push((*first, BOUNDARIES.get(partner).copied().unwrap_or(0.0)));
    }
    cases
}

/// `oracle.ts`'s f32 inputs: random patterns of 32 bits, and the grid and boundaries narrowed.
fn single_arguments() -> Vec<(f32, f32)> {
    let mut words = Words(0x9e37_79b9);
    let mut cases = Vec::new();
    for _ in 0..RANDOM {
        cases.push((f32::from_bits(words.next()), f32::from_bits(words.next())));
    }
    for (first, second) in arguments().into_iter().skip(RANDOM) {
        // A narrowing to the nearest `f32`, which is what each case reads.
        cases.push((first as f32, second as f32));
    }
    cases
}

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    let doubles = arguments();
    let singles = single_arguments();
    for function in &FUNCTIONS {
        for (first, second) in &doubles {
            match function.double {
                Form::Unary(compute) => writeln!(
                    out,
                    "f64 {} {:016x} {:016x}",
                    function.name,
                    first.to_bits(),
                    compute(*first).to_bits()
                )?,
                Form::Binary(compute) => writeln!(
                    out,
                    "f64 {} {:016x} {:016x} {:016x}",
                    function.name,
                    first.to_bits(),
                    second.to_bits(),
                    compute(*first, *second).to_bits()
                )?,
            }
        }
        for (first, second) in &singles {
            match function.single {
                Form::Unary(compute) => writeln!(
                    out,
                    "f32 {} {:08x} {:08x}",
                    function.name,
                    first.to_bits(),
                    compute(*first).to_bits()
                )?,
                Form::Binary(compute) => writeln!(
                    out,
                    "f32 {} {:08x} {:08x} {:08x}",
                    function.name,
                    first.to_bits(),
                    second.to_bits(),
                    compute(*first, *second).to_bits()
                )?,
            }
        }
    }
    out.flush()
}
