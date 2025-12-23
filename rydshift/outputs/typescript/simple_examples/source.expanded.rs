pub mod simple_examples {
    #![allow(warnings)]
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
            Person { name, age, email: None }
        }
        pub fn set_email(&mut self, email: String) {
            self.email = Some(email);
        }
        pub fn greet(&self) -> String {
            ::alloc::__export::must_use({
                ::alloc::fmt::format(format_args!("Hello, my name is {0}", self.name))
            })
        }
    }
    pub fn process_numbers(numbers: Vec<i32>) -> Vec<i32> {
        numbers.iter().filter(|&&x| x > 0).map(|&x| x * 2).collect()
    }
    pub fn main() {
        let mut person = Person::new("Alice".to_string(), 30);
        person.set_email("alice@example.com".to_string());
        {
            ::std::io::_print(format_args!("{0}\n", person.greet()));
        };
        let numbers = <[_]>::into_vec(::alloc::boxed::box_new([1, -2, 3, -4, 5]));
        let processed = process_numbers(numbers);
        {
            ::std::io::_print(format_args!("Processed numbers: {0:?}\n", processed));
        };
    }
}
