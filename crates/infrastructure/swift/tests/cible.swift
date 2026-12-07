// Appui de test : application cible. Une fenêtre avec un champ de texte, mise au premier plan : les événements
// simulés du clavier y arrivent, jamais dans une autre application.
import AppKit

final class Cible: NSObject, NSApplicationDelegate {
    var window: NSWindow?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let window = NSWindow(contentRect: NSRect(x: 200, y: 200, width: 400, height: 200),
                              styleMask: [.titled], backing: .buffered, defer: false)
        window.title = "Cible VOX"
        let view = NSTextView(frame: window.contentView?.bounds ?? .zero)
        window.contentView = view
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(view)
        NSApp.activate()
        self.window = window
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let cible = Cible()
app.delegate = cible
app.run()
