//! System notifications. On macOS through Apple's UserNotifications framework when macOS allows it (builds signed
//! by a registered developer): shown also while MultiMuse is in front, a click shows the account. Unsigned builds
//! fall back to the notification plugin's older mechanism, which macOS shows only while MultiMuse is not in front.
//! Elsewhere: the plugin.

#[cfg(not(target_os = "macos"))]
use tauri::AppHandle;

#[cfg(not(target_os = "macos"))]
pub fn init(_app: &AppHandle) {}

/// Notifications show only while MultiMuse is not the app in front (unsigned macOS builds).
#[cfg(not(target_os = "macos"))]
pub fn legacy() -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
pub fn show(app: &AppHandle, _account: Option<&str>, title: &str, body: &str) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    app.notification().builder().title(title).body(body).show().map_err(|e| e.to_string())
}

#[cfg(target_os = "macos")]
pub use mac::{init, legacy, show};

#[cfg(target_os = "macos")]
mod mac {
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{Bool, NSObject, ProtocolObject};
    use objc2::{define_class, msg_send, AllocAnyThread};
    use objc2_foundation::{NSBundle, NSError, NSObjectProtocol, NSString};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent, UNNotification,
        UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse, UNNotificationSettings,
        UNNotificationSound, UNUserNotificationCenter, UNUserNotificationCenterDelegate,
    };
    use std::ptr::NonNull;
    use std::sync::{mpsc, OnceLock};
    use std::time::Duration;
    use tauri::AppHandle;

    static APP: OnceLock<AppHandle> = OnceLock::new();

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = AllocAnyThread]
        #[name = "MultiMuseNotificationDelegate"]
        struct Delegate;

        unsafe impl NSObjectProtocol for Delegate {}

        unsafe impl UNUserNotificationCenterDelegate for Delegate {
            /// Show it even while MultiMuse is the app in front (macOS hides it otherwise).
            #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
            fn will_present(
                &self,
                _center: &UNUserNotificationCenter,
                _notification: &UNNotification,
                handler: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
            ) {
                handler.call((UNNotificationPresentationOptions::Banner
                    | UNNotificationPresentationOptions::List
                    | UNNotificationPresentationOptions::Sound,));
            }

            /// Clicked: bring the window and show the account the notification is about.
            #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
            fn did_receive(
                &self,
                _center: &UNUserNotificationCenter,
                response: &UNNotificationResponse,
                handler: &block2::DynBlock<dyn Fn()>,
            ) {
                let id = response.notification().request().identifier().to_string();
                if let Some(app) = APP.get() {
                    let app = app.clone();
                    let _ = app.clone().run_on_main_thread(move || {
                        crate::show_main(&app);
                        if let Some(account) = id.strip_prefix("reply:") {
                            crate::accounts::select_account(&app, account);
                        }
                    });
                }
                handler.call(());
            }
        }
    );

    fn center() -> Retained<UNUserNotificationCenter> {
        UNUserNotificationCenter::currentNotificationCenter()
    }

    /// Apple's framework ends an app that isn't in a bundle (`tauri dev`, the bare binary): not used there.
    fn bundled() -> bool {
        NSBundle::mainBundle().bundleIdentifier().is_some()
    }

    /// Sets the delegate and asks macOS for permission (it asks you only the first time).
    pub fn init(app: &AppHandle) {
        if !bundled() {
            return;
        }
        let _ = APP.set(app.clone());
        let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(), init] };
        center().setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        // The center keeps only a weak reference: the delegate lives as long as the app.
        std::mem::forget(delegate);
        std::thread::spawn(legacy);
    }

    /// Asks macOS for permission and waits for the answer: (allowed, why not).
    fn request() -> (bool, Option<String>) {
        let (tx, rx) = mpsc::channel();
        let done = RcBlock::new(move |granted: Bool, err: *mut NSError| {
            let _ = tx.send((granted.as_bool(), unsafe { err.as_ref() }.map(|e| format!("{} ({})", e.localizedDescription(), e.code()))));
        });
        center().requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound | UNAuthorizationOptions::Badge,
            &done,
        );
        rx.recv_timeout(Duration::from_secs(60)).unwrap_or((false, Some("no answer from macOS".into())))
    }

    fn status() -> Option<UNAuthorizationStatus> {
        let (tx, rx) = mpsc::channel();
        let block = RcBlock::new(move |s: NonNull<UNNotificationSettings>| {
            let _ = tx.send(unsafe { s.as_ref() }.authorizationStatus());
        });
        center().getNotificationSettingsWithCompletionHandler(&block);
        rx.recv_timeout(Duration::from_secs(3)).ok()
    }

    /// Shows a notification. `account`: the account it is about (clicking it shows that account); a newer one for
    /// the same account replaces the older. An error says what to change when macOS won't show it.
    /// macOS gives Apple's framework only to apps signed by a registered developer; others get "not allowed"
    /// and use the older mechanism, which macOS shows only while MultiMuse is not the app in front.
    pub fn legacy() -> bool {
        static LEGACY: OnceLock<bool> = OnceLock::new();
        *LEGACY.get_or_init(|| !bundled() || match status() {
            Some(UNAuthorizationStatus::Denied) | Some(UNAuthorizationStatus::NotDetermined) | None => !request().0,
            _ => false,
        })
    }

    pub fn show(app: &AppHandle, account: Option<&str>, title: &str, body: &str) -> Result<(), String> {
        if legacy() {
            use tauri_plugin_notification::NotificationExt;
            return app.notification().builder().title(title).body(body).show().map_err(|e| e.to_string());
        }
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(title));
        content.setBody(&NSString::from_str(body));
        content.setSound(Some(&UNNotificationSound::defaultSound()));
        let id = match account {
            Some(a) => format!("reply:{a}"),
            None => format!("note:{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)),
        };
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(&NSString::from_str(&id), &content, None);
        let (tx, rx) = mpsc::channel();
        let done = RcBlock::new(move |err: *mut NSError| {
            let _ = tx.send(unsafe { err.as_ref() }.map(|e| e.localizedDescription().to_string()));
        });
        center().addNotificationRequest_withCompletionHandler(&request, Some(&done));
        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Some(e)) => Err(e),
            _ => Ok(()),
        }
    }
}
