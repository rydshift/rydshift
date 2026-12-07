//! The standard library's `From` that clones what it borrows, each element by its own `Clone` in
//! order: a vector, a boxed slice and a shared slice of a slice or an array, and of a `Cow` of
//! one. And the conversions that move what owns text or elements into a shared pointer, an array
//! into a tuple and back, and a borrow of an option into one of what it holds. Boxed text
//! cloned, alone and as a field a derived `Clone` clones.

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// Text borrowed or boxed, cloned field by field.
#[derive(Clone, PartialEq, Debug)]
enum Held<'a> {
    Borrowed(&'a str),
    Owned(Box<str>),
}

#[derive(Debug)]
struct Noisy(i32);

impl Clone for Noisy {
    fn clone(&self) -> Self {
        println!("clone {}", self.0);
        Noisy(self.0 + 10)
    }
}

fn vectors() {
    let mut array: [i32; 2] = [1, 2];
    let mut copied: Vec<i32> = Vec::from(&array);
    copied.push(4);
    array[0] = 0;
    println!("{array:?} {copied:?} {}", copied.capacity());
    let from_mut_array: Vec<i32> = Vec::from(&mut array);
    println!("{from_mut_array:?} {}", from_mut_array.capacity());
    let source = vec![Noisy(1), Noisy(2)];
    let slice: &[Noisy] = &source;
    let from_slice: Vec<Noisy> = Vec::from(slice);
    println!("{source:?} {from_slice:?} {}", from_slice.capacity());
    let into: Vec<Noisy> = slice.into();
    println!("{into:?}");
    let mut buffer = [5, 6];
    let mut from_mut: Vec<i32> = Vec::from(&mut buffer[..]);
    from_mut.push(7);
    println!("{buffer:?} {from_mut:?}");
    let bytes: Vec<u8> = Vec::from("hi");
    println!("{bytes:?} {}", bytes.capacity());
}

fn cows() {
    let borrowed: Cow<[Noisy]> = Cow::Borrowed(&[Noisy(3)]);
    let owned: Vec<Noisy> = Vec::from(borrowed);
    let kept: Cow<[i32]> = Cow::Owned(Vec::with_capacity(8));
    let from_owned: Vec<i32> = Vec::from(kept);
    println!("{owned:?} {}", from_owned.capacity());
    let boxed: Box<[Noisy]> = Box::from(Cow::Borrowed(&[Noisy(4)][..]));
    let shared: Rc<[i32]> = Rc::from(Cow::Owned(vec![5, 6]));
    let text: Cow<str> = Cow::Borrowed("cow");
    let string: String = String::from(text);
    let boxed_text: Box<str> = Box::from(Cow::Borrowed("boxed cow"));
    println!("{boxed:?} {shared:?} {string} {boxed_text}");
}

fn strings() {
    let text = String::from("abc");
    let mut cloned = String::from(&text);
    cloned.push('d');
    println!("{text} {cloned}");
    let mut owned = String::from("xy");
    let from_mut = String::from(owned.as_mut_str());
    let boxed: Box<str> = Box::from(owned.as_mut_str());
    let from_string: Box<str> = Box::from(String::from("boxed"));
    println!("{from_mut} {boxed} {from_string}");
    let mut cloned_box = from_string.clone();
    cloned_box.make_ascii_uppercase();
    let held = Held::Owned(from_string);
    let copied = held.clone();
    println!(
        "{cloned_box} {copied:?} {} {:?}",
        copied == held,
        Held::Borrowed("lent").clone()
    );
}

fn shared_text() {
    let shared: Rc<str> = Rc::from("shared");
    let atomic: Arc<str> = Arc::from("arc");
    let owned: Rc<str> = Rc::from(String::from("owned"));
    let atomic_owned: Arc<str> = Arc::from(String::from("arc owned"));
    let from_box: Rc<str> = Rc::from(Box::<str>::from("boxed"));
    println!(
        "{shared} {atomic} {owned} {atomic_owned} {from_box} {}",
        shared.len()
    );
}

#[expect(
    clippy::useless_vec,
    reason = "the fixture borrows the slice of a vector"
)]
fn shared_slices() {
    let from_vector: Rc<[i32]> = Rc::from(vec![1, 2]);
    let source = vec![Noisy(3), Noisy(4)];
    let borrowed: Rc<[Noisy]> = Rc::from(&source[..]);
    let from_array: Rc<[i32]> = Rc::from([3, 4]);
    let atomic: Arc<[i32]> = Arc::from([5, 6]);
    let from_box: Rc<[i32]> = Rc::from(Box::<[i32]>::from([7, 8]));
    let boxed: Box<[Noisy]> = Box::from(&source[..]);
    println!("{from_vector:?} {borrowed:?} {from_array:?} {atomic:?} {from_box:?} {boxed:?}");
}

fn shapes() {
    let array: [i32; 3] = <[i32; 3]>::from((1, 2, 3));
    let single: [String; 1] = <[String; 1]>::from((String::from("one"),));
    let tuple: (i32, i32) = <(i32, i32)>::from([7, 8]);
    let texts: (String, String) = [String::from("a"), String::from("b")].into();
    let lone: (u8,) = [9].into();
    println!("{array:?} {single:?} {tuple:?} {texts:?} {lone:?}");
}

fn options() {
    let held = Some(String::from("held"));
    let borrowed: Option<&String> = Option::from(&held);
    println!("{borrowed:?}");
    let mut changed = Some(1);
    let reference: Option<&mut i32> = Option::from(&mut changed);
    if let Some(value) = reference {
        *value += 1;
    }
    let mut vector = Some(vec![1]);
    if let Some(lent) = Option::<&mut Vec<i32>>::from(&mut vector) {
        lent.push(2);
    }
    println!("{changed:?} {vector:?}");
}

pub fn main() {
    vectors();
    cows();
    strings();
    shared_text();
    shared_slices();
    shapes();
    options();
}

/// A clone of a cell mutably borrowed panics where the boxed slice's `clone_from_ref` calls it.
pub fn panic_case_boxed_slice_clone() {
    let cells = [RefCell::new(1), RefCell::new(2)];
    let borrowed = &cells[1];
    let _borrow = borrowed.borrow_mut();
    let _boxed: Box<[RefCell<i32>]> = Box::from(&cells[..]);
}

/// The same of a shared slice, which `from_iter_exact` clones through `Cloned`.
pub fn panic_case_shared_slice_clone() {
    let cells = [RefCell::new(1)];
    let borrowed = &cells[0];
    let _borrow = borrowed.borrow_mut();
    let _shared: Rc<[RefCell<i32>]> = Rc::from(&cells[..]);
}

/// And of a vector, which `to_vec` clones.
pub fn panic_case_vector_clone() {
    let cells = [RefCell::new(1)];
    let borrowed = &cells[0];
    let _borrow = borrowed.borrow_mut();
    let _vector: Vec<RefCell<i32>> = Vec::from(&cells);
}
