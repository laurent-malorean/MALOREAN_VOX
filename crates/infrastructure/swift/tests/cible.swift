// Appui de test : application cible. Une fenêtre mise au premier plan : les événements simulés du clavier y arrivent,
// jamais dans une autre application.
// Arguments (donnés par vox-simulateur, tous facultatifs) : « --forme <forme> », « --releve <fifo> », « --titre <titre> »
// (seconde instance nommée), « --plein-ecran » (la fenêtre passe en plein écran une fois montrée).
//   Formes : « texte » (champ de plusieurs lignes, par défaut), « selection » (le même, contenant « abc def » avec
//   « def » sélectionné), « sans-focus » (aucun champ qui a le focus), « mot-de-passe » (champ de mot de passe vide),
//   « deux-champs » (un champ de mot de passe qui a le focus, puis un champ ordinaire : Tab passe de l'un à l'autre ; une
//   seconde instance ne peut pas passer au premier plan tant qu'un champ de mot de passe a le focus dans la première),
//   « deux-textes » (deux champs ordinaires, le focus dans le premier : Tab passe au second).
// Relève toutes les frappes reçues par la fenêtre : caractères, touches Entrée, frappes portant ⌘, ⌃ ou ⌥ (raccourcis),
// et la marque de la source (`eventSourceUserData` de l'événement de macOS, 0 sans marque) de chaque frappe.
// À la touche F19 (code 80, jamais relevée), écrit le relevé en une ligne JSON dans le fifo :
//   {"texte":…,"mot_de_passe":…,"recues":…,"entree":…,"raccourcis":[…],"marques":[…],"champs":[…]}
//   (« champs » : le contenu des champs ordinaires de la forme « deux-textes », dans l'ordre).
import AppKit

let releveCode: UInt16 = 80
let returnCode: UInt16 = 36

func argument(_ name: String) -> String? {
    let arguments = CommandLine.arguments
    guard let index = arguments.firstIndex(of: name), index + 1 < arguments.count else { return nil }
    return arguments[index + 1]
}

final class Cible: NSObject, NSApplicationDelegate {
    var window: NSWindow?
    var textView: NSTextView?
    var password: NSSecureTextField?
    var fields: [NSTextField] = []
    var received = ""
    var returns = 0
    var shortcuts: [String] = []
    var marks: [Int64] = []
    var monitor: Any?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let arguments = CommandLine.arguments
        let fullScreen = arguments.contains("--plein-ecran")
        let title = arguments.firstIndex(of: "--titre").flatMap { $0 + 1 < arguments.count ? arguments[$0 + 1] : nil }
        let window = NSWindow(contentRect: NSRect(x: 200, y: 200, width: 400, height: 200),
                              styleMask: fullScreen ? [.titled, .resizable] : [.titled],
                              backing: .buffered, defer: false)
        window.title = title ?? "Cible VOX"
        let bounds = window.contentView?.bounds ?? .zero
        switch argument("--forme") ?? "texte" {
        case "sans-focus":
            window.contentView = NSView(frame: bounds)
            window.makeKeyAndOrderFront(nil)
            window.makeFirstResponder(nil)
        case "mot-de-passe":
            let field = NSSecureTextField(frame: NSRect(x: 20, y: 80, width: 360, height: 24))
            window.contentView = NSView(frame: bounds)
            window.contentView?.addSubview(field)
            window.makeKeyAndOrderFront(nil)
            window.makeFirstResponder(field)
            password = field
        case "deux-champs":
            let secure = NSSecureTextField(frame: NSRect(x: 20, y: 120, width: 360, height: 24))
            let ordinary = NSTextField(frame: NSRect(x: 20, y: 60, width: 360, height: 24))
            window.contentView = NSView(frame: bounds)
            window.contentView?.addSubview(secure)
            window.contentView?.addSubview(ordinary)
            secure.nextKeyView = ordinary
            ordinary.nextKeyView = secure
            window.makeKeyAndOrderFront(nil)
            window.makeFirstResponder(secure)
            password = secure
        case "deux-textes":
            let first = NSTextField(frame: NSRect(x: 20, y: 120, width: 360, height: 24))
            let second = NSTextField(frame: NSRect(x: 20, y: 60, width: 360, height: 24))
            window.contentView = NSView(frame: bounds)
            window.contentView?.addSubview(first)
            window.contentView?.addSubview(second)
            first.nextKeyView = second
            second.nextKeyView = first
            window.makeKeyAndOrderFront(nil)
            window.makeFirstResponder(first)
            fields = [first, second]
        case let forme:
            let view = NSTextView(frame: bounds)
            // Le champ rend ce qu'il reçoit, sans correction de macOS (« ' » deviendrait « ’ »).
            view.isAutomaticQuoteSubstitutionEnabled = false
            view.isAutomaticDashSubstitutionEnabled = false
            view.isAutomaticTextReplacementEnabled = false
            view.isAutomaticSpellingCorrectionEnabled = false
            view.isAutomaticLinkDetectionEnabled = false
            view.isAutomaticDataDetectionEnabled = false
            view.isAutomaticTextCompletionEnabled = false
            window.contentView = view
            window.makeKeyAndOrderFront(nil)
            window.makeFirstResponder(view)
            if forme == "selection" {
                view.string = "abc def"
                view.setSelectedRange(NSRange(location: 4, length: 3))
            }
            textView = view
        }
        monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            guard let self else { return event }
            if event.keyCode == releveCode {
                self.report()
                return nil
            }
            self.received += event.characters ?? ""
            self.marks.append(event.cgEvent?.getIntegerValueField(.eventSourceUserData) ?? 0)
            if event.keyCode == returnCode { self.returns += 1 }
            if !event.modifierFlags.intersection([.command, .control, .option]).isEmpty {
                self.shortcuts.append(event.charactersIgnoringModifiers ?? "")
            }
            return event
        }
        NSApp.activate()
        if fullScreen {
            window.collectionBehavior.insert(.fullScreenPrimary)
            window.toggleFullScreen(nil)
        }
        self.window = window
    }

    func report() {
        guard let path = argument("--releve") else { return }
        let message: [String: Any] = [
            "texte": textView?.string ?? "",
            "mot_de_passe": password?.stringValue ?? "",
            "recues": received,
            "entree": returns,
            "raccourcis": shortcuts,
            "marques": marks,
            // Le champ en cours d'édition tient son texte dans l'éditeur de champ.
            "champs": fields.map { ($0.currentEditor() as? NSTextView)?.string ?? $0.stringValue },
        ]
        guard let data = try? JSONSerialization.data(withJSONObject: message, options: [.sortedKeys]),
              let fifo = FileHandle(forWritingAtPath: path) else { return }
        fifo.write(data)
        fifo.write(Data("\n".utf8))
        fifo.closeFile()
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
let cible = Cible()
app.delegate = cible
app.run()
