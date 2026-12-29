import UIKit

/// A round face: the account's own Muse avatar, or its initial on its colour.
@MainActor func faceImage(_ account: Account, _ avatar: UIImage?, size: CGFloat) -> UIImage {
    let rect = CGRect(x: 0, y: 0, width: size, height: size)
    return UIGraphicsImageRenderer(size: rect.size).image { _ in
        UIBezierPath(ovalIn: rect).addClip()
        UIColor(hex: account.color).setFill()
        UIRectFill(rect)
        if let avatar { return avatar.draw(in: rect) }
        let text = String(account.name.trimmingCharacters(in: .whitespaces).prefix(1)).uppercased() as NSString
        let style: [NSAttributedString.Key: Any] = [.font: UIFont.systemFont(ofSize: size * 0.44, weight: .bold), .foregroundColor: UIColor.white]
        let s = text.size(withAttributes: style)
        text.draw(at: CGPoint(x: (size - s.width) / 2, y: (size - s.height) / 2), withAttributes: style)
    }.withRenderingMode(.alwaysOriginal)
}

/// The bar above a pane: its account (tap: switch or add), the split button, back, forward, reload and ⋯.
@MainActor final class PaneBar: UIView {
    static let height: CGFloat = 48
    let account = UIButton(type: .system)
    let split = PaneBar.icon("rectangle", "Show two at once")
    let back = PaneBar.icon("chevron.backward", "Back")
    let forward = PaneBar.icon("chevron.forward", "Forward")
    let reload = PaneBar.icon("arrow.clockwise", "Reload")
    let more = PaneBar.icon("ellipsis", "More")
    private let badge = UILabel()
    private let signedOut = UIView()
    private let line = UIView()

    private static func icon(_ symbol: String, _ label: String) -> UIButton {
        let b = UIButton(type: .system)
        b.setImage(UIImage(systemName: symbol, withConfiguration: UIImage.SymbolConfiguration(pointSize: 16, weight: .medium)), for: .normal)
        b.tintColor = Theme.muted
        b.accessibilityLabel = label
        b.widthAnchor.constraint(equalToConstant: 40).isActive = true
        b.heightAnchor.constraint(equalToConstant: 44).isActive = true
        b.isPointerInteractionEnabled = true
        return b
    }

    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = Theme.background
        account.showsMenuAsPrimaryAction = true
        account.contentHorizontalAlignment = .leading
        account.accessibilityHint = "Switch or add accounts"
        account.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        more.showsMenuAsPrimaryAction = true

        signedOut.backgroundColor = Theme.amber
        signedOut.layer.cornerRadius = 4
        signedOut.isAccessibilityElement = true
        signedOut.accessibilityLabel = "Not signed in"
        badge.font = .systemFont(ofSize: 11, weight: .bold)
        badge.textColor = .white
        badge.textAlignment = .center
        badge.backgroundColor = Theme.red
        badge.layer.cornerRadius = 9
        badge.clipsToBounds = true

        let row = UIStackView(arrangedSubviews: [account, signedOut, badge, UIView(), split, back, forward, reload, more])
        row.alignment = .center
        row.setCustomSpacing(6, after: signedOut)
        for v in [row, line] { v.translatesAutoresizingMaskIntoConstraints = false; addSubview(v) }
        NSLayoutConstraint.activate([
            signedOut.widthAnchor.constraint(equalToConstant: 8), signedOut.heightAnchor.constraint(equalToConstant: 8),
            badge.heightAnchor.constraint(equalToConstant: 18), badge.widthAnchor.constraint(greaterThanOrEqualToConstant: 18),
            row.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 4), row.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -4),
            row.topAnchor.constraint(equalTo: topAnchor), row.bottomAnchor.constraint(equalTo: bottomAnchor),
            line.leadingAnchor.constraint(equalTo: leadingAnchor), line.trailingAnchor.constraint(equalTo: trailingAnchor),
            line.bottomAnchor.constraint(equalTo: bottomAnchor), line.heightAnchor.constraint(equalToConstant: 1),
        ])
    }

    required init?(coder: NSCoder) { fatalError() }

    /// `waiting`: unread replies in accounts that aren't on screen. `split`: nil hides the split button.
    func show(_ a: Account, avatar: UIImage?, signedOut out: Bool, waiting: Int, split on: Bool?, focused: Bool, vertical: Bool) {
        var c = UIButton.Configuration.plain()
        c.image = faceImage(a, avatar, size: 28)
        c.imagePadding = 9
        c.contentInsets = .init(top: 6, leading: 8, bottom: 6, trailing: 8)
        c.attributedTitle = AttributedString(a.name, attributes: .init([.font: UIFont.systemFont(ofSize: 15, weight: .semibold)]))
        c.titleLineBreakMode = .byTruncatingTail
        c.baseForegroundColor = Theme.text
        c.indicator = .popup
        account.configuration = c
        account.accessibilityLabel = a.name
        signedOut.isHidden = !out
        badge.isHidden = waiting == 0
        badge.text = waiting > 99 ? " 99+ " : "\(waiting)"
        badge.accessibilityLabel = "\(waiting) unread"
        split.isHidden = on == nil
        split.setImage(UIImage(systemName: on == true ? (vertical ? "rectangle.split.1x2" : "rectangle.split.2x1") : "rectangle",
                               withConfiguration: UIImage.SymbolConfiguration(pointSize: 16, weight: .medium)), for: .normal)
        split.tintColor = on == true ? Theme.text : Theme.muted
        split.accessibilityLabel = on == true ? "Show one account" : "Show two at once"
        line.backgroundColor = focused ? Theme.accent : Theme.line
    }

    func nav(back b: Bool, forward f: Bool) {
        back.isEnabled = b
        forward.isEnabled = f
    }
}
