//! Clones of vectors whose elements have a destructor and a `Clone` that may panic: a clone that
//! panics drops the clones made before it, in order, and what a repetition was handed.

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Clone for Noisy {
    fn clone(&self) -> Self {
        if self.0 == 0 {
            panic!("no clone of 0");
        }
        println!("clone {}", self.0);
        Noisy(self.0 + 100)
    }
}

fn duplicate<Value: Clone>(value: &Value) -> Value {
    value.clone()
}

pub fn main() {
    let original = vec![Noisy(1), Noisy(2)];
    let copied = original.clone();
    println!("cloned {}", copied.len());
    let generic = duplicate(&original);
    println!("generic {}", generic.len());
    drop(generic);
    drop(copied);
    drop(original);
    let repeated = vec![Noisy(3); 3];
    println!("repeated {}", repeated.len());
    drop(repeated);
    let none: Vec<Noisy> = vec![Noisy(4); 0];
    println!("none {}", none.len());
    let sliced = [Noisy(5)].to_vec();
    println!("sliced {}", sliced.len());
    drop(sliced);
    println!("end");
}

pub fn panic_case_vec_clone() {
    let original = vec![Noisy(1), Noisy(0), Noisy(2)];
    let copied = original.clone();
    println!("cloned {}", copied.len());
}

pub fn panic_case_generic_vec_clone() {
    let original = vec![Noisy(1), Noisy(0), Noisy(2)];
    let _copied = duplicate(&original);
}

pub fn panic_case_repeat() {
    let repeated = vec![Noisy(0); 2];
    println!("repeated {}", repeated.len());
}

pub fn panic_case_step_by_zero() {
    let step = std::hint::black_box(0);
    let stepped = vec![Noisy(1)].into_iter().step_by(step);
    println!("stepped {}", stepped.count());
}
