/// `StrSearcher`: text, searched as Rust's searches it. An empty needle matches between every two
/// `char`s and at either end; a needle of one byte is found by that byte; any longer one by the
/// two-way search, whose state its `Debug` writes.

/// What a step of the two-way search gives: a match, where a step that rejects returns early what
/// it passed over, or neither where it found nothing.
enum TwoWayStep {
    case match(Swift.Int, Swift.Int)
    case reject(Swift.Int, Swift.Int)
    case none
}

/// `TwoWaySearcher`, as Rust's computes a critical factorization of the needle and steps it.
struct TwoWaySearcher {
    var critPos: Swift.Int
    var critPosBack: Swift.Int
    var period: Swift.Int
    var byteset: UInt64
    var position: Swift.Int
    var end: Swift.Int
    /// How much of the needle a short period knows matches, or `usize::MAX` for a long period.
    var memory: Swift.UInt
    var memoryBack: Swift.UInt

    init(_ needle: [UInt8], _ end: Swift.Int) {
        let (critFalse, periodFalse) = TwoWaySearcher.maximalSuffix(needle, false)
        let (critTrue, periodTrue) = TwoWaySearcher.maximalSuffix(needle, true)
        let (critPos, period) = critFalse > critTrue ? (critFalse, periodFalse) : (critTrue, periodTrue)
        guard period + critPos <= needle.count else {
            fatalError("rydshift: a critical factorization past the needle's end")
        }
        self.critPos = critPos
        position = 0
        self.end = end
        if needle[..<critPos] == needle[period..<(period + critPos)] {
            let back = Swift.max(
                TwoWaySearcher.reverseMaximalSuffix(needle, period, false),
                TwoWaySearcher.reverseMaximalSuffix(needle, period, true))
            critPosBack = needle.count - back
            self.period = period
            byteset = TwoWaySearcher.bytesetCreate(needle[..<period])
            memory = 0
            memoryBack = Swift.UInt(needle.count)
        } else {
            critPosBack = critPos
            self.period = Swift.max(critPos, needle.count - critPos) + 1
            byteset = TwoWaySearcher.bytesetCreate(needle[...])
            memory = Swift.UInt.max
            memoryBack = Swift.UInt.max
        }
    }

    static func bytesetCreate(_ bytes: ArraySlice<UInt8>) -> UInt64 {
        bytes.reduce(0) { (set: UInt64, byte: UInt8) in (1 << UInt64(byte & 0x3F)) | set }
    }

    func bytesetContains(_ byte: UInt8) -> Swift.Bool {
        (byteset >> UInt64(byte & 0x3F)) & 1 != 0
    }

    /// The next match from the front; with `earlyReject`, what it passed over once it passed any.
    mutating func next(
        _ hay: (Swift.Int) -> UInt8, _ length: Swift.Int, _ needle: [UInt8], _ longPeriod: Swift.Bool,
        _ earlyReject: Swift.Bool
    ) -> TwoWayStep {
        let oldPosition = position
        let needleLast = needle.count - 1
        search: while true {
            guard position + needleLast < length else {
                position = length
                return earlyReject ? .reject(oldPosition, position) : .none
            }
            if earlyReject && oldPosition != position { return .reject(oldPosition, position) }
            if !bytesetContains(hay(position + needleLast)) {
                position += needle.count
                if !longPeriod { memory = 0 }
                continue search
            }
            let start = longPeriod ? critPos : Swift.max(critPos, Swift.Int(memory))
            for index in stride(from: start, to: needle.count, by: 1) where needle[index] != hay(position + index) {
                position += index - critPos + 1
                if !longPeriod { memory = 0 }
                continue search
            }
            let low = longPeriod ? 0 : Swift.Int(memory)
            for index in stride(from: critPos - 1, through: low, by: -1) where needle[index] != hay(position + index) {
                position += period
                if !longPeriod { memory = Swift.UInt(needle.count - period) }
                continue search
            }
            let matchPosition = position
            position += needle.count
            if !longPeriod { memory = 0 }
            return .match(matchPosition, matchPosition + needle.count)
        }
    }

    /// The next match from the back; with `earlyReject`, what it passed over once it passed any.
    mutating func nextBack(
        _ hay: (Swift.Int) -> UInt8, _ needle: [UInt8], _ longPeriod: Swift.Bool, _ earlyReject: Swift.Bool
    ) -> TwoWayStep {
        let oldEnd = end
        search: while true {
            guard end >= needle.count else {
                end = 0
                return earlyReject ? .reject(0, oldEnd) : .none
            }
            if earlyReject && oldEnd != end { return .reject(end, oldEnd) }
            if !bytesetContains(hay(end - needle.count)) {
                end -= needle.count
                if !longPeriod { memoryBack = Swift.UInt(needle.count) }
                continue search
            }
            let crit = longPeriod ? critPosBack : Swift.min(critPosBack, Swift.Int(memoryBack))
            for index in stride(from: crit - 1, through: 0, by: -1) where needle[index] != hay(end - needle.count + index) {
                end -= critPosBack - index
                if !longPeriod { memoryBack = Swift.UInt(needle.count) }
                continue search
            }
            let needleEnd = longPeriod ? needle.count : Swift.Int(memoryBack)
            for index in stride(from: critPosBack, to: needleEnd, by: 1) where needle[index] != hay(end - needle.count + index) {
                end -= period
                if !longPeriod { memoryBack = Swift.UInt(period) }
                continue search
            }
            let matchPosition = end - needle.count
            end -= needle.count
            if !longPeriod { memoryBack = Swift.UInt(needle.count) }
            return .match(matchPosition, matchPosition + needle.count)
        }
    }

    static func maximalSuffix(_ bytes: [UInt8], _ orderGreater: Swift.Bool) -> (Swift.Int, Swift.Int) {
        var left = 0
        var right = 1
        var offset = 0
        var period = 1
        while right + offset < bytes.count {
            let candidate = bytes[right + offset]
            let held = bytes[left + offset]
            if (candidate < held && !orderGreater) || (candidate > held && orderGreater) {
                right += offset + 1
                offset = 0
                period = right - left
            } else if candidate == held {
                if offset + 1 == period {
                    right += offset + 1
                    offset = 0
                } else {
                    offset += 1
                }
            } else {
                left = right
                right += 1
                offset = 0
                period = 1
            }
        }
        return (left, period)
    }

    static func reverseMaximalSuffix(_ bytes: [UInt8], _ knownPeriod: Swift.Int, _ orderGreater: Swift.Bool) -> Swift.Int {
        var left = 0
        var right = 1
        var offset = 0
        var period = 1
        let count = bytes.count
        while right + offset < count {
            let candidate = bytes[count - (1 + right + offset)]
            let held = bytes[count - (1 + left + offset)]
            if (candidate < held && !orderGreater) || (candidate > held && orderGreater) {
                right += offset + 1
                offset = 0
                period = right - left
            } else if candidate == held {
                if offset + 1 == period {
                    right += offset + 1
                    offset = 0
                } else {
                    offset += 1
                }
            } else {
                left = right
                right += 1
                offset = 0
                period = 1
            }
            if period == knownPeriod { break }
        }
        return left
    }
}

final class StrSearcher: Searcher {
    /// `StrSearcherImpl`.
    enum Searching {
        case empty(position: Swift.Int, end: Swift.Int, matchForward: Swift.Bool, matchBackward: Swift.Bool, finished: Swift.Bool)
        case byte(UInt8, position: Swift.Int, end: Swift.Int)
        case twoWay(TwoWaySearcher)
    }

    let haystack: Str
    let needle: [UInt8]
    var searching: Searching

    init(_ haystack: Str, _ needle: Str) {
        self.haystack = haystack
        self.needle = Swift.Array(needle.bytes)
        let length = haystack.bytes.count
        if needle.bytes.isEmpty {
            searching = .empty(position: 0, end: length, matchForward: true, matchBackward: true, finished: false)
        } else if needle.bytes.count == 1, let byte = needle.bytes.first {
            searching = .byte(byte, position: 0, end: length)
        } else {
            searching = .twoWay(TwoWaySearcher(self.needle, length))
        }
    }

    /// A clone's: where `original` is.
    init(as original: StrSearcher) {
        haystack = original.haystack
        needle = original.needle
        searching = original.searching
    }

    func clone() throws(Panic) -> any Searcher { StrSearcher(as: self) }
    func dropPattern() throws(Panic) {}

    var length: Swift.Int { haystack.bytes.count }
    func hay(_ offset: Swift.Int) -> UInt8 { haystack.bytes[haystack.bytes.startIndex + offset] }

    func ceilBoundary(_ offset: Swift.Int) -> Swift.Int {
        var bound = offset
        while bound < length && !haystack.isCharBoundary(Swift.UInt(bound)) { bound += 1 }
        return bound
    }

    func floorBoundary(_ offset: Swift.Int) -> Swift.Int {
        var bound = offset
        while bound > 0 && !haystack.isCharBoundary(Swift.UInt(bound)) { bound -= 1 }
        return bound
    }

    /// The width of the `char` that starts at `offset`.
    func width(at offset: Swift.Int) -> Swift.Int { Chars.width(hay(offset)) }

    func next() throws(Panic) -> SearchStep {
        switch searching {
        case .empty(let position, let end, let matchForward, let matchBackward, let finished):
            if finished { return .done }
            if matchForward {
                searching = .empty(position: position, end: end, matchForward: false, matchBackward: matchBackward, finished: false)
                return .match(position, position)
            }
            guard position < length else {
                searching = .empty(position: position, end: end, matchForward: true, matchBackward: matchBackward, finished: true)
                return .done
            }
            let moved = position + width(at: position)
            searching = .empty(position: moved, end: end, matchForward: true, matchBackward: matchBackward, finished: false)
            return .reject(position, moved)
        case .byte(let byte, let position, let end):
            if position >= length { return .done }
            if hay(position) == byte {
                searching = .byte(byte, position: position + 1, end: end)
                return .match(position, position + 1)
            }
            let moved = ceilBoundary(position + 1)
            searching = .byte(byte, position: moved, end: end)
            return .reject(position, moved)
        case .twoWay(var searcher):
            if searcher.position == length { return .done }
            let long = searcher.memory == Swift.UInt.max
            let step = searcher.next(hay, length, needle, long, true)
            let result: SearchStep
            switch step {
            case .reject(let start, let stop):
                let bound = ceilBoundary(stop)
                searcher.position = Swift.max(bound, searcher.position)
                result = .reject(start, bound)
            case .match(let start, let stop): result = .match(start, stop)
            case .none: result = .done
            }
            searching = .twoWay(searcher)
            return result
        }
    }

    func nextMatch() throws(Panic) -> (Swift.Int, Swift.Int)? {
        switch searching {
        case .empty:
            while true {
                switch try next() {
                case .match(let start, let stop): return (start, stop)
                case .done: return nil
                case .reject: continue
                }
            }
        case .byte(let byte, let position, let end):
            guard position < length else { return nil }
            guard let found = (position..<length).first(where: { (offset: Swift.Int) in hay(offset) == byte }) else {
                searching = .byte(byte, position: length, end: end)
                return nil
            }
            searching = .byte(byte, position: found + 1, end: end)
            return (found, found + 1)
        case .twoWay(var searcher):
            let long = searcher.memory == Swift.UInt.max
            let step = searcher.next(hay, length, needle, long, false)
            searching = .twoWay(searcher)
            if case .match(let start, let stop) = step { return (start, stop) }
            return nil
        }
    }

    func nextBack() throws(Panic) -> SearchStep {
        switch searching {
        case .empty(let position, let end, let matchForward, let matchBackward, let finished):
            if finished { return .done }
            if matchBackward {
                searching = .empty(position: position, end: end, matchForward: matchForward, matchBackward: false, finished: false)
                return .match(end, end)
            }
            guard end > 0 else {
                searching = .empty(position: position, end: end, matchForward: matchForward, matchBackward: true, finished: true)
                return .done
            }
            let moved = floorBoundary(end - 1)
            searching = .empty(position: position, end: moved, matchForward: matchForward, matchBackward: true, finished: false)
            return .reject(moved, end)
        case .byte(let byte, let position, let end):
            if end == 0 { return .done }
            if hay(end - 1) == byte {
                searching = .byte(byte, position: position, end: end - 1)
                return .match(end - 1, end)
            }
            let moved = floorBoundary(end - 1)
            searching = .byte(byte, position: position, end: moved)
            return .reject(moved, end)
        case .twoWay(var searcher):
            if searcher.end == 0 { return .done }
            let long = searcher.memory == Swift.UInt.max
            let step = searcher.nextBack(hay, needle, long, true)
            let result: SearchStep
            switch step {
            case .reject(let start, let stop):
                let bound = floorBoundary(start)
                searcher.end = Swift.min(bound, searcher.end)
                result = .reject(bound, stop)
            case .match(let start, let stop): result = .match(start, stop)
            case .none: result = .done
            }
            searching = .twoWay(searcher)
            return result
        }
    }

    func nextMatchBack() throws(Panic) -> (Swift.Int, Swift.Int)? {
        switch searching {
        case .empty:
            while true {
                switch try nextBack() {
                case .match(let start, let stop): return (start, stop)
                case .done: return nil
                case .reject: continue
                }
            }
        case .byte(let byte, let position, let end):
            if end == 0 { return nil }
            guard let found = (0..<end).last(where: { (offset: Swift.Int) in hay(offset) == byte }) else {
                searching = .byte(byte, position: position, end: 0)
                return nil
            }
            searching = .byte(byte, position: position, end: found)
            return (found, found + 1)
        case .twoWay(var searcher):
            let long = searcher.memory == Swift.UInt.max
            let step = searcher.nextBack(hay, needle, long, false)
            searching = .twoWay(searcher)
            if case .match(let start, let stop) = step { return (start, stop) }
            return nil
        }
    }

    func debug(_ formatter: Formatter) throws(Panic) -> FmtResult {
        let usize = { (value: Swift.Int) in debugValue(Swift.UInt(value), Integer<Swift.UInt>.Debug.self) }
        let flag = { (value: Swift.Bool) in debugValue(value, Boolean.Debug.self) }
        let searcherField: DynDebug
        switch searching {
        case .empty(let position, let end, let matchForward, let matchBackward, let finished):
            searcherField = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                let tuple = try DebugTuple(inner, Str("Empty"))
                try tuple.field(DynDebug { (held: Formatter) throws(Panic) -> FmtResult in
                    try Formatter.debugStruct(
                        held, Str("EmptyNeedle"),
                        [
                            (Str("position"), usize(position)), (Str("end"), usize(end)),
                            (Str("is_match_fw"), flag(matchForward)), (Str("is_match_bw"), flag(matchBackward)),
                            (Str("is_finished"), flag(finished)),
                        ])
                })
                return try tuple.finish()
            }
        case .byte(let byte, let position, let end):
            searcherField = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                let tuple = try DebugTuple(inner, Str("Byte"))
                try tuple.field(DynDebug { (held: Formatter) throws(Panic) -> FmtResult in
                    try Formatter.debugStruct(
                        held, Str("ByteNeedle"),
                        [
                            (Str("b"), debugValue(byte, Integer<UInt8>.Debug.self)),
                            (Str("position"), usize(position)), (Str("end"), usize(end)),
                        ])
                })
                return try tuple.finish()
            }
        case .twoWay(let searcher):
            searcherField = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                let tuple = try DebugTuple(inner, Str("TwoWay"))
                try tuple.field(DynDebug { (held: Formatter) throws(Panic) -> FmtResult in
                    try Formatter.debugStruct(
                        held, Str("TwoWaySearcher"),
                        [
                            (Str("crit_pos"), usize(searcher.critPos)),
                            (Str("crit_pos_back"), usize(searcher.critPosBack)),
                            (Str("period"), usize(searcher.period)),
                            (Str("byteset"), debugValue(searcher.byteset, Integer<UInt64>.Debug.self)),
                            (Str("position"), usize(searcher.position)), (Str("end"), usize(searcher.end)),
                            (Str("memory"), debugValue(searcher.memory, Integer<Swift.UInt>.Debug.self)),
                            (Str("memory_back"), debugValue(searcher.memoryBack, Integer<Swift.UInt>.Debug.self)),
                        ])
                })
                return try tuple.finish()
            }
        }
        return try Formatter.debugStruct(
            formatter, Str("StrSearcher"),
            [
                (Str("haystack"), debugValue(haystack, Str.Debug.self)),
                (Str("needle"), debugValue(Str(bytes: needle[...]), Str.Debug.self)),
                (Str("searcher"), searcherField),
            ])
    }
}
