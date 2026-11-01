pub trait Called {
    fn called();
}

pub struct Value;

impl Called for Value {
    #[track_caller]
    fn called() {}
    //~^ ERROR rydshift: a #[track_caller] impl method of a non-track-caller trait method cannot be called through a witness or trait object
}

pub fn through_witness<T: Called>() {
    T::called();
}

pub fn main() {
    through_witness::<Value>();
}
