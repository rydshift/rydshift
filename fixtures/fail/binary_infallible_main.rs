//@ kind: bin
// A program whose `main` can fail with an error that cannot exist still reports it through its
// `Debug`, and the back end has no `Debug` for a type with no values.

fn main() -> Result<(), std::convert::Infallible> {
//~^ ERROR rydshift: formatting this type with `{:?}` is not generated
    Ok(())
}
