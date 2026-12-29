import UIKit
import WebKit

@MainActor protocol AccountPageDelegate: AnyObject {
    func page(_ id: String, signedOut: Bool)
    func page(_ id: String, problem: String)
    func page(_ id: String, reply: String)
    func page(_ id: String, face: UIImage, jpeg: Data)
    func pageTouched(_ id: String)
    func pageNavigated(_ id: String)
    func present(_ controller: UIViewController)
}

/// One account's Muse page: muse.ai in its own web view and browsing profile, so it stays signed in on its own.
@MainActor final class AccountPage: NSObject {
    static let home = URL(string: "https://muse.ai/")!
    /// Our script runs in its own world: Muse's page can neither see nor call it.
    private static let world = WKContentWorld.world(name: "MultiMuse")
    private static let bridge: String = {
        let script = Bundle.main.url(forResource: "bridge", withExtension: "js").flatMap { try? String(contentsOf: $0, encoding: .utf8) } ?? ""
        return "window.MultiMuse = { postMessage: (s) => webkit.messageHandlers.multimuse.postMessage(s) };\n" + script
    }()

    let id: String
    let web: WKWebView
    private weak var delegate: AccountPageDelegate?
    private var watching: [NSKeyValueObservation] = []
    private var parked = false
    private var downloads: [WKDownload: URL] = [:]

    init(_ account: Account, delegate: AccountPageDelegate) {
        id = account.id
        self.delegate = delegate
        let config = WKWebViewConfiguration()
        config.websiteDataStore = WKWebsiteDataStore(forIdentifier: account.profile)
        config.allowsInlineMediaPlayback = true
        config.mediaTypesRequiringUserActionForPlayback = []
        // Muse's site expects a full browser; a bare web view lacks the Safari part of the user agent.
        config.applicationNameForUserAgent = "Version/\(UIDevice.current.systemVersion) Mobile/15E148 Safari/604.1"
        config.userContentController.addUserScript(
            WKUserScript(source: Self.bridge, injectionTime: .atDocumentStart, forMainFrameOnly: true, in: Self.world))
        web = WKWebView(frame: .zero, configuration: config)
        super.init()
        config.userContentController.add(Relay(self), contentWorld: Self.world, name: "multimuse")
        web.navigationDelegate = self
        web.uiDelegate = self
        web.allowsBackForwardNavigationGestures = true
        web.isOpaque = false
        web.backgroundColor = Theme.background
        web.scrollView.backgroundColor = Theme.background
        web.scrollView.contentInsetAdjustmentBehavior = .never
        #if DEBUG
        web.isInspectable = true
        #endif
        watching = [
            web.observe(\.canGoBack) { [weak self] _, _ in Task { @MainActor in self?.navigated() } },
            web.observe(\.canGoForward) { [weak self] _, _ in Task { @MainActor in self?.navigated() } },
        ]
        goHome()
    }

    private func navigated() { delegate?.pageNavigated(id) }
    func goHome() { web.load(URLRequest(url: Self.home)) }
    /// Reloads the page; one that never loaded (no network then) is opened afresh.
    func reload() { if web.url?.scheme == "https" { web.reload() } else { goHome() } }

    /// Not on screen: the page keeps running outside it, its avatar video paused.
    func park(_ on: Bool) {
        guard on != parked else { return }
        parked = on
        web.evaluateJavaScript("window.__mmPark && window.__mmPark(\(on))", in: nil, in: Self.world)
    }

    func close() {
        watching = []
        web.stopLoading()
        web.configuration.userContentController.removeAllScriptMessageHandlers()
        web.removeFromSuperview()
    }

    /// What our script reports from the page (see bridge.js).
    fileprivate func received(_ message: WKScriptMessage) {
        guard message.frameInfo.isMainFrame, let text = message.body as? String,
              let o = (try? JSONSerialization.jsonObject(with: Data(text.utf8))) as? [String: Any] else { return }
        switch o["kind"] as? String {
        case "status":
            delegate?.page(id, signedOut: o["needsLogin"] as? Bool ?? false)
            let compat = o["compat"] as? [String: Any]
            if compat?["replies"] as? String == "broken" { delegate?.page(id, problem: "replies") }
            else if compat?["state"] as? String == "unknown" { delegate?.page(id, problem: "state") }
            if parked { web.evaluateJavaScript("window.__mmPark(true)", in: nil, in: Self.world) }
        case "avatar":
            guard let data = (o["img"] as? String)?.split(separator: ",").last.flatMap({ Data(base64Encoded: String($0)) }),
                  let image = UIImage(data: data) else { return }
            delegate?.page(id, face: image, jpeg: data)
        case "reply": delegate?.page(id, reply: o["text"] as? String ?? "")
        case "focus": delegate?.pageTouched(id)
        default: break
        }
    }

    /// The web view keeps its message handler alive for good; this one lets go of the page.
    private final class Relay: NSObject, WKScriptMessageHandler {
        weak var page: AccountPage?
        init(_ page: AccountPage) { self.page = page }
        func userContentController(_ c: WKUserContentController, didReceive message: WKScriptMessage) { page?.received(message) }
    }
}

private func isMeta(_ url: URL) -> Bool {
    guard let host = url.host() else { return false }
    return ["muse.ai", "meta.com", "facebook.com", "fbcdn.net", "instagram.com", "whatsapp.com"].contains { host == $0 || host.hasSuffix(".\($0)") }
}

// ---------- links, pop-ups, errors, downloads ----------

extension AccountPage: WKNavigationDelegate, WKUIDelegate, WKDownloadDelegate {
    func webView(_ web: WKWebView, decidePolicyFor action: WKNavigationAction) async -> WKNavigationActionPolicy {
        if action.shouldPerformDownload { return .download }
        guard let url = action.request.url, action.targetFrame?.isMainFrame ?? true else { return .allow }
        if !["http", "https"].contains(url.scheme) {
            if ["blob", "about", "data"].contains(url.scheme) { return .allow }
            _ = await UIApplication.shared.open(url) // mail, phone, other apps
            return .cancel
        }
        if isMeta(url) { return .allow }
        _ = await UIApplication.shared.open(url) // other sites: the phone's browser
        return .cancel
    }

    func webView(_ web: WKWebView, decidePolicyFor response: WKNavigationResponse) async -> WKNavigationResponsePolicy {
        response.canShowMIMEType ? .allow : .download
    }

    /// Pop-ups: Meta's own pages open in place, other sites in the phone's browser.
    func webView(_ web: WKWebView, createWebViewWith c: WKWebViewConfiguration, for action: WKNavigationAction, windowFeatures: WKWindowFeatures) -> WKWebView? {
        if let url = action.request.url {
            if isMeta(url) { web.load(action.request) } else if url.scheme != "about" { UIApplication.shared.open(url) }
        }
        return nil
    }

    /// iOS ended the page's process (memory): open it again.
    func webViewWebContentProcessDidTerminate(_ web: WKWebView) { reload() }

    func webView(_ web: WKWebView, didFailProvisionalNavigation n: WKNavigation!, withError error: Error) {
        let e = error as NSError
        // Cancelled, or handed over to another app or a download: not an error.
        if e.code == NSURLErrorCancelled || e.domain == "WebKitErrorDomain" { return }
        let page = """
        <meta name=viewport content="width=device-width"><style>body{background:#121214;color:#a1a1aa;font:16px -apple-system;display:grid;place-content:center;height:90vh;text-align:center;padding:0 32px}
        b{color:#f4f4f5;font-size:19px;display:block;margin-bottom:8px}a{color:#8b7cff;margin-top:20px;display:block;text-decoration:none;font-weight:600}</style>
        <div><b>Muse can't be reached</b>\(e.localizedDescription)<a href="\(Self.home)">Try again</a></div>
        """
        web.loadHTMLString(page, baseURL: nil)
    }

    /// Voice calls: iOS asks you once for the app; Muse's page then gets the microphone without a second question.
    func webView(_ web: WKWebView, decideMediaCapturePermissionsFor origin: WKSecurityOrigin, initiatedBy frame: WKFrameInfo, type: WKMediaCaptureType) async -> WKPermissionDecision {
        origin.host == "muse.ai" || origin.host.hasSuffix(".muse.ai") ? .grant : .prompt
    }

    func webView(_ web: WKWebView, runJavaScriptAlertPanelWithMessage message: String, initiatedByFrame frame: WKFrameInfo) async {
        _ = await ask(message, buttons: ["OK"])
    }

    func webView(_ web: WKWebView, runJavaScriptConfirmPanelWithMessage message: String, initiatedByFrame frame: WKFrameInfo) async -> Bool {
        await ask(message, buttons: ["Cancel", "OK"]) == "OK"
    }

    private func ask(_ message: String, buttons: [String]) async -> String {
        await withCheckedContinuation { done in
            let alert = UIAlertController(title: nil, message: message, preferredStyle: .alert)
            for b in buttons { alert.addAction(UIAlertAction(title: b, style: b == "Cancel" ? .cancel : .default) { _ in done.resume(returning: b) }) }
            delegate?.present(alert)
        }
    }

    func webView(_ web: WKWebView, navigationAction: WKNavigationAction, didBecome download: WKDownload) { download.delegate = self }
    func webView(_ web: WKWebView, navigationResponse: WKNavigationResponse, didBecome download: WKDownload) { download.delegate = self }

    func download(_ download: WKDownload, decideDestinationUsing response: URLResponse, suggestedFilename name: String) async -> URL? {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString, directoryHint: .isDirectory)
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let file = folder.appending(path: name)
        downloads[download] = file
        return file
    }

    /// A finished download: iOS's share sheet, to save it in Files or send it on.
    func downloadDidFinish(_ download: WKDownload) {
        guard let file = downloads.removeValue(forKey: download) else { return }
        let sheet = UIActivityViewController(activityItems: [file], applicationActivities: nil)
        sheet.popoverPresentationController?.sourceView = web
        sheet.popoverPresentationController?.sourceRect = CGRect(x: web.bounds.midX, y: web.bounds.maxY - 40, width: 1, height: 1)
        delegate?.present(sheet)
    }

    func download(_ download: WKDownload, didFailWithError error: Error, resumeData: Data?) { downloads[download] = nil }
}
