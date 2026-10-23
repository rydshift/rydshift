//! How enums are written: `fieldless = "object"` for the module, by its table, and
//! `tag = "kind"` for one enum, by its attribute. Rust sees neither: each enum behaves as it
//! does anywhere, matched, built, copied, compared, cast, formatted and dropped.

use std::mem;

/// Written with an object of its values beside its type.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Color {
    Red = 3,
    Green,
    Blue = 10,
}

impl Color {
    fn next(self) -> Color {
        match self {
            Color::Red => Color::Green,
            Color::Green => Color::Blue,
            Color::Blue => Color::Red,
        }
    }
}

/// Says when it is dropped.
#[derive(Debug, PartialEq)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

/// A value of it carries its variant under `kind`, which one variant's own field is named too.
#[cfg_attr(rydshift, rydshift::translate(tag = "kind"))]
#[derive(Debug, PartialEq)]
enum Event {
    Click { x: i32, y: i32 },
    Key(char),
    Named { kind: u8, label: Loud },
    Idle,
}

fn describe(event: &Event) -> String {
    match event {
        Event::Click { x, y } if x == y => format!("diagonal click at {x}"),
        Event::Click { x, y } => format!("click at {x},{y}"),
        Event::Key(key) => format!("key {key}"),
        Event::Named { kind, label } => format!("{kind} {}", label.0),
        Event::Idle => "idle".to_owned(),
    }
}

pub fn main() {
    let color = Color::Red;
    println!(
        "{:?} {:?} {}",
        color,
        color.next().next(),
        color == Color::Red
    );
    println!(
        "{} {} {}",
        Color::Red as u8,
        Color::Green as u8,
        Color::Blue as i32
    );
    let maybe: Option<Color> = Some(Color::Blue);
    println!(
        "{maybe:?} {}",
        mem::discriminant(&color) == mem::discriminant(&Color::Red)
    );
    let events = vec![
        Event::Click { x: 2, y: 2 },
        Event::Click { x: 1, y: 5 },
        Event::Key('q'),
        Event::Named {
            kind: 7,
            label: Loud("label"),
        },
        Event::Idle,
    ];
    for event in &events {
        println!("{}", describe(event));
    }
    println!("{:?}", events.get(3));
    println!("{}", events[0] == Event::Click { x: 2, y: 2 });
    drop(events);
    println!("done");
}
