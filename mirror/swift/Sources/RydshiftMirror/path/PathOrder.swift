/// How paths and what they are made of compare and hash: a component by its variant then what it
/// holds, components as `compare_components` compares them, and a path hashed as Rust hashes its
/// components' bytes.
enum PathOrder {
    static func ordering(_ left: Swift.Int, _ right: Swift.Int) -> Ordering {
        left < right ? .Less : left > right ? .Greater : .Equal
    }

    /// `Prefix`'s derived `Ord`: its variant, then what it holds, in order.
    static func compare(_ left: PathPrefix, _ right: PathPrefix) -> Ordering {
        switch (left, right) {
        case (.VerbatimDisk(let ours), .VerbatimDisk(let theirs)), (.Disk(let ours), .Disk(let theirs)):
            return ordering(Swift.Int(ours), Swift.Int(theirs))
        case (.Verbatim(let ours), .Verbatim(let theirs)), (.DeviceNS(let ours), .DeviceNS(let theirs)):
            return OsStrs.compare(ours.elements, theirs.elements)
        case (.VerbatimUNC(let ours, let share), .VerbatimUNC(let theirs, let other)),
            (.UNC(let ours, let share), .UNC(let theirs, let other)):
            let first = OsStrs.compare(ours.elements, theirs.elements)
            return first == .Equal ? OsStrs.compare(share.elements, other.elements) : first
        default:
            return ordering(left.variant, right.variant)
        }
    }

    /// `Component`'s derived `Ord`; a prefix component compares by what it was parsed as.
    static func compare(_ left: PathComponent, _ right: PathComponent) -> Ordering {
        switch (left, right) {
        case (.Normal(let ours), .Normal(let theirs)): OsStrs.compare(ours.elements, theirs.elements)
        case (.Prefix(let ours), .Prefix(let theirs)): compare(ours.parsed, theirs.parsed)
        default: ordering(left.variant, right.variant)
        }
    }

    /// `PartialEq for Components`: the bytes left alike where both ends allow it, else each from
    /// the back.
    static func equal(_ left: PathComponents, _ right: PathComponents) -> Swift.Bool {
        if left.end - left.start == right.end - right.start && left.front == right.front
            && left.back == .body && right.back == .body
            && left.path[left.start..<left.end].elementsEqual(right.path[right.start..<right.end])
        {
            return true
        }
        let ours = left.copied()
        let theirs = right.copied()
        while true {
            let mine = ours.stepBack()
            let other = theirs.stepBack()
            guard let mine, let other else { return mine == nil && other == nil }
            if compare(mine, other) != .Equal { return false }
        }
    }

    /// `compare_components`: the bytes alike up to the separator before they differ, then each
    /// component.
    static func compare(_ left: PathComponents, _ right: PathComponents) -> Ordering {
        let ours = left.copied()
        let theirs = right.copied()
        if ours.front == theirs.front {
            let length = ours.end - ours.start
            let otherLength = theirs.end - theirs.start
            let shared = Swift.min(length, otherLength)
            var difference = shared
            for index in 0..<shared where ours.path[ours.start + index] != theirs.path[theirs.start + index] {
                difference = index
                break
            }
            if difference == shared && length == otherLength { return .Equal }
            if let separator = (0..<difference).last(where: { value in ours.path[ours.start + value] == PathComponents.separator }) {
                ours.start += separator + 1
                ours.front = .body
                theirs.start += separator + 1
                theirs.front = .body
            }
        }
        while true {
            let mine = ours.step()
            let other = theirs.step()
            guard let mine else { return other == nil ? .Equal : .Less }
            guard let other else { return .Greater }
            let order = compare(mine, other)
            if order != .Equal { return order }
        }
    }

    /// `Hash for Path`: each component's bytes as they stand, `.` after a separator skipped, then
    /// a count of their lengths, so `a/b` and `ab` differ.
    static func hash<State, Hashing: HasherWitness>(_ bytes: [UInt8], _ state: MutRef<State>, _ hashing: Hashing.Type)
        throws(Panic) where Hashing.Value == State
    {
        var start = 0
        var bits: Swift.UInt = 0
        func counted(_ length: Swift.Int) {
            let added = bits &+ Swift.UInt(length)
            bits = (added >> 2) | (added << (Swift.UInt.bitWidth - 2))
        }
        for index in bytes.indices where bytes[index] == PathComponents.separator {
            if index > start {
                counted(index - start)
                try Hashing.write(state, bytes[start..<index])
            }
            start = index + 1
            let rest = bytes.count - start
            if rest > 0 && bytes[start] == PathComponents.dot && (rest == 1 || bytes[start + 1] == PathComponents.separator) {
                start += 1
            }
        }
        if start < bytes.count {
            counted(bytes.count - start)
            try Hashing.write(state, bytes[start...])
        }
        try Hashing.writeUsize(state, bits)
    }

    /// `[u8]`'s `Hash`: a length prefix, then the bytes in one write.
    static func hashBytes<State, Hashing: HasherWitness>(_ bytes: [UInt8], _ state: MutRef<State>, _ hashing: Hashing.Type)
        throws(Panic) where Hashing.Value == State
    {
        try Hashing.writeLengthPrefix(state, Swift.UInt(bytes.count))
        try Hashing.write(state, bytes[...])
    }
}
