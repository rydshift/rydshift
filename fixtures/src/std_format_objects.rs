//! Trait objects of every standard formatting trait.

use std::fmt::{Binary, LowerExp, LowerHex, Octal, UpperExp, UpperHex};

fn octal<Value: Octal + ?Sized>(value: &Value) -> String {
    format!("{value:o}")
}

fn lower_hex<Value: LowerHex + ?Sized>(value: &Value) -> String {
    format!("{value:x}")
}

fn upper_hex<Value: UpperHex + ?Sized>(value: &Value) -> String {
    format!("{value:X}")
}

fn binary<Value: Binary + ?Sized>(value: &Value) -> String {
    format!("{value:b}")
}

fn lower_exp<Value: LowerExp + ?Sized>(value: &Value) -> String {
    format!("{value:e}")
}

fn upper_exp<Value: UpperExp + ?Sized>(value: &Value) -> String {
    format!("{value:E}")
}

pub fn main() {
    let octal_object: Box<dyn Octal> = Box::new(10_u8);
    let lower_hex_object: Box<dyn LowerHex> = Box::new(26_u8);
    let upper_hex_object: Box<dyn UpperHex> = Box::new(26_u8);
    let binary_object: Box<dyn Binary> = Box::new(10_u8);
    let lower_exp_object: Box<dyn LowerExp> = Box::new(12.5_f64);
    let upper_exp_object: Box<dyn UpperExp> = Box::new(12.5_f64);
    println!(
        "{} {} {} {}",
        octal(&*octal_object),
        lower_hex(&*lower_hex_object),
        upper_hex(&*upper_hex_object),
        binary(&*binary_object)
    );
    println!(
        "{} {}",
        lower_exp(&*lower_exp_object),
        upper_exp(&*upper_exp_object)
    );
}
