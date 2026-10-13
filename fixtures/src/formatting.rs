use std::fmt::{self, Display, Formatter, Write};

#[derive(Debug)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

#[derive(Debug)]
pub enum Status {
    Ready,
    Working(i32),
    Failed { code: i32 },
}

pub struct Label(pub String, pub i32);

impl Display for Label {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)?;
        writeln!(formatter, ":{}", self.1)?;
        write!(formatter, "done")
    }
}

pub fn panic_case_formatted_message() {
    let code = 17;
    panic!("formatted panic: code={code}");
}

pub fn main() {
    println!("right = {:?}", format!("{:>5}", 12));
    println!("left = {:?}", format!("{:<5}", 12));
    println!("center = {:?}", format!("{:^7}", 12));
    println!("fill center = {:?}", format!("{:*^9}", "hi"));
    for value in [-12, 0, 12] {
        println!("sign {value} = {:?}", format!("{value:+}"));
    }
    for value in [-12, 0, 12] {
        println!("zero {value} = {:?}", format!("{value:05}"));
    }
    for value in [2.675, 0.125, 1e10] {
        println!("precision {value:?} = {:?}", format!("{value:.2}"));
    }
    println!("width precision = {:?}", format!("{:8.3}", 12.3456));
    println!("lower exp = {:?}", format!("{:e}", 1234.0));
    println!("upper exp = {:?}", format!("{:E}", 1234.0));
    println!("lower hex = {:?}", format!("{:x}", 255));
    println!("upper hex = {:?}", format!("{:X}", 255));
    println!("octal = {:?}", format!("{:o}", 255));
    println!("binary = {:?}", format!("{:b}", 10));
    println!("alternate hex = {:?}", format!("{:#x}", 255));
    println!("alternate binary = {:?}", format!("{:#b}", 10));
    println!("alternate zero = {:?}", format!("{:#010x}", 255));
    println!("named = {:?}", format!("{v}", v = 1));
    let name = "Ada";
    println!("captured = {:?}", format!("hello {name}"));
    println!("positional = {:?}", format!("{0} {1} {0}", "a", "b"));
    println!("width arg = {:?}", format!("{:1$}", 7, 5));
    println!("precision arg = {:?}", format!("{:.*}", 3, 1.23456));
    let width = 6;
    println!("captured width = {:?}", format!("{:width$}", 9));
    println!("escapes = {:?}", format!("{{ {value} }}", value = "value"));
    let person = Person {
        name: "Lin".to_string(),
        age: 30,
    };
    println!("person debug = {:?}", person);
    println!("person pretty = {:#?}", person);
    for status in [
        Status::Ready,
        Status::Working(3),
        Status::Failed { code: 7 },
    ] {
        println!("status = {:?}", status);
    }
    println!("tuple = {:?}", (1, "two", Some(3)));
    println!("vec = {:?}", vec![1, 2, 3]);
    println!("nested option = {:?}", Some(Some(None::<i32>)));
    println!("string debug = {:?}", "quote\" newline\n unicode é");
    println!("chars = {:?} {:?} {:?}", 'a', '\n', '🦀');
    println!("display label = {}", Label("item".to_string(), 4));
    let mut output = String::new();
    write!(&mut output, "{}", Label("written".to_string(), 5)).unwrap();
    println!("write output = {:?}", output);
    print!("print prefix ");
    println!("then line");
    eprintln!("formatting stderr = {}", 1);
}
