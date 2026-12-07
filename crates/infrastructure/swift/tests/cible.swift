// Appui de test : application cible. Une fenêtre avec un champ de texte, mise au premier plan : les événements
// simulés du clavier y arrivent, jamais dans une autre application.
// Arguments (facultatifs) : « --titre <titre> » (seconde instance nommée), « --plein-ecran » (la fenêtre passe en plein
// écran une fois montrée).
import AppKit

final class Cible: NSObject, NSApplicationDelegate {
    var window: NSWindow?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let arguments = CommandLine.arguments
        let fullScreen = arguments.contains("--plein-ecran")
        let title = arguments.firstIndex(of: "--titre").flatMap { $0 + 1 < arguments.count ? arguments[$0 + 1] : nil }
        let window = NSWindow(contentRect: NSRect(x: 200, y: 200, width: 400, height: 200),
                              styleMask: fullScreen ? [.titled, .resizable] : [.titled],
                              backing: .buffered, defer: false)
        window.title = title ?? "Cible VOX"
        let view = NSTextView(frame: window.contentView?.bounds ?? .zero)
        window.contentView = view
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(view)
        NSApp.activate()
        if fullScreen {
            window.collectionBehavior.insert(.fullScreenPrimary)
            window.toggleFullScreen(nil)
        }
        self.window = window
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let cible = Cible()
app.delegate = cible
app.run()
