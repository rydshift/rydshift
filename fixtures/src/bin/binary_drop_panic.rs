//! A destructor that panics as its scope ends unwinds from there, and the locals declared before
//! it are still dropped on the way out.

struct Guard {
    name: &'static str,
    explode: bool,
}

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
        if self.explode {
            panic!("{} refused to drop", self.name);
        }
    }
}

fn main() {
    let _first = Guard {
        name: "first",
        explode: false,
    };
    let _second = Guard {
        name: "second",
        explode: true,
    };
    let _third = Guard {
        name: "third",
        explode: false,
    };
    println!("end of main");
}
