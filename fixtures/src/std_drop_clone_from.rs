//! The default `Clone::clone_from` installs the clone before dropping the old target, including
//! when that destructor unwinds.

struct Loud {
    name: &'static str,
    panics: bool,
}

impl Clone for Loud {
    fn clone(&self) -> Self {
        println!("clone {}", self.name);
        Self {
            name: self.name,
            panics: false,
        }
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panics {
            panic!("drop {} panics", self.name);
        }
    }
}

#[derive(Clone)]
struct Holder(Loud);

pub fn main() {
    let source = Holder(Loud {
        name: "source",
        panics: false,
    });
    let mut target = Holder(Loud {
        name: "old",
        panics: false,
    });
    println!("clone_from");
    target.clone_from(&source);
    println!("clone_from done {}", target.0.name);
}

pub fn panic_case_clone_from_keeps_clone_installed_as_old_unwinds() {
    let source = Holder(Loud {
        name: "source unwind",
        panics: false,
    });
    let mut target = Holder(Loud {
        name: "old panic",
        panics: true,
    });
    println!("clone_from panic");
    target.clone_from(&source);
}
