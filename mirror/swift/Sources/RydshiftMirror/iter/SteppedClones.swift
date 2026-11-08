// `Clone` of an iterator of the program's, or one a bound hands in, that an adapter of the
// standard library holds: its value cloned by its own impl, held as the original holds it.

/// What holds an iterator of the program's for the standard library: a copy of it holds another
/// value of the iterator, stepped and dropped as the original's is.
protocol HoldingIterator<Held>: AnyObject {
    associatedtype Held
    var iterator: Held { get }
    func holdingClone(_ iterator: Held) -> Self
}

extension Stepped: HoldingIterator {
    func holdingClone(_ iterator: Witness.Value) -> Stepped<Witness> {
        Stepped(iterator)
    }
}

extension SteppedOwning: HoldingIterator {
    func holdingClone(_ iterator: Witness.Value) -> SteppedOwning<Witness> {
        SteppedOwning(iterator, dropIterator)
    }
}

extension SteppedBack: HoldingIterator {
    func holdingClone(_ iterator: Witness.Value) -> SteppedBack<Witness> {
        SteppedBack(iterator, dropIterator)
    }
}

extension SteppedExact: HoldingIterator {
    func holdingClone(_ iterator: Witness.Value) -> SteppedExact<Witness> {
        guard let dropIterator else { return SteppedExact(iterator) }
        return SteppedExact(iterator, dropIterator)
    }
}

extension SteppedBackExact: HoldingIterator {
    var iterator: Back.Value { base.iterator }

    func holdingClone(_ iterator: Back.Value) -> SteppedBackExact<Back, Exact> {
        SteppedBackExact(iterator, base.dropIterator)
    }
}

/// `Clone` of an iterator of the program's, or one a bound hands in, that the standard library
/// holds as an `Iter` of its items: its value cloned by `Cloning`, its impl of `Clone`.
public enum SteppedClone<Item, Cloning: CloneWitness>: CloneWitness {
    public typealias Value = Iter<Item>

    public static func clone(_ value: Iter<Item>, at location: Location) throws(Panic) -> Iter<Item> {
        guard let held = value as? any HoldingIterator<Cloning.Value> else {
            fatalError("an iterator of the program's cloned by the impl of another type")
        }
        let cloned = try Cloning.clone(held.iterator, at: location)
        guard let copy = held.holdingClone(cloned) as? Iter<Item> else {
            fatalError("an iterator of the program's held as an iterator of other items")
        }
        return copy.dropsAs(value)
    }
}
