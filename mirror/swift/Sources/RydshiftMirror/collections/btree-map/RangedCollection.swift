/// Which of Rust's B-tree collections a range is of: its name, and the sites its search panics at.
enum RangedCollection {
    case map
    case set

    var name: Swift.String {
        switch self {
        case .map: "BTreeMap"
        case .set: "BTreeSet"
        }
    }

    var equalExcluded: Location {
        switch self {
        case .map: StdLocations.current.collections.btreeRangeEqualExcluded
        case .set: StdLocations.current.collections.btreeSetRangeEqualExcluded
        }
    }

    var reversed: Location {
        switch self {
        case .map: StdLocations.current.collections.btreeRangeReversed
        case .set: StdLocations.current.collections.btreeSetRangeReversed
        }
    }
}
