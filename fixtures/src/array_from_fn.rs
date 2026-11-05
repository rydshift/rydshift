//! `array::from_fn`: the closure called at each index from zero, in order, at a length the type
//! names and at a const parameter's; a closure that counts its calls, one that owns a value with
//! a destructor, and elements with destructors, dropped in order where a call panics.

/// A value whose destructor says it ran.
struct Loud(usize);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop loud {}", self.0);
    }
}

/// Twice each index, at a length the caller names.
fn doubled<const N: usize>() -> [usize; N] {
    std::array::from_fn(|index| index * 2)
}

pub fn main() {
    let squares: [usize; 5] = std::array::from_fn(|index| index * index);
    println!("{squares:?}");
    let mut calls = 0;
    let counted: [String; 3] = std::array::from_fn(|index| {
        calls += 1;
        format!("{index}:{calls}")
    });
    println!("{counted:?} {calls}");
    println!("{:?} {:?}", doubled::<4>(), doubled::<0>());
    let tag = Loud(9);
    let tagged: [String; 2] = std::array::from_fn(move |index| format!("{}-{index}", tag.0));
    println!("{tagged:?}");
    let louds: [Loud; 3] = std::array::from_fn(Loud);
    println!("made {}", louds.len());
    drop(louds);
    println!("end");
}

pub fn panic_case_drops_what_was_made() {
    let _louds: [Loud; 4] = std::array::from_fn(|index| {
        if index == 2 {
            panic!("the third");
        }
        Loud(index)
    });
}
