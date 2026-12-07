// Appui de test : envoie des événements simulés du clavier (CGEvent), écrits d'avance, ligne par ligne sur l'entrée
// standard. Usage : vox-simulateur <Cible.app> [arguments de la cible…]
// Met d'abord l'application cible au premier plan et refuse d'envoyer quoi que ce soit si elle n'y est pas.
// La ligne « ouvrir-cible [arguments…] » ouvre une seconde instance de la cible et attend qu'elle passe au premier plan.
// Écrit « pret » quand la cible est au premier plan, puis « fait » après chaque ligne « synchro ».
// Lignes : « presser <code> [indicateurs…] », « relacher <code> [indicateurs…] », « repeter <code> [indicateurs…] »,
// « attendre <ms> », « synchro », « ouvrir-cible [arguments…] ». Le code peut s'écrire « car:<caractère> » : la touche qui donne ce caractère sans
// modificateur dans la disposition du clavier en cours. Indicateurs : cmd-left, cmd-right, option-left, …, shift-right, caps-lock, fn.
// Les modificateurs restés enfoncés sont relâchés à la fin, même après un refus.
import AppKit
import ApplicationServices
import Carbon.HIToolbox
import CoreGraphics

let targetBundle = "com.malorean.vox.cible"
let modifierCodes: Set<Int64> = [54, 55, 56, 57, 58, 59, 60, 61, 62, 63]
let flagBits: [String: UInt64] = [
    "cmd-left": CGEventFlags.maskCommand.rawValue | 0x08,
    "cmd-right": CGEventFlags.maskCommand.rawValue | 0x10,
    "option-left": CGEventFlags.maskAlternate.rawValue | 0x20,
    "option-right": CGEventFlags.maskAlternate.rawValue | 0x40,
    "control-left": CGEventFlags.maskControl.rawValue | 0x01,
    "control-right": CGEventFlags.maskControl.rawValue | 0x2000,
    "shift-left": CGEventFlags.maskShift.rawValue | 0x02,
    "shift-right": CGEventFlags.maskShift.rawValue | 0x04,
    "caps-lock": CGEventFlags.maskAlphaShift.rawValue,
    "fn": CGEventFlags.maskSecondaryFn.rawValue,
]

func say(_ text: String) { print(text); fflush(stdout) }
func fail(_ text: String) -> Never {
    FileHandle.standardError.write("vox-simulateur : \(text)\n".data(using: .utf8)!)
    releaseAll()
    exit(3)
}
func wait(_ seconds: Double) { RunLoop.current.run(until: Date().addingTimeInterval(seconds)) }

let source = CGEventSource(stateID: .hidSystemState)
var pressedModifiers: Set<Int64> = []
var cibles: [NSRunningApplication] = []

func post(_ code: Int64, down: Bool, repeating: Bool, flags: UInt64) {
    guard let event = CGEvent(keyboardEventSource: source, virtualKey: CGKeyCode(code), keyDown: down) else {
        fail("événement impossible pour le code \(code)")
    }
    if modifierCodes.contains(code) { event.type = .flagsChanged }
    if repeating { event.setIntegerValueField(.keyboardEventAutorepeat, value: 1) }
    event.flags = CGEventFlags(rawValue: flags)
    event.post(tap: .cghidEventTap)
}

func releaseAll() {
    for code in pressedModifiers { post(code, down: false, repeating: false, flags: 0) }
    pressedModifiers.removeAll()
}

/// Le code de la touche qui donne `character` sans modificateur dans la disposition du clavier en cours.
func codeFor(_ character: String) -> Int64? {
    guard let source = TISCopyCurrentKeyboardLayoutInputSource()?.takeRetainedValue(),
          let pointer = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData) else { return nil }
    let data = Unmanaged<CFData>.fromOpaque(pointer).takeUnretainedValue() as Data
    for code in 0..<128 {
        var deadKeys: UInt32 = 0
        var length = 0
        var chars = [UniChar](repeating: 0, count: 4)
        let status = data.withUnsafeBytes { bytes -> OSStatus in
            guard let layout = bytes.bindMemory(to: UCKeyboardLayout.self).baseAddress else { return -1 }
            return UCKeyTranslate(layout, UInt16(code), UInt16(kUCKeyActionDown), 0, UInt32(LMGetKbdType()),
                                  OptionBits(kUCKeyTranslateNoDeadKeysBit), &deadKeys, chars.count, &length, &chars)
        }
        if status == noErr, String(utf16CodeUnits: chars, count: length) == character { return Int64(code) }
    }
    return nil
}

func parseCode(_ word: String) -> Int64? {
    word.hasPrefix("car:") ? codeFor(String(word.dropFirst(4))) : Int64(word)
}

func frontmostIsTarget() -> Bool { NSWorkspace.shared.frontmostApplication?.bundleIdentifier == targetBundle }

// Sans l'autorisation accessibilité, macOS jette les événements simulés sans rien dire : refus explicite.
guard AXIsProcessTrusted() else { fail("autorisation accessibilité absente : lancer par scripts/lanceur-de-tests.sh") }
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
guard CommandLine.arguments.count >= 2 else { fail("usage : vox-simulateur <Cible.app> [arguments de la cible…]") }
/// Ouvre une nouvelle instance de la cible avec `arguments`, et attend qu'elle soit au premier plan (10 s au plus).
func openTarget(_ arguments: [String]) {
    let configuration = NSWorkspace.OpenConfiguration()
    configuration.createsNewApplicationInstance = true
    configuration.arguments = arguments
    var opened: NSRunningApplication?
    NSWorkspace.shared.openApplication(at: URL(fileURLWithPath: CommandLine.arguments[1]), configuration: configuration) {
        running, error in
        opened = running
        if let error { FileHandle.standardError.write("ouverture de la cible : \(error)\n".data(using: .utf8)!) }
    }
    let deadline = Date().addingTimeInterval(10)
    func isFront() -> Bool {
        guard let opened else { return false }
        return NSWorkspace.shared.frontmostApplication?.processIdentifier == opened.processIdentifier
    }
    while Date() < deadline && !isFront() { wait(0.05) }
    guard isFront(), let opened else { fail("l'application cible n'est pas au premier plan : rien n'est envoyé") }
    cibles.append(opened)
    wait(0.3)
}

openTarget(Array(CommandLine.arguments.dropFirst(2)))
say("pret")

while let line = readLine() {
    let words = line.split(separator: " ").map(String.init)
    guard let verb = words.first else { continue }
    switch verb {
    case "attendre":
        guard words.count == 2, let ms = Double(words[1]) else { fail("ligne illisible : \(line)") }
        Thread.sleep(forTimeInterval: ms / 1000)
    case "synchro":
        say("fait")
    case "ouvrir-cible":
        openTarget(Array(words.dropFirst()))
    case "presser", "relacher", "repeter":
        guard words.count >= 2, let code = parseCode(words[1]) else { fail("ligne illisible : \(line)") }
        var flags: UInt64 = 0
        for name in words.dropFirst(2) {
            guard let bits = flagBits[name] else { fail("indicateur inconnu : \(name)") }
            flags |= bits
        }
        guard frontmostIsTarget() else { fail("l'application cible a quitté le premier plan : envoi arrêté") }
        post(code, down: verb != "relacher", repeating: verb == "repeter", flags: flags)
        if modifierCodes.contains(code) {
            if verb == "relacher" { pressedModifiers.remove(code) } else { pressedModifiers.insert(code) }
        }
    default:
        fail("ligne illisible : \(line)")
    }
}
releaseAll()
for cible in cibles { cible.terminate() }
exit(0)
