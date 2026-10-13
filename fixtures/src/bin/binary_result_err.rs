fn main() -> Result<(), &'static str> {
    println!("result: err");
    Err("requested failure")
}
