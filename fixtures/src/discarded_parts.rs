#[derive(Debug)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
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
