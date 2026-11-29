// The float functions the runtime runs on Rust's own code compiled to WebAssembly when the build
// has it, at the edges and between them. None of this is an island: the generated code calls the
// runtime's kernels for these. Native Rust calls the host's math library, whose last digit can
// differ from Rust's own, so each result is written to five digits; that the kernels give Rust's
// own bit for bit is what `pixi run test:float` and the runtime's tests check.

fn inputs() -> Vec<f32> {
    let mut values = vec![
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        -0.5,
        2.0,
        10.0,
        -10.0,
        100.0,
        1e-7,
        1e-40,
        1e30,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ];
    values.extend((0..41u8).map(|step| (f32::from(step) - 20.0) / 3.7));
    values
}

/// A float function of one `f32`, named as Rust names it.
type Unary = (&'static str, fn(f32) -> f32);

fn shown<T: std::fmt::LowerExp>(values: impl Iterator<Item = T>) -> String {
    values
        .map(|value| format!("{value:.4e}"))
        .collect::<Vec<String>>()
        .join(" ")
}

pub fn main() {
    let values = inputs();
    let unary: [Unary; 12] = [
        ("acos", f32::acos),
        ("atan", f32::atan),
        ("sinh", f32::sinh),
        ("cosh", f32::cosh),
        ("tanh", f32::tanh),
        ("asinh", f32::asinh),
        ("atanh", f32::atanh),
        ("exp", f32::exp),
        ("exp_m1", f32::exp_m1),
        ("ln_1p", f32::ln_1p),
        ("log2", f32::log2),
        ("log10", f32::log10),
    ];
    for (name, function) in unary {
        println!(
            "{name} {}",
            shown(values.iter().map(|value| function(*value)))
        );
    }
    let pairs: Vec<(f32, f32)> = values
        .iter()
        .step_by(5)
        .flat_map(|value| values.iter().step_by(7).map(|other| (*value, *other)))
        .collect();
    println!(
        "atan2 {}",
        shown(pairs.iter().map(|(value, other)| value.atan2(*other)))
    );
    println!(
        "log {}",
        shown(pairs.iter().map(|(value, other)| value.log(*other)))
    );
    println!(
        "powf {}",
        shown(pairs.iter().map(|(value, other)| value.powf(*other)))
    );
    let wide: Vec<f64> = values
        .iter()
        .map(|value| f64::from(*value) * 1.75)
        .collect();
    println!("exp2 {}", shown(wide.iter().map(|value| value.exp2())));
    println!(
        "mul_add {}",
        shown(
            wide.iter()
                .step_by(3)
                .map(|value| value.mul_add(1.0 / 3.0, -0.1))
        )
    );
    // A function as a value is called the same way.
    let tanh: fn(f32) -> f32 = f32::tanh;
    println!("{}", shown([0.25f32, 3.0].map(tanh).into_iter()));
}
