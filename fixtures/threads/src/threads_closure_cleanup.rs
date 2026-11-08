//! Closures owned by condition-variable waits are dropped after the call and as it panics.

use std::sync::{Condvar, Mutex};
use std::time::Duration;

struct Capture(&'static str);

impl Drop for Capture {
    fn drop(&mut self) {
        println!("drop closure {}", self.0);
    }
}

pub fn main() {
    let ready = Condvar::new();
    let slot = Mutex::new(3_u8);
    let held = slot.lock().unwrap();
    let capture = Capture("wait_while");
    let held = ready
        .wait_while(held, move |_held| {
            let _ = &capture;
            false
        })
        .unwrap();
    println!("waited {}", *held);
    drop(held);

    let held = slot.lock().unwrap();
    let capture = Capture("wait_timeout_while");
    let (_held, result) = ready
        .wait_timeout_while(held, Duration::ZERO, move |_held| {
            let _ = &capture;
            false
        })
        .unwrap();
    println!("timed out {}", result.timed_out());
}

pub fn panic_case_condvar_wait_while_drops_closure() {
    let ready = Condvar::new();
    let slot = Mutex::new(0_u8);
    let held = slot.lock().unwrap();
    let capture = Capture("wait_while panic");
    let _held = ready.wait_while(held, move |_held| {
        let _ = &capture;
        panic!("wait_while closure panics");
    });
}

pub fn panic_case_condvar_wait_timeout_while_drops_closure() {
    let ready = Condvar::new();
    let slot = Mutex::new(0_u8);
    let held = slot.lock().unwrap();
    let capture = Capture("wait_timeout_while panic");
    let _held = ready.wait_timeout_while(held, Duration::ZERO, move |_held| {
        let _ = &capture;
        panic!("wait_timeout_while closure panics");
    });
}
