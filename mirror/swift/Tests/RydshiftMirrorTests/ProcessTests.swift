import Testing
@testable import RydshiftMirror

@Test func processIdentityIsNonzeroAndStable() {
    #expect(Process.id() != 0)
    #expect(Process.id() == Process.id())
}
