import Testing
@testable import RydshiftMirror

@Test func vectorTryReserveGrowsOrReportsOverflow() throws {
    let values = try Vec<UInt32>.withCapacity(3, VecGrowth(size: 4, align: 4))
    if case .err = values.tryReserve(10) { Issue.record("a reservation that fits was refused") }
    #expect(values.capacity == 10)
    if case .ok = values.tryReserve(Swift.UInt(1) << 62) { Issue.record("a reservation past an isize was granted") }
    #expect(values.capacity == 10)
}

@Test func hashTableBucketsAreRefusedWhereTheyOverflow() {
    #expect(checkedBuckets(Swift.UInt(1) << 61, TableGroup.wide, 8) == nil)
    #expect(checkedBuckets(Swift.UInt(1) << 59, TableGroup.wide, 8) == nil)
    #expect(checkedBuckets(100, TableGroup.wide, 8) == 128)
}
