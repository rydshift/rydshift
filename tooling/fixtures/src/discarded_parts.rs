#[derive(Debug)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct MaybePanics {
    name: &'static str,
    panics: bool,
}

impl MaybePanics {
    fn quiet(name: &'static str) -> Self {
        Self {
            name,
            panics: false,
        }
    }

    fn panicking(name: &'static str) -> Self {
        Self { name, panics: true }
    }
}

impl Drop for MaybePanics {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panics {
            panic!("drop {} panics", self.name);
        }
    }
}

fn held(value: MaybePanics) -> Option<MaybePanics> {
    Some(value)
}

fn empty() -> Option<MaybePanics> {
    None
}

fn failed(error: MaybePanics) -> Result<MaybePanics, MaybePanics> {
    Err(error)
}

fn succeeded(value: MaybePanics) -> Result<MaybePanics, MaybePanics> {
    Ok(value)
}

fn ok(label: &'static str) -> Result<Noisy, Noisy> {
    Ok(Noisy(label))
}

fn err(label: &'static str) -> Result<Noisy, Noisy> {
    Err(Noisy(label))
}

fn some(label: &'static str) -> Option<Noisy> {
    Some(Noisy(label))
}

fn none() -> Option<Noisy> {
    None
}

pub fn main() {
    println!("ok of ok {}", ok("a").ok().is_some());
    println!("ok of err {}", err("b").ok().is_some());
    println!("err of ok {}", ok("c").err().is_some());
    println!("err of err {}", err("d").err().is_some());
    println!("unwrap {}", ok("e").unwrap().0);
    println!("unwrap_err {}", err("f").unwrap_err().0);
    println!("expect {}", ok("g").expect("is ok").0);
    println!("unwrap_or ok {}", ok("h").unwrap_or(Noisy("h-fallback")).0);
    println!(
        "unwrap_or err {}",
        err("i").unwrap_or(Noisy("i-fallback")).0
    );
    println!(
        "or some {:?}",
        some("j").or(some("j-other")).map(|kept| kept.0)
    );
    println!(
        "or none {:?}",
        none().or(some("k-other")).map(|kept| kept.0)
    );
    println!(
        "unwrap_or some {}",
        some("l").unwrap_or(Noisy("l-fallback")).0
    );
    println!("unwrap_or none {}", none().unwrap_or(Noisy("m-fallback")).0);
    println!("ok_or some {}", some("n").ok_or(Noisy("n-error")).is_ok());
    println!("ok_or none {}", none().ok_or(Noisy("o-error")).is_ok());
    let mapped = some("p").map_or(Noisy("p-fallback"), |inner| {
        println!("mapping {}", inner.0);
        inner
    });
    println!("map_or some {}", mapped.0);
    drop(mapped);
    println!(
        "filter kept {}",
        some("q").filter(|inner| inner.0 == "q").is_some()
    );
    println!(
        "filter dropped {}",
        some("r").filter(|inner| inner.0 == "x").is_some()
    );
    println!("zip both {}", some("s").zip(some("s-other")).is_some());
    println!("zip one {}", some("t").zip(none()).is_some());
    println!("xor both {}", some("u").xor(some("u-other")).is_some());
    println!("xor one {}", none().xor(some("v-other")).is_some());
    let chosen = true;
    println!("then_some true {}", chosen.then_some(Noisy("w")).is_some());
    println!(
        "then_some false {}",
        (!chosen).then_some(Noisy("x")).is_some()
    );
    println!("end");
}

pub fn panic_case_option_fallback_drop_panics() {
    let held = held(MaybePanics::quiet("held while fallback unwinds"));
    let _ = held.unwrap_or(MaybePanics::panicking("unused fallback"));
}

pub fn panic_case_bool_then_some_drop_panics() {
    let _ = false.then_some(MaybePanics::panicking("then_some value"));
}

pub fn panic_case_option_filter_drop_panics() {
    let value = held(MaybePanics::panicking("filtered payload"));
    let _ = value.filter(|_| false);
}

pub fn panic_case_option_zip_drop_panics() {
    let value = held(MaybePanics::panicking("unpartnered payload"));
    let _ = value.zip(empty());
}

pub fn panic_case_option_xor_drop_panics() {
    let left = held(MaybePanics::panicking("xor left"));
    let right = held(MaybePanics::quiet("xor right while unwinding"));
    let _ = left.xor(right);
}

pub fn panic_case_option_map_or_fallback_drop_panics() {
    let held = Some(MaybePanics::quiet("mapped input"));
    let _ = held.map_or(MaybePanics::panicking("map fallback"), |input| {
        println!("mapping {}", input.name);
        drop(input);
        MaybePanics::quiet("mapped output while fallback unwinds")
    });
}

pub fn panic_case_result_error_drop_panics() {
    let failed = failed(MaybePanics::panicking("result error"));
    let _ = failed.unwrap_or(MaybePanics::quiet("fallback while error unwinds"));
}

pub fn panic_case_result_ok_drop_panics() {
    let value = failed(MaybePanics::panicking("ok discarded error"));
    let _ = value.ok();
}

pub fn panic_case_result_err_drop_panics() {
    let value = succeeded(MaybePanics::panicking("err discarded value"));
    let _ = value.err();
}
