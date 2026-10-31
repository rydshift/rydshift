/// Rust's unsized coercion of an `Rc` or a `RefCell` to one of a trait object: the same
/// allocation or cell, so it changes no count. The object is made of a `&mut` of the place the
/// value is in, which its vtable reads and writes the value through.
extension Rc {
    /// `Rc<T>` as an `Rc` of the trait object `making` makes of its value: one allocation, whose
    /// counts the two share, so the last of either drops the value.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> Rc<Object> {
        Rc<Object>(allocation: RcAllocation(making(place), counts: allocation.counts))
    }
}

extension RefCell {
    /// `RefCell<T>` as a cell of the trait object `making` makes of its value, whose borrows are
    /// this cell's.
    public func unsized<Object>(_ making: (MutRef<T>) -> Object) -> RefCell<Object> {
        RefCell<Object>(
            making(MutRef(get: { self.value }, set: { (written: T) in self.value = written })), flag: flag)
    }
}
