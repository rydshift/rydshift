/// `split_first` and `split_last` of a shared slice whose elements' or window's places the program
/// reads: each gives what the written type of `Option<(&T, &[T])>` holds, the place of an element
/// where its reference keeps it and the window of the rest where its reference keeps that.
extension MutSlice {
    /// The place of the first element, and the elements after it as the slice of their values.
    public func splitFirstPlace() -> (MutRef<Subject>, ArraySlice<Subject>)? {
        count > 0 ? (place(0), window(1..<count).shared) : nil
    }

    /// The place of the last element, and the elements before it as the slice of their values.
    public func splitLastPlace() -> (MutRef<Subject>, ArraySlice<Subject>)? {
        count > 0 ? (place(count - 1), window(0..<(count - 1)).shared) : nil
    }

    /// The first element, and the window of the elements after it.
    public func splitFirstValue() -> (Subject, MutSlice<Subject>)? {
        count > 0 ? (self[0], window(1..<count)) : nil
    }

    /// The last element, and the window of the elements before it.
    public func splitLastValue() -> (Subject, MutSlice<Subject>)? {
        count > 0 ? (self[count - 1], window(0..<(count - 1))) : nil
    }
}
