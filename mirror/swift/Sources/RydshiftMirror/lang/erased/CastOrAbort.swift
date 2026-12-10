/// A cast an erased value's witness says holds. A miss is a broken witness, so it aborts
/// naming the type the value was meant to be.
@inlinable
public func castOrAbort<Source, Target>(_ value: Source, _: Target.Type, _ name: StaticString) -> Target {
    guard let cast = value as? Target else {
        fatalError("rydshift: a value was not \(name)")
    }
    return cast
}
