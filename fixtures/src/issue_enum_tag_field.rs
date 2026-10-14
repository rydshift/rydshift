//! A field named as the generated code names an enum's variant is a field like any other.

#[derive(Debug, Clone, PartialEq)]
enum Event {
    Click { tag: u32, x: i32 },
    Key { tag: String },
    Plain,
}

fn tagged(event: &Event) -> String {
    match event {
        Event::Click { tag, x } => format!("click {tag} at {x}"),
        Event::Key { tag } => format!("key {tag}"),
        Event::Plain => "plain".to_owned(),
    }
}

pub fn main() {
    let events = vec![
        Event::Click { tag: 7, x: -3 },
        Event::Key {
            tag: "Enter".to_owned(),
        },
        Event::Plain,
    ];
    for event in &events {
        println!("{} {:?}", tagged(event), event);
    }
    let mut changed = events[0].clone();
    if let Event::Click { tag, .. } = &mut changed {
        *tag += 1;
    }
    println!("{:?} {}", changed, changed == events[0]);
}
