//! `Option::get_or_insert` drops the value it does not insert, before returning the existing
//! payload's place, including when that drop panics.

#[derive(Debug)]
struct Noisy {
    name: &'static str,
    panic: bool,
}

impl Noisy {
    fn quiet(name: &'static str) -> Self {
        Self { name, panic: false }
    }

    fn panicking(name: &'static str) -> Self {
        Self { name, panic: true }
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panic {
            panic!("drop {} panics", self.name);
        }
    }
}

impl Default for Noisy {
    fn default() -> Self {
        println!("make default");
        Self::quiet("default value")
    }
}

struct PanickingDefault;

impl Default for PanickingDefault {
    fn default() -> Self {
        panic!("making the default panics");
    }
}

fn unwrap_default<Value: Default, Error>(result: Result<Value, Error>) -> Value {
    result.unwrap_or_default()
}

fn failed(error: Noisy) -> Result<Noisy, Noisy> {
    Err(error)
}

fn succeeded(value: Noisy) -> Result<Noisy, Noisy> {
    Ok(value)
}

pub fn main() {
    let mut replaced = Some(Noisy::quiet("insert old"));
    let inserted = replaced.insert(Noisy::quiet("insert replacement"));
    println!("inserted {}", inserted.name);
    drop(replaced);

    let mut occupied = Some(Noisy::quiet("held"));
    let existing = occupied.get_or_insert(Noisy::quiet("unused"));
    println!("kept {}", existing.name);
    drop(occupied);

    let mut vacant = None;
    let inserted = vacant.get_or_insert(Noisy::quiet("inserted"));
    println!("made {}", inserted.name);
    drop(vacant);

    let failed = Err::<Noisy, Noisy>(Noisy::quiet("result error"));
    let iterator = failed.into_iter();
    println!("result iterator made");
    drop(iterator);

    let succeeded = Ok::<Noisy, Noisy>(Noisy::quiet("result value"));
    let iterator = succeeded.into_iter();
    println!("result value iterator made");
    drop(iterator);

    let iterator = Some(Noisy::quiet("option iterator value")).into_iter();
    println!("option iterator made");
    drop(iterator);

    let failed = Err::<Noisy, Noisy>(Noisy::quiet("unwrap default error"));
    let value = unwrap_default(failed);
    println!("default returned");
    drop(value);
}

pub fn panic_case_insert_old_drop_panics() {
    let mut occupied = Some(Noisy::panicking("insert old panics"));
    let _ = occupied.insert(Noisy::quiet("insert replacement while unwinding"));
}

pub fn panic_case_get_or_insert_drop_panics() {
    let mut occupied = Some(Noisy::quiet("held while unwinding"));
    let _ = occupied.get_or_insert(Noisy::panicking("unused panics"));
}

pub fn panic_case_result_into_iter_error_drop_panics() {
    let failed = Err::<Noisy, Noisy>(Noisy::panicking("result error panics"));
    let _iterator = failed.into_iter();
}

pub fn panic_case_option_into_iter_payload_drop_panics() {
    let iterator = Some(Noisy::panicking("option iterator payload panics")).into_iter();
    drop(iterator);
}

pub fn panic_case_result_unwrap_drops_error() {
    let failed = failed(Noisy::quiet("unwrap error while unwinding"));
    let _ = failed.unwrap();
}

pub fn panic_case_result_expect_drops_error() {
    let failed = failed(Noisy::quiet("expect error while unwinding"));
    let _ = failed.expect("expected a value");
}

pub fn panic_case_result_unwrap_err_drops_value() {
    let succeeded = succeeded(Noisy::quiet("unwrap err value while unwinding"));
    let _ = succeeded.unwrap_err();
}

pub fn panic_case_result_expect_err_drops_value() {
    let succeeded = succeeded(Noisy::quiet("expect err value while unwinding"));
    let _ = succeeded.expect_err("expected an error");
}

pub fn panic_case_unwrap_default_panics_making_value() {
    let failed = Err::<PanickingDefault, Noisy>(Noisy::quiet("error while making default"));
    let _value = unwrap_default(failed);
}

pub fn panic_case_unwrap_default_error_drop_panics() {
    let failed = Err::<Noisy, Noisy>(Noisy::panicking("unwrap default error panics"));
    let _value = unwrap_default(failed);
}
