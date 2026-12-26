/// `Box::from_raw`: the box whose value the pointer `Box::into_raw` gave points at. The pointer is
/// what `Box::leak` lends, made a raw pointer, so the box is the one its place lies in.
extension Box {
    /// The box of the place `reference` is: the box the place lies in, where it lies in one, and a
    /// box of its value otherwise, which lies where the place does: what wraps an object of a box.
    public static func fromRaw(_ reference: MutRef<Subject>) -> Box<Subject> {
        if let place = reference.placeAddress, place.offset == 0,
            let owner = place.storage as? Box<Subject>
        {
            return owner
        }
        let made = Box(reference.value)
        made.dangling = reference.placeAddress?.address
        return made
    }
}

extension MutSlice {
    /// The boxed slice the pointer this window is was made of: that box, where the window is all
    /// of a boxed slice, and a box of the elements otherwise.
    public var boxedFromRaw: Box<ArraySlice<Subject>> {
        if case .boxed(let boxed) = storage, start == 0, count == boxed.value.count {
            return boxed
        }
        return Box(shared)
    }
}
