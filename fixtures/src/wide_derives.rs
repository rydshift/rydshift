//! The derived `Debug` of more than five fields, which hands each field to the formatter as a
//! `&dyn Debug` in a slice: a struct, a tuple struct, an enum's variants and a generic struct.

use std::fmt;

pub struct Celsius(pub i32);

impl fmt::Debug for Celsius {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}°C", self.0)
    }
}

#[derive(Debug)]
pub struct Reading {
    pub station: String,
    pub hour: u8,
    pub temperature: Celsius,
    pub humidity: f64,
    pub gusts: Vec<u16>,
    pub note: Option<&'static str>,
    pub calibrated: bool,
}

#[derive(Debug)]
pub struct Six(
    pub u8,
    pub i16,
    pub char,
    pub &'static str,
    pub (u8, u8),
    pub [u8; 2],
);

#[derive(Debug)]
pub enum Event {
    Quiet,
    Storm {
        name: String,
        level: u8,
        wind: u16,
        rain: f32,
        cells: Vec<i8>,
        warned: bool,
    },
    Front(u8, u8, u8, u8, u8, Celsius),
}

#[derive(Debug)]
pub struct Wide<T> {
    pub first: T,
    pub second: T,
    pub third: Option<T>,
    pub fourth: Vec<T>,
    pub fifth: (T, u8),
    pub sixth: u8,
}

pub fn main() {
    let reading = Reading {
        station: String::from("north"),
        hour: 7,
        temperature: Celsius(-3),
        humidity: 0.5,
        gusts: vec![12, 30],
        note: Some("icy"),
        calibrated: true,
    };
    println!("{reading:?}");
    println!("{reading:#?}");
    let six = Six(1, -2, 'c', "d", (5, 6), [7, 8]);
    println!("{six:?}");
    println!("{six:#?}");
    for event in [
        Event::Quiet,
        Event::Storm {
            name: String::from("ana"),
            level: 3,
            wind: 90,
            rain: 1.25,
            cells: vec![-1, 2],
            warned: false,
        },
        Event::Front(1, 2, 3, 4, 5, Celsius(18)),
    ] {
        println!("{event:?}");
    }
    let wide = Wide {
        first: Celsius(1),
        second: Celsius(2),
        third: None,
        fourth: vec![Celsius(4)],
        fifth: (Celsius(5), 5),
        sixth: 6,
    };
    println!("{wide:?}");
    println!(
        "{:>8?}",
        Wide {
            first: 1u8,
            second: 2,
            third: Some(3),
            fourth: Vec::new(),
            fifth: (5, 5),
            sixth: 6
        }
    );
}
