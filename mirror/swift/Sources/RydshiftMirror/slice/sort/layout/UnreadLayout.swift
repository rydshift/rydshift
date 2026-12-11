/// What a call hands for a requirement of an impl it does not select, a type that does not exist
/// where it is handed: only that impl's members read it, so nothing does.
public enum UnreadLayout: TypeLayoutKind {
    public static var layout: SortLayout { unread() }
    public static var rust: RustLayout { unread() }
    public static var dropFree: Swift.Bool { unread() }
    public static var discriminant: DiscriminantLayout { unread() }
    public static func name() -> Str { unread() }
    public static func id() -> TypeId { unread() }
}

private func unread() -> Never {
    fatalError("rydshift: the layout of a type a call hands only for an impl it does not select was read")
}
