import UIKit
import WebKit

/// The whole app on one screen: a pane (or two) with an account's Muse page under its bar. Every other account's
/// page keeps running outside the screen, so its replies bring a badge and a notification.
@MainActor final class MainViewController: UIViewController, AccountPageDelegate {
    private let store = Store()
    private var pages: [String: AccountPage] = [:]
    private var faces: [String: UIImage] = [:]
    private var signedOut: Set<String> = []
    private var unread: [String: Int] = [:]
    private var problems: Set<String> = []
    private let stage = UIView()
    private let bars = [PaneBar(), PaneBar()]
    private let welcome = UIStackView()
    private var active = true
    private var keyboardUp = false

    override var preferredStatusBarStyle: UIStatusBarStyle { .lightContent }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = Theme.background
        stage.clipsToBounds = true
        stage.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(stage)
        view.keyboardLayoutGuide.followsUndockedKeyboard = false
        NSLayoutConstraint.activate([
            stage.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor),
            stage.leadingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.leadingAnchor),
            stage.trailingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.trailingAnchor),
            // The keyboard makes the panes shorter instead of covering them.
            stage.bottomAnchor.constraint(equalTo: view.keyboardLayoutGuide.topAnchor),
        ])
        buildWelcome()
        for (i, bar) in bars.enumerated() {
            stage.addSubview(bar)
            bar.split.addAction(UIAction { [weak self] _ in self?.change { $0.toggleSplit() } }, for: .touchUpInside)
            bar.back.addAction(UIAction { [weak self] _ in self?.page(in: i)?.web.goBack() }, for: .touchUpInside)
            bar.forward.addAction(UIAction { [weak self] _ in self?.page(in: i)?.web.goForward() }, for: .touchUpInside)
            bar.reload.addAction(UIAction { [weak self] _ in self?.page(in: i)?.reload() }, for: .touchUpInside)
        }
        for a in store.accounts { open(a) }
        let center = NotificationCenter.default
        center.addObserver(forName: UIApplication.didBecomeActiveNotification, object: nil, queue: .main) { [weak self] _ in
            Task { @MainActor in self?.active = true; self?.seen(); self?.render() }
        }
        center.addObserver(forName: UIApplication.willResignActiveNotification, object: nil, queue: .main) { [weak self] _ in
            Task { @MainActor in self?.active = false }
        }
        for (name, up) in [(UIResponder.keyboardWillShowNotification, true), (UIResponder.keyboardWillHideNotification, false)] {
            center.addObserver(forName: name, object: nil, queue: .main) { [weak self] _ in
                Task { @MainActor in self?.keyboardUp = up; self?.view.setNeedsLayout() }
            }
        }
        render()
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        place()
    }

    // ---------- the panes ----------

    private func open(_ a: Account) {
        let p = AccountPage(a, delegate: self)
        pages[a.id] = p
        faces[a.id] = store.face(a.id)
        stage.insertSubview(p.web, at: 0)
    }

    private func page(in index: Int) -> AccountPage? {
        store.visible.indices.contains(index) ? pages[store.visible[index]] : nil
    }

    /// Changes what is on screen, with a soft glide to the new layout.
    private func change(_ edit: (Store) -> Void) {
        edit(store)
        seen()
        view.endEditing(true)
        UIView.animate(withDuration: 0.28, delay: 0, options: [.curveEaseInOut, .allowUserInteraction]) {
            self.render()
        }
    }

    /// Wide screens (iPad, a phone on its side) put two accounts side by side, tall ones one above the other.
    private var sideBySide: Bool { stage.bounds.width > stage.bounds.height || traitCollection.horizontalSizeClass == .regular }

    private func place() {
        let area = stage.bounds
        guard area.height > 0 else { return }
        var ids = store.visible
        // Typing with two on a phone: the pane you type in takes the room that is left.
        let alone = keyboardUp && ids.count == 2 && !sideBySide ? store.active : nil
        if let alone { ids = [alone] }
        let gap: CGFloat = ids.count == 2 && sideBySide ? 1 : 0
        let n = CGFloat(max(ids.count, 1))
        let size = sideBySide ? CGSize(width: (area.width - gap) / n, height: area.height) : CGSize(width: area.width, height: area.height / n)
        let frames = ids.indices.map { i in
            CGRect(x: sideBySide ? CGFloat(i) * (size.width + gap) : 0, y: sideBySide ? 0 : CGFloat(i) * size.height, width: size.width, height: size.height)
        }
        for (id, p) in pages {
            let i = ids.firstIndex(of: id)
            // Off screen, not hidden: iOS stops hidden pages, and noticing their replies is the point.
            let pane = i.map { frames[$0] } ?? CGRect(x: area.width + 100, y: 0, width: size.width, height: size.height)
            p.web.frame = CGRect(x: pane.minX, y: pane.minY + PaneBar.height, width: pane.width, height: max(pane.height - PaneBar.height, 1))
            p.park(i == nil && !store.visible.contains(id))
            p.web.accessibilityElementsHidden = i == nil
        }
        for (k, bar) in bars.enumerated() {
            let i = store.visible.indices.contains(k) ? ids.firstIndex(of: store.visible[k]) : nil
            bar.isHidden = i == nil
            if let i { bar.frame = CGRect(x: frames[i].minX, y: frames[i].minY, width: frames[i].width, height: PaneBar.height) }
        }
    }

    private func render() {
        welcome.superview?.isHidden = !store.accounts.isEmpty
        let shown = store.visible
        let waiting = store.accounts.filter { !shown.contains($0.id) }.reduce(0) { $0 + (unread[$1.id] ?? 0) }
        for (i, bar) in bars.enumerated() where shown.indices.contains(i) {
            guard let a = store[shown[i]] else { continue }
            bar.show(a, avatar: faces[a.id], signedOut: signedOut.contains(a.id), waiting: i == 0 ? waiting : 0,
                     split: i == 0 && store.accounts.count > 1 ? store.split : nil, focused: shown.count == 2 && store.active == a.id, vertical: !sideBySide)
            bar.account.menu = accountMenu(pane: i)
            bar.more.menu = paneMenu(a)
            if let web = pages[a.id]?.web { bar.nav(back: web.canGoBack, forward: web.canGoForward) }
        }
        place()
        Notifier.badge(unread.values.reduce(0, +))
    }

    // ---------- menus ----------

    private func accountMenu(pane: Int) -> UIMenu {
        let here = store.visible[pane]
        let rows = store.accounts.map { a in
            let n = unread[a.id] ?? 0
            let note = n > 0 ? "\(n) new \(n == 1 ? "reply" : "replies")" : signedOut.contains(a.id) ? "Not signed in" : nil
            return UIAction(title: a.name, subtitle: note, image: faceImage(a, faces[a.id], size: 28), state: a.id == here ? .on : .off) { [weak self] _ in
                self?.change { $0.show(a.id, in: pane) }
            }
        }
        let add = UIAction(title: "Add account", image: UIImage(systemName: "plus")) { [weak self] _ in self?.askName(nil) }
        return UIMenu(children: [UIMenu(options: .displayInline, children: rows), UIMenu(options: .displayInline, children: [add])])
    }

    private func paneMenu(_ a: Account) -> UIMenu {
        let home = UIAction(title: "Muse home", image: UIImage(systemName: "house")) { [weak self] _ in self?.pages[a.id]?.goHome() }
        let rename = UIAction(title: "Rename", image: UIImage(systemName: "pencil")) { [weak self] _ in self?.askName(a) }
        let colours = UIMenu(title: "Colour", image: UIImage(systemName: "paintpalette"), children: Theme.palette.map { c in
            let dot = UIImage(systemName: "circle.fill")?.withTintColor(UIColor(hex: c.hex), renderingMode: .alwaysOriginal)
            return UIAction(title: c.name, image: dot, state: c.hex == a.color ? .on : .off) { [weak self] _ in
                self?.store.update(a.id, color: c.hex)
                self?.render()
            }
        })
        let remove = UIAction(title: "Remove…", image: UIImage(systemName: "trash"), attributes: .destructive) { [weak self] _ in self?.askRemove(a) }
        let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""
        let about = UIAction(title: "MultiMuse \(version)", subtitle: "Independent app, not affiliated with Meta", attributes: .disabled) { _ in }
        return UIMenu(children: [
            home,
            UIMenu(options: .displayInline, children: [rename, colours, remove]),
            UIMenu(options: .displayInline, children: [about]),
        ])
    }

    private func askName(_ a: Account?) {
        let alert = UIAlertController(title: a == nil ? "Add a Muse account" : "Rename account",
                                      message: a == nil ? "Give it a name, then sign in to Muse in its page." : nil, preferredStyle: .alert)
        alert.addTextField { f in
            f.placeholder = "Work, Personal, Research…"
            f.text = a?.name
            f.autocapitalizationType = .words
            f.clearButtonMode = .whileEditing
        }
        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        alert.addAction(UIAlertAction(title: a == nil ? "Add" : "Save", style: .default) { [weak self, weak alert] _ in
            let name = String((alert?.textFields?.first?.text ?? "").trimmingCharacters(in: .whitespacesAndNewlines).prefix(40))
            guard let self, !name.isEmpty else { return }
            if let a {
                store.update(a.id, name: name)
                render()
            } else {
                change { self.open($0.add(name: name)) }
                Notifier.askOnce()
            }
        })
        present(alert)
    }

    private func askRemove(_ a: Account) {
        let alert = UIAlertController(title: "Remove \(a.name)?", message: "Its sign-in and data are deleted from this device.", preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        alert.addAction(UIAlertAction(title: "Remove", style: .destructive) { [weak self] _ in self?.remove(a) })
        present(alert)
    }

    private func remove(_ a: Account) {
        pages.removeValue(forKey: a.id)?.close()
        faces[a.id] = nil
        unread[a.id] = nil
        signedOut.remove(a.id)
        change { $0.remove(a.id) }
        Task {
            // The profile can go only once its web view is gone.
            for _ in 0..<5 {
                try? await Task.sleep(for: .seconds(1))
                if (try? await WKWebsiteDataStore.remove(forIdentifier: a.profile)) != nil { return }
            }
        }
    }

    // ---------- what the accounts' pages report ----------

    func page(_ id: String, signedOut out: Bool) {
        if out { signedOut.insert(id) } else { signedOut.remove(id) }
        render()
    }

    func page(_ id: String, face: UIImage, jpeg: Data) {
        faces[id] = face
        store.saveFace(id, jpeg)
        render()
    }

    func pageTouched(_ id: String) {
        guard store.split, store.visible.contains(id), store.active != id else { return }
        store.focus = id
        render()
    }

    func pageNavigated(_ id: String) {
        guard let i = store.visible.firstIndex(of: id), let web = pages[id]?.web else { return }
        bars[i].nav(back: web.canGoBack, forward: web.canGoForward)
    }

    func page(_ id: String, reply text: String) {
        if active, store.visible.contains(id) { return }
        unread[id, default: 0] += 1
        render()
        Notifier.show(id: "reply:\(id)", title: store[id]?.name ?? "Muse", body: text.isEmpty ? "New reply" : String(text.prefix(160)))
    }

    /// Muse changed its site so that something MultiMuse relies on is gone: say so once per run.
    func page(_ id: String, problem: String) {
        guard let name = store[id]?.name, problems.insert("\(id):\(problem)").inserted else { return }
        Notifier.show(id: "problem:\(id):\(problem)", title: "MultiMuse needs an update", body: problem == "replies"
            ? "Muse changed its site: MultiMuse can't spot new replies in \(name) for now. An update of MultiMuse fixes this."
            : "Muse changed its site: MultiMuse can't tell whether \(name) is signed in. An update of MultiMuse fixes this.")
    }

    /// A notification was tapped: show the account it is about.
    func select(_ id: String) {
        guard store[id] != nil else { return }
        change { $0.select(id) }
    }

    private func seen() {
        guard active else { return }
        for id in store.visible {
            unread[id] = nil
            Notifier.clear("reply:\(id)")
        }
    }

    func present(_ controller: UIViewController) {
        var top: UIViewController = self
        while let next = top.presentedViewController, !next.isBeingDismissed { top = next }
        top.present(controller, animated: true)
    }

    // ---------- the first screen ----------

    private func buildWelcome() {
        func label(_ text: String, _ size: CGFloat, _ weight: UIFont.Weight, _ color: UIColor) -> UILabel {
            let l = UILabel()
            l.text = text
            l.font = UIFontMetrics.default.scaledFont(for: .systemFont(ofSize: size, weight: weight))
            l.adjustsFontForContentSizeCategory = true
            l.textColor = color
            l.textAlignment = .center
            l.numberOfLines = 0
            return l
        }
        var c = UIButton.Configuration.filled()
        c.baseBackgroundColor = Theme.accent
        c.attributedTitle = AttributedString("Add your first account", attributes: .init([.font: UIFont.systemFont(ofSize: 16, weight: .semibold)]))
        c.contentInsets = .init(top: 14, leading: 24, bottom: 14, trailing: 24)
        c.background.cornerRadius = 12
        let button = UIButton(configuration: c, primaryAction: UIAction { [weak self] _ in self?.askName(nil) })
        let text = label("Add each account once. MultiMuse keeps every one signed in on its own and running side by side.", 15, .regular, Theme.muted)
        welcome.axis = .vertical
        welcome.alignment = .center
        for v in [label("All your Muse accounts, one app", 24, .bold, .white), text, button,
                  label("Independent open-source app, not affiliated with Meta.", 12, .regular, Theme.muted)] { welcome.addArrangedSubview(v) }
        welcome.spacing = 14
        welcome.setCustomSpacing(28, after: text)
        welcome.setCustomSpacing(28, after: button)
        let box = UIView()
        for v in [box, welcome] { v.translatesAutoresizingMaskIntoConstraints = false }
        box.addSubview(welcome)
        view.addSubview(box)
        NSLayoutConstraint.activate([
            box.topAnchor.constraint(equalTo: stage.topAnchor), box.bottomAnchor.constraint(equalTo: stage.bottomAnchor),
            box.leadingAnchor.constraint(equalTo: stage.leadingAnchor), box.trailingAnchor.constraint(equalTo: stage.trailingAnchor),
            welcome.centerXAnchor.constraint(equalTo: box.centerXAnchor), welcome.centerYAnchor.constraint(equalTo: box.centerYAnchor),
            welcome.widthAnchor.constraint(lessThanOrEqualToConstant: 440),
            welcome.leadingAnchor.constraint(greaterThanOrEqualTo: box.leadingAnchor, constant: 32),
        ])
    }
}
