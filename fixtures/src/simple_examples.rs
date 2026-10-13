pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub struct Person {
    pub name: String,
    pub age: u32,
    pub email: Option<String>,
}

pub enum Color {
    Red,
    Green,
    Blue,
}

pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

impl Person {
    pub fn new(name: String, age: u32) -> Self {
        Person {
            name,
            age,
            email: None,
        }
    }

    pub fn set_email(&mut self, email: String) {
        self.email = Some(email);
    }

    pub fn greet(&self) -> String {
        format!("Hello, my name is {}", self.name)
    }
}

pub fn process_numbers(numbers: Vec<i32>) -> Vec<i32> {
    numbers.iter().filter(|&&x| x > 0).map(|&x| x * 2).collect()
}

pub fn main() {
    println!("add(2, 3) = {:?}", add(2, 3));
    println!("add(-2, 2) = {:?}", add(-2, 2));
    let mut person = Person::new("Alice".to_string(), 30);
    person.set_email("alice@example.com".to_string());
    println!("{}", person.greet());

    let numbers = vec![1, -2, 3, -4, 5];
    let processed = process_numbers(numbers);
    println!("Processed numbers: {:?}", processed);
    println!("process_numbers(empty) = {:?}", process_numbers(Vec::new()));

    for color in [Color::Red, Color::Green, Color::Blue] {
        let label = match color {
            Color::Red => "red",
            Color::Green => "green",
            Color::Blue => "blue",
        };
        println!("color = {:?}", label);
    }
    for message in [
        Message::Quit,
        Message::Move { x: 1, y: 2 },
        Message::Write("hello".to_string()),
    ] {
        let label = match message {
            Message::Quit => "quit".to_string(),
            Message::Move { x, y } => format!("move:{x}:{y}"),
            Message::Write(text) => format!("write:{text}"),
        };
        println!("message = {:?}", label);
    }
}
