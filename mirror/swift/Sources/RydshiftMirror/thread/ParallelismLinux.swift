// `thread::available_parallelism` as Rust's asks Linux: the processors the process may run on,
// fewer where its cgroup's CPU quota allows fewer, else the processors online. Each step reads
// what Rust's does, in its order, and gives up where Rust's gives up.

#if os(Linux)
    import Glibc
    import RydshiftSystem

    extension Threads {
        public static func availableParallelism() -> RustResult<Swift.UInt, IoError> {
            let quota = Swift.max(CgroupQuota.quota(), 1)
            let affinity = rydshift_affinity_count()
            if affinity >= 0 {
                let count = Swift.min(Swift.UInt(affinity), quota)
                if count != 0 { return .ok(count) }
            }
            switch sysconf(Int32(_SC_NPROCESSORS_ONLN)) {
            case -1:
                return .err(IoError(code: errno))
            case 0:
                return .err(IoError.unknownThreadCount)
            case let cpus:
                return .ok(Swift.min(Swift.UInt(bitPattern: cpus), quota))
            }
        }
    }

    /// A path as `PathBuf` holds one: its components below the root.
    private struct CgroupPath {
        var components: [[UInt8]]

        init(_ bytes: [UInt8]) {
            components = CgroupPath.split(bytes)
        }

        static func split(_ bytes: [UInt8]) -> [[UInt8]] {
            bytes.split(separator: UInt8(ascii: "/"), omittingEmptySubsequences: true)
                .map(Array.init)
                .filter { value in value != [UInt8(ascii: ".")] }
        }

        mutating func push(_ bytes: [UInt8]) {
            if bytes.first == UInt8(ascii: "/") {
                components = CgroupPath.split(bytes)
            } else {
                components.append(contentsOf: CgroupPath.split(bytes))
            }
        }

        mutating func pop() {
            if !components.isEmpty { components.removeLast() }
        }

        func starts(with base: CgroupPath) -> Bool {
            components.starts(with: base.components)
        }

        var text: [UInt8] {
            var written: [UInt8] = [UInt8(ascii: "/")]
            for (index, component) in components.enumerated() {
                if index > 0 { written.append(UInt8(ascii: "/")) }
                written.append(contentsOf: component)
            }
            return written
        }

        /// `fs::exists`: whether `stat` of it succeeds.
        var exists: Swift.Bool {
            var found = stat()
            return stat(CgroupQuota.terminated(text), &found) == 0
        }

        /// `File::open(path)?.read_to_end`: what it holds, or nothing where it cannot be read.
        var contents: [UInt8]? { CgroupQuota.read(text) }

        /// `read_to_string`: what it holds, where it is UTF-8.
        var string: Swift.String? {
            contents.flatMap { value in Swift.String(validating: value, as: UTF8.self) }
        }
    }

    private enum CgroupVersion {
        case v1
        case v2
    }

    private enum CgroupQuota {
        static let unlimited = Swift.UInt.max

        /// The cgroup's CPU quota in whole processors, rounded down, or `usize::MAX` where it
        /// cannot tell or none is set.
        static func quota() -> Swift.UInt {
            guard let table = read(Array("/proc/self/cgroup".utf8)) else { return unlimited }
            var found: ([UInt8], CgroupVersion)? = nil
            for line in table.split(separator: UInt8(ascii: "\n"), omittingEmptySubsequences: false) {
                let fields = line.split(
                    separator: UInt8(ascii: ":"), maxSplits: 2, omittingEmptySubsequences: false)
                guard fields.count > 1 else { continue }
                let controllers = fields[1]
                let version: CgroupVersion
                if controllers.isEmpty {
                    version = .v2
                } else if let names = Swift.String(validating: controllers, as: UTF8.self),
                    names.split(separator: ",", omittingEmptySubsequences: false).contains("cpu")
                {
                    version = .v1
                } else {
                    continue
                }
                // A v1 group names its controllers, and stands over a v2 one.
                if found != nil && version == .v2 { continue }
                guard fields.count > 2 else {
                    found = nil
                    continue
                }
                found = (Array(fields[2].dropFirst()), version)
            }
            guard let (group, version) = found else { return unlimited }
            switch version {
            case .v1: return quotaV1(group)
            case .v2: return quotaV2(group)
            }
        }

        static func quotaV2(_ group: [UInt8]) -> Swift.UInt {
            var quota = unlimited
            let mount = CgroupPath(Array("/sys/fs/cgroup".utf8))
            var path = mount
            path.push(group)
            path.push(Array("cgroup.controllers".utf8))
            guard path.exists else { return unlimited }
            path.pop()
            while path.starts(with: mount) {
                path.push(Array("cpu.max".utf8))
                if let text = path.string {
                    guard let line = lines(text).first else { return quota }
                    var parts = line.split(separator: " ", omittingEmptySubsequences: false)
                        .makeIterator()
                    guard let limit = parts.next(), let period = parts.next() else { return quota }
                    if let limit = parseUsize(limit), let period = parseUsize(period), period > 0 {
                        quota = Swift.min(quota, limit / period)
                    }
                }
                path.pop()
                path.pop()
            }
            return quota
        }

        static func quotaV1(_ group: [UInt8]) -> Swift.UInt {
            var quota = unlimited
            let mounts: [([UInt8]) -> ([UInt8], [UInt8])?] = [
                { value in (Array("/sys/fs/cgroup/cpu".utf8), value) },
                { value in (Array("/sys/fs/cgroup/cpu,cpuacct".utf8), value) },
                mountpoint,
            ]
            for mounted in mounts {
                guard let (mountText, groupPath) = mounted(group) else { continue }
                let mount = CgroupPath(mountText)
                var path = mount
                path.push(groupPath)
                if !path.exists { continue }
                while path.starts(with: mount) {
                    let parsed = { (name: Swift.String) -> Swift.UInt? in
                        path.push(Array(name.utf8))
                        let text = path.string
                        path.pop()
                        return text.flatMap { value in parseUsize(trimmed(value)) }
                    }
                    let limit = parsed("cpu.cfs_quota_us")
                    let period = parsed("cpu.cfs_period_us")
                    if let limit, let period, period > 0 {
                        quota = Swift.min(quota, limit / period)
                    }
                    path.pop()
                }
                break
            }
            return quota
        }

        /// Where a v1 cgroup with the `cpu` controller is mounted, from `mountinfo`, and `group`
        /// below what a bind mount of it already includes.
        static func mountpoint(_ group: [UInt8]) -> ([UInt8], [UInt8])? {
            guard let table = read(Array("/proc/self/mountinfo".utf8)) else { return nil }
            let groupPath = CgroupPath(group)
            // Line by line, as `read_line` reads them: one that is no UTF-8 ends the search.
            for rawLine in table.split(separator: UInt8(ascii: "\n"), omittingEmptySubsequences: false) {
                guard let text = Swift.String(validating: rawLine, as: UTF8.self) else { return nil }
                let line = trimmed(text)
                let items = line.split(separator: " ", omittingEmptySubsequences: false).map(Swift.String.init)
                guard items.count > 4 else { return nil }
                let subPath = items[3]
                let mountPoint = items[4]
                let rest = items.dropFirst(5)
                guard let mountOptions = rest.last else { return nil }
                let before = rest.dropLast()
                guard before.count >= 2 else { return nil }
                let filesystem = before[before.index(before.endIndex, offsetBy: -2)]
                if filesystem != "cgroup"
                    || !mountOptions.split(separator: ",", omittingEmptySubsequences: false).contains("cpu")
                {
                    continue
                }
                guard subPath.hasPrefix("/") else { return nil }
                let sub = CgroupPath(Array(subPath.utf8))
                if !groupPath.starts(with: sub) { continue }
                let below = groupPath.components.dropFirst(sub.components.count)
                var trimmedGroup: [UInt8] = []
                for (index, component) in below.enumerated() {
                    if index > 0 { trimmedGroup.append(UInt8(ascii: "/")) }
                    trimmedGroup.append(contentsOf: component)
                }
                return (Array(mountPoint.utf8), trimmedGroup)
            }
            return nil
        }

        /// What the file at `path` holds, or nothing where it cannot be opened or read.
        static func read(_ path: [UInt8]) -> [UInt8]? {
            let descriptor = open(terminated(path), O_RDONLY | O_CLOEXEC)
            if descriptor < 0 { return nil }
            defer { close(descriptor) }
            var held: [UInt8] = []
            var chunk = [UInt8](repeating: 0, count: 4096)
            while true {
                let count = chunk.withUnsafeMutableBytes { value in Glibc.read(descriptor, value.baseAddress, value.count) }
                if count < 0 {
                    if errno == EINTR { continue }
                    return nil
                }
                if count == 0 { return held }
                held.append(contentsOf: chunk[0..<count])
            }
        }

        /// `path` as the C string the system takes.
        static func terminated(_ path: [UInt8]) -> [CChar] {
            path.map { value in CChar(bitPattern: value) } + [0]
        }

        /// `str::lines`: each line, without its `\n` or `\r\n`.
        static func lines(_ text: Swift.String) -> [Swift.Substring] {
            var found = text.split(separator: "\n", omittingEmptySubsequences: false)
            if found.last == "" { found.removeLast() }
            return found.map { value in value.hasSuffix("\r") ? value.dropLast() : value }
        }

        /// `str::trim`: without the whitespace Unicode names at either end.
        static func trimmed(_ text: Swift.String) -> Swift.String {
            let scalars = text.unicodeScalars
            guard let start = scalars.firstIndex(where: { value in !value.properties.isWhitespace }) else { return "" }
            guard let end = scalars.lastIndex(where: { value in !value.properties.isWhitespace }) else {
                fatalError("rydshift: trim found a first non-whitespace scalar and no last")
            }
            return Swift.String(scalars[start...end])
        }

        /// `usize::from_str`: an optional `+`, then decimal digits that fit.
        static func parseUsize<Text: StringProtocol>(_ text: Text) -> Swift.UInt? {
            var digits = Substring(text)
            if digits.first == "+" { digits = digits.dropFirst() }
            if digits.isEmpty { return nil }
            var value: Swift.UInt = 0
            for scalar in digits.unicodeScalars {
                guard scalar.value >= 0x30, scalar.value <= 0x39 else { return nil }
                let (times, overflowTimes) = value.multipliedReportingOverflow(by: 10)
                let (sum, overflowSum) = times.addingReportingOverflow(Swift.UInt(scalar.value - 0x30))
                if overflowTimes || overflowSum { return nil }
                value = sum
            }
            return value
        }
    }
#endif
