// What a host makes of what an entry gave where no run loop of Apple's turns: on Apple's
// platforms `RydshiftApple`'s `Entries` turns the main run loop between polls.

#if canImport(Glibc)
    import Glibc
#endif

/// What a host makes of what an entry gave: a value is itself, and a future is polled with a
/// waker that does nothing until it is ready, as a program that blocks on it polls it, the thread
/// yielding between polls to any thread whose work it waits on.
public enum BlockingEntries {
    public static func awaited<Element>(_ value: Element) throws(Panic) {}

    public static func awaited<Element>(_ future: Future<Element>) throws(Panic) {
        let context = Context(fromWaker: Waker.noop)
        while try future.poll(context).isPending {
            yieldThread()
        }
    }
}

/// Lets another thread run, where the platform says how.
private func yieldThread() {
    #if canImport(Glibc)
        sched_yield()
    #endif
}
