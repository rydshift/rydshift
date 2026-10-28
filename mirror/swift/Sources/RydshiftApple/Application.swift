import Foundation

#if canImport(UIKit)
    import UIKit

    /// Runs a UIKit app, which UIKit ends: `connect` makes the window of each scene that connects.
    /// UIKit makes the application's delegate and each scene's itself, of a class it is named, so
    /// the delegates are this module's, and the scene's keeps the window.
    @MainActor public func runApplication(_ connect: @escaping (UIWindowScene) -> UIWindow) {
        Application.connect = connect
        _ = UIApplicationMain(
            CommandLine.argc, CommandLine.unsafeArgv, nil,
            NSStringFromClass(ApplicationDelegate.self))
    }

    /// What the running app's delegates read.
    @MainActor enum Application {
        /// What makes the window of a scene that connects.
        static var connect: ((UIWindowScene) -> UIWindow)?
    }

    /// The application's delegate, which gives each scene of the application's role a delegate
    /// that makes its window.
    @objc(RydshiftApplicationDelegate)
    final class ApplicationDelegate: UIResponder, UIApplicationDelegate {
        func application(
            _ application: UIApplication,
            configurationForConnecting session: UISceneSession,
            options: UIScene.ConnectionOptions
        ) -> UISceneConfiguration {
            let configuration = UISceneConfiguration(name: nil, sessionRole: session.role)
            configuration.delegateClass = SceneDelegate.self
            return configuration
        }
    }

    /// A scene's delegate, which keeps the window Rust made of it: UIKit holds a scene's windows
    /// weakly.
    @objc(RydshiftSceneDelegate)
    final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
        var window: UIWindow?

        func scene(
            _ scene: UIScene,
            willConnectTo session: UISceneSession,
            options connectionOptions: UIScene.ConnectionOptions
        ) {
            guard let connect = Application.connect else {
                preconditionFailure("a scene connected to an app `runApplication` did not start")
            }
            // A scene of the application's role, which this delegate is given for, is a window's.
            guard let windowScene = scene as? UIWindowScene else {
                preconditionFailure("a scene of the application's role that has no window")
            }
            window = connect(windowScene)
        }
    }
#endif
