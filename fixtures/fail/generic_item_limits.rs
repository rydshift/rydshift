// A bound by a standard trait the runtime has no record of.

pub fn keep<T: std::ops::RangeBounds<usize>>(value: T) -> T {
    //~^ ERROR rydshift: trait `std::ops::RangeBounds` is not supported
    value
}
