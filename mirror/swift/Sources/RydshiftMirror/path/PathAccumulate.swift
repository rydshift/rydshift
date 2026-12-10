/// What `Extend` and `FromIterator` make of operating-system text and paths: each item viewed as
/// its bytes by its `AsRef`, then pushed, as Rust's `push` takes it, and dropped once pushed.

/// How an impl steps what it is handed: a `for` loop, whose `next` is at a site of its own, or a
/// `for_each`, called at one.
enum Stepping {
    case next(Location)
    case forEach(Location)
}

/// Each item of `items`, stepped as `stepping` says, pushed by `push` once `Viewed` views it, then
/// dropped by `Glue`; what is left of `items` drops as a panic unwinds.
func pushedEach<Element, Viewed: AsRefWitness, Glue: DropGlue>(
    _ items: Iter<Element>, _ viewed: Viewed.Type, _ glue: Glue.Type, _ stepping: Stepping,
    _ push: (Vec<UInt8>) throws(Panic) -> Void
) throws(Panic) where Viewed.Value == Element, Viewed.Target == Vec<UInt8>, Glue.Value == Element {
    func pushed(_ item: Element) throws(Panic) {
        try items.guarding(item) { () throws(Panic) in try push(try Viewed.asRef(item)) }
        try Glue.drop(item)
    }
    try items.owning { () throws(Panic) in
        switch stepping {
        case .next(let site):
            while let item = try items.next(at: site) { try pushed(item) }
        case .forEach(let site):
            try items.forEach(pushed, at: site)
        }
    }
    try items.drop()
}

/// Where an `Extend` of an `OsString` steps its `for` loop, which each impl, of buffers, of
/// borrows and of cows, does at a line of its own.
public protocol OsStringExtendSite {
    static var site: Location { get }
}

extension OsStrs {
    public enum Buffers: OsStringExtendSite {
        public static var site: Location { StdLocations.current.iterators.osStringExtendStringsNext }
    }

    public enum Borrows: OsStringExtendSite {
        public static var site: Location { StdLocations.current.iterators.osStringExtendStrsNext }
    }

    public enum Cows: OsStringExtendSite {
        public static var site: Location { StdLocations.current.iterators.osStringExtendCowsNext }
    }
}

extension OsStrs {
    /// `Extend` of an `OsString` by text it views.
    public enum Extend<Item, Viewed: AsRefWitness, Glue: DropGlue, Site: OsStringExtendSite>: ExtendWitness
    where Viewed.Value == Item, Viewed.Target == Vec<UInt8>, Glue.Value == Item {
        public typealias Value = Vec<UInt8>
        public typealias Item = Item

        public static func extend<Iterable, Witness0: IntoIteratorWitness>(
            _ value: MutRef<Vec<UInt8>>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Item {
            let target = value.value
            try pushedEach(
                try madeIterator(iterable, witness0), Viewed.self, Glue.self, .next(Site.site)
            ) { (bytes) throws(Panic) in
                try OsStrs.push(target, bytes)
            }
        }
    }

    /// `FromIterator` of borrowed text: an empty buffer extended.
    public enum FromIteratorViewed<Item, Viewed: AsRefWitness>: FromIteratorWitness
    where Viewed.Value == Item, Viewed.Target == Vec<UInt8> {
        public typealias Value = Vec<UInt8>
        public typealias Item = Item

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Vec<UInt8> where Witness0.Value == Iterable, Witness0.Item == Item
        {
            let target = OsStrs.new()
            try pushedEach(
                try madeIterator(iterable, witness0), Viewed.self, NoGlue<Item>.self,
                .next(StdLocations.current.iterators.osStringFromStrsNext)
            ) { (bytes) throws(Panic) in
                try OsStrs.push(target, bytes)
            }
            return target
        }
    }

    /// `FromIterator<OsString>`: the first buffer, extended by the rest.
    public enum FromIteratorOwned: FromIteratorWitness {
        public typealias Value = Vec<UInt8>
        public typealias Item = Vec<UInt8>

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Vec<UInt8> where Witness0.Value == Iterable, Witness0.Item == Vec<UInt8>
        {
            let items = try madeIterator(iterable, witness0)
            let first = try items.owning { () throws(Panic) -> Vec<UInt8>? in
                guard let first = try items.next(at: StdLocations.current.iterators.osStringFromStringsNext) else { return nil }
                while let item = try items.next(at: StdLocations.current.iterators.osStringExtendStringsNext) { try OsStrs.push(first, item) }
                return first
            }
            try items.drop()
            return first ?? OsStrs.new()
        }
    }

    /// `FromIterator<Cow<OsStr>>`: the first owned, or a copy of the first borrowed, extended.
    public enum FromIteratorCows: FromIteratorWitness {
        public typealias Value = Vec<UInt8>
        public typealias Item = Cow<Vec<UInt8>, Vec<UInt8>>

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Vec<UInt8> where Witness0.Value == Iterable, Witness0.Item == Cow<Vec<UInt8>, Vec<UInt8>>
        {
            let items = try madeIterator(iterable, witness0)
            let first = try items.owning { () throws(Panic) -> Vec<UInt8>? in
                guard let first = try items.next(at: StdLocations.current.iterators.osStringFromCowsNext).map(OsStrs.fromCow) else {
                    return nil
                }
                while let item = try items.next(at: StdLocations.current.iterators.osStringExtendCowsNext) {
                    try OsStrs.pushed(first, CowSide.bytes(item)[...])
                }
                return first
            }
            try items.drop()
            return first ?? OsStrs.new()
        }
    }
}

extension Paths {
    /// `Extend` of a `PathBuf`: each item pushed as a path.
    public enum Extend<Item, Viewed: AsRefWitness, Glue: DropGlue>: ExtendWitness
    where Viewed.Value == Item, Viewed.Target == Vec<UInt8>, Glue.Value == Item {
        public typealias Value = Vec<UInt8>
        public typealias Item = Item

        public static func extend<Iterable, Witness0: IntoIteratorWitness>(
            _ value: MutRef<Vec<UInt8>>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Item {
            let target = value.value
            try pushedEach(
                try madeIterator(iterable, witness0), Viewed.self, Glue.self, .forEach(StdLocations.current.iterators.pathBufExtendForEach)
            ) { (bytes) throws(Panic) in
                try Paths.push(target, bytes)
            }
        }
    }

    /// `FromIterator` of a `PathBuf`: an empty buffer extended.
    public enum FromIterator<Item, Viewed: AsRefWitness, Glue: DropGlue>: FromIteratorWitness
    where Viewed.Value == Item, Viewed.Target == Vec<UInt8>, Glue.Value == Item {
        public typealias Value = Vec<UInt8>
        public typealias Item = Item

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> Vec<UInt8> where Witness0.Value == Iterable, Witness0.Item == Item
        {
            let target = OsStrs.new()
            try pushedEach(
                try madeIterator(iterable, witness0), Viewed.self, Glue.self, .forEach(StdLocations.current.iterators.pathBufExtendForEach)
            ) { (bytes) throws(Panic) in
                try Paths.push(target, bytes)
            }
            return target
        }
    }
}
