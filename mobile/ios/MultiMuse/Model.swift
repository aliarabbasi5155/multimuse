import UIKit

/// The app's look: the same colours as the desktop and Android apps.
enum Theme {
    static let background = UIColor(hex: "#121214")
    static let card = UIColor(hex: "#1C1C20")
    static let line = UIColor(hex: "#2A2A2F")
    static let text = UIColor(hex: "#F4F4F5")
    static let muted = UIColor(hex: "#A1A1AA")
    static let accent = UIColor(hex: "#8B7CFF")
    static let amber = UIColor(hex: "#FFBA49")
    static let red = UIColor(hex: "#E5484D")
    static let palette: [(name: String, hex: String)] = [
        ("Violet", "#8B7CFF"), ("Coral", "#FF7A7A"), ("Teal", "#2EC4B6"), ("Amber", "#FFBA49"),
        ("Blue", "#4F8CFF"), ("Pink", "#F06292"), ("Green", "#3DDC97"), ("Lilac", "#A77BFF"),
    ]
}

extension UIColor {
    convenience init(hex: String) {
        let v = UInt32(hex.dropFirst(), radix: 16) ?? 0x8B7CFF
        self.init(red: CGFloat(v >> 16 & 0xFF) / 255, green: CGFloat(v >> 8 & 0xFF) / 255, blue: CGFloat(v & 0xFF) / 255, alpha: 1)
    }
}

/// One Muse account. `profile` names its own browsing profile (cookies, storage): its sign-in lives there.
struct Account: Codable, Equatable {
    let id: String
    var name: String
    var color: String
    let profile: UUID
}

/// The accounts and what is on screen, kept in the app's own storage on the phone.
final class Store {
    private struct Saved: Codable {
        var accounts: [Account] = []
        var current: String?
        var second: String?
        var split = false
    }

    private(set) var accounts: [Account]
    /// The account on screen (the first one when two are shown).
    private(set) var current: String?
    /// The other one when two are shown.
    private(set) var second: String?
    private(set) var split: Bool
    /// The pane you last touched when two are shown.
    var focus: String?

    private let file: URL
    private let faces: URL

    init(folder: URL = URL.applicationSupportDirectory) {
        file = folder.appending(path: "accounts.json")
        faces = folder.appending(path: "avatars", directoryHint: .isDirectory)
        try? FileManager.default.createDirectory(at: faces, withIntermediateDirectories: true)
        let saved = (try? Data(contentsOf: file)).flatMap { try? JSONDecoder().decode(Saved.self, from: $0) } ?? Saved()
        accounts = saved.accounts
        current = saved.current
        second = saved.second
        split = saved.split
        fix()
    }

    subscript(id: String?) -> Account? { accounts.first { $0.id == id } }

    /// The accounts on screen, in order.
    var visible: [String] { [current, split ? second : nil].compactMap { $0 } }
    /// The pane that has the focus.
    var active: String? { visible.contains { $0 == focus } ? focus : current }

    /// Keeps the panes valid: known accounts, two different ones when two are shown.
    private func fix() {
        if self[current] == nil { current = accounts.first { $0.id != second }?.id ?? accounts.first?.id }
        if self[second] == nil || second == current { second = nil }
        if accounts.count < 2 { split = false }
        if split, second == nil { second = accounts.first { $0.id != current }?.id }
    }

    private func save() {
        fix()
        let data = try? JSONEncoder().encode(Saved(accounts: accounts, current: current, second: second, split: split))
        try? data?.write(to: file, options: .atomic)
    }

    /// Shows an account in pane `index` (0 or 1); already in the other pane, the two swap.
    func show(_ id: String, in index: Int) {
        if index == 0 {
            if split, id == second { second = current }
            current = id
        } else {
            if id == current { current = second }
            second = id
        }
        focus = id
        save()
    }

    /// Shows an account wherever it is on screen already, else in the first pane.
    func select(_ id: String) {
        if visible.contains(id) { focus = id } else { show(id, in: 0) }
    }

    /// Two at once, or back to one: the one you were using stays.
    func toggleSplit() {
        guard accounts.count > 1 else { return }
        if split { current = active }
        split.toggle()
        focus = current
        save()
    }

    func add(name: String) -> Account {
        let a = Account(id: String(UUID().uuidString.prefix(8)).lowercased(), name: name,
                        color: Theme.palette[accounts.count % Theme.palette.count].hex, profile: UUID())
        accounts.append(a)
        if split { second = current }
        current = a.id
        focus = a.id
        save()
        return a
    }

    func update(_ id: String, name: String? = nil, color: String? = nil) {
        guard let i = accounts.firstIndex(where: { $0.id == id }) else { return }
        if let name { accounts[i].name = name }
        if let color { accounts[i].color = color }
        save()
    }

    func remove(_ id: String) {
        accounts.removeAll { $0.id == id }
        try? FileManager.default.removeItem(at: faceFile(id))
        save()
    }

    // The account's own Muse avatar (a still picture), shown right away at the next start.
    private func faceFile(_ id: String) -> URL { faces.appending(path: "\(id).jpg") }
    func face(_ id: String) -> UIImage? { UIImage(contentsOfFile: faceFile(id).path) }
    func saveFace(_ id: String, _ jpeg: Data) { try? jpeg.write(to: faceFile(id)) }
}
