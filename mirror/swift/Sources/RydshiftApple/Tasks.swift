// Rust's futures on the main actor: what an operation Swift awaits gives, which its first poll
// starts as a task of the main actor's, and the futures `spawn_local` polls on the main run loop.

import Foundation
import RydshiftMirror

/// A future of what `operation` gives once Swift has awaited it: the first poll starts it as a task
/// of the main actor's, which wakes the latest poll's waker once it has given, and a drop of the
/// future before then cancels the task.
@MainActor
public func awaiting<Output>(
    _ operation: @escaping @MainActor () async throws(Panic) -> Output
) -> RydshiftMirror.Future<Output> {
    let awaited = Awaited<Output>()
    return RydshiftMirror.Future({ (resumed: Resumption) throws(Panic) -> Poll<Output> in
        guard case .polled(let context) = resumed else {
            awaited.task?.cancel()
            return .pending
        }
        if let given = awaited.given {
            return .ready(try given.get())
        }
        awaited.waker = context.waker
        if awaited.task == nil {
            awaited.task = Task { @MainActor in
                do throws(Panic) {
                    awaited.given = .success(try await operation())
                } catch let panic {
                    awaited.given = .failure(panic)
                }
                awaited.waker?.wake()
            }
        }
        return .pending
    })
}

/// What an awaited operation's future holds: the task that awaits it, what it gave, and the waker
/// of the latest poll.
@MainActor
private final class Awaited<Output> {
    var task: Task<Void, Never>?
    var given: Result<Output, Panic>?
    var waker: Waker?
}

/// `spawn_local`: polls `future` on the main run loop until it is ready, each wake of its waker
/// polling it again there. A panic in a poll ends the process, as one that leaves `main` does.
@MainActor
public func spawnLocal(_ future: RydshiftMirror.Future<()>) {
    Spawned(future).schedule()
}

/// A future `spawnLocal` polls, scheduled at most once until its next poll.
@MainActor
private final class Spawned {
    let future: RydshiftMirror.Future<()>
    var scheduled = false
    var finished = false

    init(_ future: RydshiftMirror.Future<()>) {
        self.future = future
    }

    /// Polls the future once the main run loop comes to it, unless it is scheduled already.
    func schedule() {
        guard !scheduled, !finished else { return }
        scheduled = true
        DispatchQueue.main.async {
            MainActor.assumeIsolated { self.poll() }
        }
    }

    func poll() {
        scheduled = false
        let waker = Waker { [self] in
            DispatchQueue.main.async {
                MainActor.assumeIsolated { self.schedule() }
            }
        }
        let polled = Boundary.entered { () throws(Panic) -> Poll<()> in
            try future.poll(Context(fromWaker: waker))
        }
        if polled.isReady {
            finished = true
        }
    }
}

/// Waits `seconds`, or throws the error of a task cancelled before they pass: `Task.sleep(for:)`.
@MainActor
public func sleep(seconds: Double) async throws {
    try await Task.sleep(for: .seconds(seconds))
}

/// What a host makes of what an entry gave: a value is itself, and a future is polled with a waker
/// that does nothing until it is ready, as a program that blocks on it would, the main run loop
/// turned between polls so what the future waits on there runs, as an app's would run it.
public enum Entries {
    public static func awaited<T>(_ value: T) throws(Panic) {}

    public static func awaited<T>(_ future: RydshiftMirror.Future<T>) throws(Panic) {
        let context = Context(fromWaker: Waker.noop)
        while try future.poll(context).isPending {
            _ = RunLoop.main.run(mode: .default, before: Date())
        }
    }
}

/// Polls `future` in the task that awaits this, until it is ready, each wake of its waker polling it
/// again; where the task is cancelled first, the future is dropped, which unwinds it from where it
/// stopped. A panic in a poll or in the drop ends the process, as one that leaves `main` does.
@MainActor
public func completed(_ future: RydshiftMirror.Future<()>) async {
    let polling = Polling(future)
    await withTaskCancellationHandler {
        await polling.run()
    } onCancel: {
        Task { @MainActor in polling.cancel() }
    }
}

/// A future a task polls: woken through its waker, or cancelled with the task.
@MainActor
private final class Polling {
    let future: RydshiftMirror.Future<()>
    var woken = false
    var cancelled = false
    var waiting: CheckedContinuation<Void, Never>?

    init(_ future: RydshiftMirror.Future<()>) {
        self.future = future
    }

    func run() async {
        let waker = Waker { [self] in
            Task { @MainActor in self.wake() }
        }
        while !cancelled {
            woken = false
            let polled = Boundary.entered { () throws(Panic) -> Poll<()> in
                try future.poll(Context(fromWaker: waker))
            }
            if polled.isReady {
                return
            }
            if !woken && !cancelled {
                await withCheckedContinuation { continuation in waiting = continuation }
            }
        }
        Boundary.entered { () throws(Panic) in try future.drop() }
    }

    func wake() {
        woken = true
        resume()
    }

    func cancel() {
        cancelled = true
        resume()
    }

    private func resume() {
        let continuation = waiting
        waiting = nil
        continuation?.resume()
    }
}
