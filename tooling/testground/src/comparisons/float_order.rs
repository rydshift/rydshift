//! How floats and options of them compare, a NaN among them.

pub(super) fn float_order() {
    let nan = f64::NAN;
    let other_nan = f64::NAN;
    println!(
        "float cmp = {:?} {:?} {:?}",
        1.0f64.partial_cmp(&2.0),
        nan.partial_cmp(&1.0),
        0.0f64.partial_cmp(&-0.0)
    );
    println!("float max = {} {}", nan.max(1.0), 1.0f64.max(nan));
    println!(
        "float lt = {} {} {}",
        nan < 1.0,
        nan >= 1.0,
        nan != other_nan
    );
    let some_nan = Some(nan);
    let no_float: Option<f64> = None;
    println!(
        "option float = {} {} {} {}",
        some_nan < Some(1.0),
        some_nan >= Some(1.0),
        no_float < some_nan,
        some_nan == Some(other_nan)
    );
}
