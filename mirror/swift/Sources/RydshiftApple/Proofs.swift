import Foundation

/// `rydshift::apple::Platform`: the proof that the program runs on one of Apple's platforms,
/// which a translation always does.
public struct Platform: Sendable {
    public init() {}

    /// `Platform::detect`.
    public static func detect() -> Platform? {
        Platform()
    }
}

/// `rydshift::apple::MainThread`: the proof that the code holding it runs on the main thread.
public struct MainThread {
    public init() {}

    /// `MainThread::detect`: `Thread.isMainThread`.
    public static func detect() -> MainThread? {
        Thread.isMainThread ? MainThread() : nil
    }
}

/// A token of `rydshift::apple`: the proof that the platform the program runs on has what the
/// token's Rust type says. Which availability it proves is the Rust type's; the value is the same.
public struct Available {
    public init() {}
}
