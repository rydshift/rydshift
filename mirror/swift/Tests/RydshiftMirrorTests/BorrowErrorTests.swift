import Testing

@testable import RydshiftMirror

@Test func aCellBorrowedMutablyRefusesEitherBorrowAndAShareOnlyAMutableOne() {
    let cell = RefCell(Int32(1))
    let shared = cell.tryBorrow()
    guard case .ok(let held) = shared else {
        Issue.record("a free cell refused a shared borrow")
        return
    }
    guard case .err = cell.tryBorrowMut() else {
        Issue.record("a shared cell gave a mutable borrow")
        return
    }
    held.release()
    guard case .ok(let mutable) = cell.tryBorrowMut() else {
        Issue.record("a free cell refused a mutable borrow")
        return
    }
    guard case .err = cell.tryBorrow() else {
        Issue.record("a mutably borrowed cell gave a shared borrow")
        return
    }
    mutable.release()
    guard case .ok = cell.tryBorrow() else {
        Issue.record("a released cell refused a shared borrow")
        return
    }
}
