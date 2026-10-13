// If you rely on **"loosening restraints"** (Type Erasure), the hardest things to transpile are not the complex generic types (which compile away), but the **runtime behaviors implied by the type system.**

// Here are 5 levels of "Brutal," specifically designed to break a transpiler that simply maps Rust syntax to JavaScript syntax.

// -----

// ### Level 1: The "Operator Overload" Trap

// Rust allows operator overloading. JavaScript does not support it for custom objects.

// If your transpiler blindly turns `a + b` into `a + b` in JS, this code will fail catastrophically.

use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Vector2 {
    x: i32,
    y: i32,
}

impl Add for Vector2 {
    type Output = Vector2;

    fn add(self, other: Vector2) -> Vector2 {
        Vector2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn level_1() {
    let v1 = Vector2 { x: 1, y: 2 };
    let v2 = Vector2 { x: 3, y: 4 };

    // THE KILLER LINE
    let v3 = v1 + v2;

    println!("{:?}", v3);
}

// **Why it breaks:**

//   * **Rust:** Calls `Vector2::add(v1, v2)`. Result: `Vector2 { x: 4, y: 6 }`.
//   * **Your JS (likely):** `let v3 = v1 + v2;`
//   * **JS Runtime:** `[object Object][object Object]` (String concatenation) or `NaN`.

// -----

// ### Level 2: The "Deref" Coercion

// Rust automatically follows pointers to find methods (`Deref` trait). JavaScript requires explicit traversal.

use std::ops::Deref;

struct SmartBox<T> {
    value: T,
}

impl<T> Deref for SmartBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

struct User {
    name: String,
}

impl User {
    fn say_hello(&self) {
        println!("Hello {}", self.name);
    }
}

fn level_2() {
    let my_box = SmartBox {
        value: User {
            name: "Rust".to_string(),
        },
    };

    // THE KILLER LINE
    // 'my_box' does not have a method 'say_hello'.
    // Rust implicitly calls deref() to find it on 'value'.
    my_box.say_hello();
}

// **Why it breaks:**

//   * **Rust:** Sees `my_box` has no `say_hello`, checks `Deref`, finds it on `User`.
//   * **Your JS (likely):** `my_box.say_hello();`
//   * **JS Runtime:** `Uncaught TypeError: my_box.say_hello is not a function`.

// -----

// ### Level 3: The "Interior Mutability" Lie

// You said strict -\> less strict is easy. Here is where less strict is **dangerous.**

// `RefCell` enforces borrowing rules at *runtime*. If you erase the `RefCell` wrapper and just treat the value as a plain JS object, you lose the safety check.

use std::cell::RefCell;

pub fn panic_case_refcell_double_borrow() {
    let data = RefCell::new(5);

    let mut mut_ref_1 = data.borrow_mut();

    // THE KILLER LINE
    // In Rust, this PANICS at runtime to prevent data races.
    // In a "loose" transpiler, this will silently succeed.
    let mut mut_ref_2 = data.borrow_mut();

    *mut_ref_1 += 1;
    *mut_ref_2 += 1;
}

// **Why it breaks:**

//   * **Rust:** Panics: `already borrowed: BorrowMutError`. This prevents logic bugs.
//   * **Your JS (likely):** `let mut_ref_1 = data; let mut_ref_2 = data;`
//   * **JS Runtime:** It runs fine. Both variables modify the same object. You have successfully introduced a logic bug that the original Rust code explicitly forbids.

// -----

// ### Level 4: The RAII Deadlock (The Drop Trait)

// This is the hardest one. Rust code relies on `Drop` running **exactly** when scope ends to manage state (like mutexes).

use std::sync::Mutex;

static GLOBAL_LOCK: Mutex<i32> = Mutex::new(0);

fn dangerous_function() {
    let _guard = GLOBAL_LOCK.lock().unwrap();
    // Do something critical...

    // End of function: '_guard' is dropped, lock is released.
}

fn level_4() {
    dangerous_function(); // Should lock and then UNLOCK.

    // THE KILLER LINE
    // If '_guard' wasn't deterministically dropped above,
    // this line will hang forever (Deadlock).
    let _guard2 = GLOBAL_LOCK.lock().unwrap();
}

// **Why it breaks:**

//   * **Rust:** `_guard` dies at the closing brace `}`. `Mutex::unlock` is called.
//   * **Your JS:** `_guard` goes out of scope. The Garbage Collector marks it for deletion *eventually*.
//   * **JS Runtime:** The lock remains "held" (flag set to true) because the unlock logic never ran. The second call sees the lock is taken and waits forever (or crashes if you didn't implement blocking).

// -----

// ### Level 5: The "Shadowing" variable swap

// Rust allows you to redeclare variables with the same name (shadowing), even with different types. JS `let` does not allow redeclaration in the same scope.

fn level_5() {
    let x = "5"; // x is a string slice
    let x = x.parse::<i32>().unwrap(); // x is now an i32
    let x = x + 5; // x is still i32

    println!("{}", x); // Prints 10
}

pub fn main() {
    level_1();
    level_2();
    level_4();
    level_5();
    println!("GLOBAL_LOCK value = {:?}", *GLOBAL_LOCK.lock().unwrap());
}

// **Why it breaks:**

//   * **Rust:** Valid. It creates new stack slots for every `let x`.
//   * **Your JS (likely):**
//     ```javascript
//     let x = "5";
//     let x = parseInt(x); // SyntaxError: Identifier 'x' has already been declared
//     let x = x + 5;
//     ```
//   * **Alternative failure:** If you strip the `let` keywords (`x = parseInt(x)`), you might accidentally change the type of a variable that is captured by a closure elsewhere, causing side effects Rust prevents.

// ### How to test your transpiler

// If your transpiler can handle **Level 1** and **Level 5**, it's a fun toy.
// If it can handle **Level 2**, it's genuinely useful.
// If it can handle **Level 4**, you are a wizard.
