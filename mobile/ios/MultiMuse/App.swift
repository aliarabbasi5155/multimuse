import UIKit
import UserNotifications

/// MultiMuse for iPhone and iPad: several Muse accounts in one app, each signed in on its own.
@main final class App: UIResponder, UIApplicationDelegate, UNUserNotificationCenterDelegate {
    var window: UIWindow?
    private let main = MainViewController()

    func application(_ app: UIApplication, didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        UNUserNotificationCenter.current().delegate = self
        window = UIWindow(frame: UIScreen.main.bounds)
        window?.overrideUserInterfaceStyle = .dark
        window?.tintColor = Theme.accent
        window?.rootViewController = main
        window?.makeKeyAndVisible()
        return true
    }

    /// Shown also while the app is open: they are about accounts you aren't looking at.
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification) async -> UNNotificationPresentationOptions {
        [.banner, .list, .sound]
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse) async {
        let id = response.notification.request.identifier
        if id.hasPrefix("reply:") { await MainActor.run { main.select(String(id.dropFirst(6))) } }
    }
}

/// Notifications and the number on the app's icon.
enum Notifier {
    /// iOS asks you only the first time.
    static func askOnce() {
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound, .badge]) { _, _ in }
    }

    /// A newer one with the same id replaces the older.
    static func show(id: String, title: String, body: String) {
        let c = UNMutableNotificationContent()
        c.title = title
        c.body = body
        c.sound = .default
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: id, content: c, trigger: nil))
    }

    static func clear(_ id: String) { UNUserNotificationCenter.current().removeDeliveredNotifications(withIdentifiers: [id]) }
    static func badge(_ n: Int) { UNUserNotificationCenter.current().setBadgeCount(n) }
}
