// What an impl's own `try_collect` is handed where generic code calls it: the witnesses its
// requirement holds, read at the types the impl's concrete item gives them. Rust's types make
// those the same types as the requirement's, which Swift cannot relate without generic associated
// types, so each bridge reads only values again, by `unsafeBitCast` between identical types.

/// `FromIterator<AsA>` of `Bridged.Value`: what `Bridged` makes of the same items.
public enum FromIteratorAs<Bridged: FromIteratorWitness, AsA>: FromIteratorWitness {
    public typealias Value = Bridged.Value
    public typealias Item = AsA

    public static func fromIter<Iterator, Witness0: IntoIteratorWitness>(_ iterable: Iterator, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Bridged.Value where Witness0.Value == Iterator, Witness0.Item == AsA
    {
        let items: Iter<AsA> = SteppedOwning<Witness0.IntoIterBound0>(
            try Witness0.intoIter(iterable),
            { (dropped: Witness0.IntoIter) throws(Panic) in try Witness0._dropIntoIter(dropped) })
        let same = unsafeDowncast(items, to: Iter<Bridged.Item>.self)
        return try Bridged.fromIter(same, Iterable<IteratingAs<Bridged.Item, Iter<Bridged.Item>>>.self, at: location)
    }
}

/// `Try` of `AsValue`, whose residual is `AsResidual`: `Bridged`'s of the same values.
public enum TryAs<Bridged: TryWitness, AsValue, AsResidual>: TryWitness {
    public typealias Value = AsValue
    public typealias Output = Bridged.Output
    public typealias Residual = AsResidual

    public static func fromOutput(_ output: Bridged.Output) throws(Panic) -> AsValue {
        unsafeBitCast(try Bridged.fromOutput(output), to: AsValue.self)
    }

    public static func branch(_ value: AsValue) throws(Panic) -> RustResult<Bridged.Output, AsResidual> {
        let branched = try Bridged.branch(unsafeBitCast(value, to: Bridged.Value.self))
        return unsafeBitCast(branched, to: RustResult<Bridged.Output, AsResidual>.self)
    }

    public static func fromResidual(_ residual: AsResidual) throws(Panic) -> AsValue {
        let made = try Bridged.fromResidual(unsafeBitCast(residual, to: Bridged.Residual.self))
        return unsafeBitCast(made, to: AsValue.self)
    }

    public static func fromResidual(_ residual: AsResidual, at location: Location) throws(Panic) -> AsValue {
        let made = try Bridged.fromResidual(unsafeBitCast(residual, to: Bridged.Residual.self), at: location)
        return unsafeBitCast(made, to: AsValue.self)
    }
}

/// `Residual<Bridged.Output>` of `AsValue`, whose family goes on as `AsTryType`: `Bridged`'s of
/// the same values.
public enum ResidualAs<Bridged: ResidualWitness, AsValue, AsTryType>: ResidualWitness {
    public typealias Value = AsValue
    public typealias Output = Bridged.Output
    public typealias TryType = AsTryType
    public typealias TryTypeBound0 = TryAs<Bridged.TryTypeBound0, AsTryType, AsValue>
}
