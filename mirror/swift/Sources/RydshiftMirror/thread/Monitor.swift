#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// Whether a thread that holds a monitor may take it again: Rust's `Stdout` is a reentrant lock,
/// so a `print!` inside a `Display` a `print!` formats writes into the same line.
enum MonitorKind {
    case plain
    case reentrant
}

/// A lock and the condition its waiters wait on: pthread's, which every wait of the runtime
/// across threads stands on.
final class Monitor: @unchecked Sendable {
    // Shared across threads safely: pthread's mutex and condition are made to be, and each lives
    // at an address of its own for as long as the monitor does.
    private let mutex: UnsafeMutablePointer<pthread_mutex_t>
    private let condition: UnsafeMutablePointer<pthread_cond_t>

    init(_ kind: MonitorKind = .plain) {
        mutex = UnsafeMutablePointer<pthread_mutex_t>.allocate(capacity: 1)
        mutex.initialize(to: pthread_mutex_t())
        var attributes = pthread_mutexattr_t()
        pthread_mutexattr_init(&attributes)
        switch kind {
        case .plain: break
        case .reentrant: pthread_mutexattr_settype(&attributes, Int32(PTHREAD_MUTEX_RECURSIVE))
        }
        pthread_mutex_init(mutex, &attributes)
        pthread_mutexattr_destroy(&attributes)
        condition = UnsafeMutablePointer<pthread_cond_t>.allocate(capacity: 1)
        condition.initialize(to: pthread_cond_t())
        #if canImport(Darwin)
            pthread_cond_init(condition, nil)
        #else
            // A timed wait counts on the clock no one sets, as Rust's does.
            var conditionAttributes = pthread_condattr_t()
            pthread_condattr_init(&conditionAttributes)
            pthread_condattr_setclock(&conditionAttributes, CLOCK_MONOTONIC)
            pthread_cond_init(condition, &conditionAttributes)
            pthread_condattr_destroy(&conditionAttributes)
        #endif
    }

    deinit {
        pthread_cond_destroy(condition)
        condition.deinitialize(count: 1)
        condition.deallocate()
        pthread_mutex_destroy(mutex)
        mutex.deinitialize(count: 1)
        mutex.deallocate()
    }

    func lock() {
        pthread_mutex_lock(mutex)
    }

    func unlock() {
        pthread_mutex_unlock(mutex)
    }

    /// Takes the lock where no other thread holds it, and says whether it did.
    func tryLock() -> Swift.Bool {
        pthread_mutex_trylock(mutex) == 0
    }

    /// Gives up the lock until another thread notifies, then takes it again. A wait may also end
    /// with no notification, so every caller waits in a loop on what it waits for.
    func wait() {
        pthread_cond_wait(condition, mutex)
    }

    /// `wait`, for no longer than `seconds` and `nanoseconds`: false where the time ran out.
    func wait(seconds: Swift.Int, nanoseconds: Swift.Int) -> Swift.Bool {
        #if canImport(Darwin)
            var relative = timespec(tv_sec: seconds, tv_nsec: nanoseconds)
            return pthread_cond_timedwait_relative_np(condition, mutex, &relative) != ETIMEDOUT
        #else
            // Linux waits until a time on the condition's clock: now, and the wait, saturated.
            var now = timespec()
            clock_gettime(CLOCK_MONOTONIC, &now)
            var nanos = now.tv_nsec + nanoseconds
            var carried = 0
            if nanos >= 1_000_000_000 {
                nanos -= 1_000_000_000
                carried = 1
            }
            let (summed, overflowed) = now.tv_sec.addingReportingOverflow(seconds)
            let (deadlineSeconds, carriedOver) = summed.addingReportingOverflow(carried)
            var deadline =
                overflowed || carriedOver
                ? timespec(tv_sec: Swift.Int.max, tv_nsec: 999_999_999)
                : timespec(tv_sec: deadlineSeconds, tv_nsec: nanos)
            return pthread_cond_timedwait(condition, mutex, &deadline) != ETIMEDOUT
        #endif
    }

    func notifyAll() {
        pthread_cond_broadcast(condition)
    }

    func notifyOne() {
        pthread_cond_signal(condition)
    }

    /// Runs `body` holding the lock, which it gives up however `body` ends.
    func locked<Result, Failure: Error>(_ body: () throws(Failure) -> Result) throws(Failure) -> Result {
        lock()
        defer { unlock() }
        return try body()
    }
}

/// A lock that many threads may read under at once and one may write under, over pthread's:
/// the panic hook's, which every panic reads and `set_hook` writes, as Rust's `HOOK` is.
final class ReadWriteLock: @unchecked Sendable {
    // Shared across threads safely: pthread's lock is made to be, at an address of its own.
    private let lock: UnsafeMutablePointer<pthread_rwlock_t>

    init() {
        lock = UnsafeMutablePointer<pthread_rwlock_t>.allocate(capacity: 1)
        lock.initialize(to: pthread_rwlock_t())
        pthread_rwlock_init(lock, nil)
    }

    deinit {
        pthread_rwlock_destroy(lock)
        lock.deinitialize(count: 1)
        lock.deallocate()
    }

    func read<Result, Failure: Error>(_ body: () throws(Failure) -> Result) throws(Failure) -> Result {
        pthread_rwlock_rdlock(lock)
        defer { pthread_rwlock_unlock(lock) }
        return try body()
    }

    func write<Result, Failure: Error>(_ body: () throws(Failure) -> Result) throws(Failure) -> Result {
        pthread_rwlock_wrlock(lock)
        defer { pthread_rwlock_unlock(lock) }
        return try body()
    }
}
