//! Text read as a float rounds once, to the float it is read as.

pub fn main() {
    // Just past the halfway point between 1 and the next `f32`.
    let past_tie = "1.000000059604644775390625001";
    println!("{past_tie} as f32 = {:?}", past_tie.parse::<f32>());
    println!("{past_tie} as f64 = {:?}", past_tie.parse::<f64>());
    let tie = "1.000000059604644775390625";
    println!("{tie} as f32 = {:?}", tie.parse::<f32>());
    for text in [
        "3.4028236e38",
        "3.4028235e38",
        "1e-46",
        "1.4e-45",
        "-0",
        "inf",
        "-NaN",
        "1_0",
        " 1",
        "+.5",
        "5.",
    ] {
        println!("{text:?} as f32 = {:?}", text.parse::<f32>());
    }
}
