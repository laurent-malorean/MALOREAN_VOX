// Appui de test : envoie des événements simulés du clavier (CGEvent), écrits d'avance, ligne par ligne sur l'entrée
// standard. Usage : vox-simulateur <Cible.app> [arguments de la cible…]
// Met d'abord l'application cible au premier plan et refuse d'envoyer quoi que ce soit si elle n'y est pas.
// La ligne « ouvrir-cible [arguments…] » ouvre une seconde instance de la cible et attend qu'elle passe au premier plan ;
// « activer-cible <n> » remet au premier plan l'instance n (0 : la première ouverte), par l'accessibilité, et l'attend.
// Écrit « pret » quand la cible est au premier plan, puis « fait » après chaque ligne « synchro ».
// Lignes : « presser <code> [indicateurs…] », « relacher <code> [indicateurs…] », « repeter <code> [indicateurs…] »,
// « attendre <ms> », « synchro », « ouvrir-cible [arguments…] ». Le code peut s'écrire « car:<caractère> » : la touche qui donne ce caractère sans
// modificateur dans la disposition du clavier en cours. Indicateurs : cmd-left, cmd-right, option-left, …, shift-right, caps-lock, fn.
// Autres lignes : « releve » (touche F19, code 80 : la cible écrit son relevé), « presse-papiers-texte <texte> »,
// « presse-papiers-vide », « presse-papiers-riche » (image PNG puis texte riche RTF « avant »), « presse-papiers-releve »
// (écrit une ligne « pp <compteur de changements>|<type>=<octets en hexadécimal>|… », types dans l'ordre),
// « disposition <identifiant> » (disposition du clavier, par exemple com.apple.keylayout.French),
// « premier-plan-attendu <pid>|cible » (les frappes ne partent ensuite que si le processus <pid> est au premier plan,
// par exemple les Réglages de l'application d'essai ; « cible » revient à l'application cible ; attend 10 s au plus
// que ce processus soit au premier plan).
// Les modificateurs restés enfoncés sont relâchés à la fin, même après un refus ; le presse-papiers et la disposition
// du clavier relevés au lancement sont remis.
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
    restoreAll()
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

// Presse-papiers et disposition du clavier d'avant le test, remis à la fin, même après un refus.
let pasteboard = NSPasteboard.general
let savedPasteboard: [[(NSPasteboard.PasteboardType, Data)]] = (pasteboard.pasteboardItems ?? []).map { item in
    item.types.compactMap { type in item.data(forType: type).map { (type, $0) } }
}
let savedLayout = TISCopyCurrentKeyboardInputSource()?.takeRetainedValue()
var enabledLayouts: [TISInputSource] = []

func restoreAll() {
    releaseAll()
    pasteboard.clearContents()
    let items = savedPasteboard.map { pairs -> NSPasteboardItem in
        let item = NSPasteboardItem()
        for (type, data) in pairs { item.setData(data, forType: type) }
        return item
    }
    if !items.isEmpty { pasteboard.writeObjects(items) }
    if let savedLayout { TISSelectInputSource(savedLayout) }
    for layout in enabledLayouts { TISDisableInputSource(layout) }
    enabledLayouts.removeAll()
}

func pasteboardSnapshot() -> String {
    var parts = ["\(pasteboard.changeCount)"]
    for item in pasteboard.pasteboardItems ?? [] {
        for type in item.types {
            let bytes = item.data(forType: type) ?? Data()
            parts.append("\(type.rawValue)=" + bytes.map { String(format: "%02x", $0) }.joined())
        }
    }
    return parts.joined(separator: "|")
}

/// Image PNG d'un point, puis texte riche « avant ».
func setRichPasteboard() {
    guard let image = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 1, pixelsHigh: 1, bitsPerSample: 8,
                                       samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                       colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0),
          let png = image.representation(using: .png, properties: [:]),
          let rtf = NSAttributedString(string: "avant").rtf(from: NSRange(location: 0, length: 5),
                                                             documentAttributes: [:]) else {
        fail("presse-papiers riche impossible à préparer")
    }
    let item = NSPasteboardItem()
    item.setData(png, forType: .png)
    item.setData(rtf, forType: .rtf)
    pasteboard.clearContents()
    pasteboard.writeObjects([item])
}

func selectLayout(_ identifier: String) {
    let filter = [kTISPropertyInputSourceID as String: identifier] as CFDictionary
    guard let list = TISCreateInputSourceList(filter, true)?.takeRetainedValue() as? [TISInputSource],
          let layout = list.first else { fail("disposition du clavier inconnue : \(identifier)") }
    if TISSelectInputSource(layout) != noErr {
        guard TISEnableInputSource(layout) == noErr else { fail("disposition impossible à activer : \(identifier)") }
        enabledLayouts.append(layout)
        guard TISSelectInputSource(layout) == noErr else { fail("disposition impossible à choisir : \(identifier)") }
    }
    wait(0.3)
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

/// Le processus qui doit être au premier plan pour qu'une frappe parte ; aucun : l'application cible.
var expectedFront: pid_t?

func frontmostIsTarget() -> Bool {
    guard let front = NSWorkspace.shared.frontmostApplication else { return false }
    if let expectedFront { return front.processIdentifier == expectedFront }
    return front.bundleIdentifier == targetBundle
}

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

/// Attend (10 s au plus) que `target` soit au premier plan, puis laisse 0,3 s à sa fenêtre pour prendre les touches.
func waitFront(_ target: NSRunningApplication) {
    func isFront() -> Bool {
        NSWorkspace.shared.frontmostApplication?.processIdentifier == target.processIdentifier
    }
    let deadline = Date().addingTimeInterval(10)
    while Date() < deadline && !isFront() { wait(0.05) }
    guard isFront() else { fail("l'application cible n'est pas au premier plan : rien n'est envoyé") }
    wait(0.3)
}

/// Remet l'instance `target` de la cible au premier plan, par l'accessibilité (une application en arrière-plan ne
/// peut pas en activer une autre par AppKit).
func activateTarget(_ target: NSRunningApplication) {
    let element = AXUIElementCreateApplication(target.processIdentifier)
    let status = AXUIElementSetAttributeValue(element, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
    guard status == .success else { fail("cible impossible à remettre au premier plan : \(status.rawValue)") }
    waitFront(target)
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
    case "releve":
        guard frontmostIsTarget() else { fail("l'application attendue au premier plan l'a quitté : envoi arrêté") }
        post(80, down: true, repeating: false, flags: 0)
        post(80, down: false, repeating: false, flags: 0)
    case "presse-papiers-texte":
        pasteboard.clearContents()
        pasteboard.setString(String(line.dropFirst(verb.count + 1)), forType: .string)
    case "presse-papiers-vide":
        pasteboard.clearContents()
    case "presse-papiers-riche":
        setRichPasteboard()
    case "presse-papiers-releve":
        say("pp " + pasteboardSnapshot())
    case "disposition":
        guard words.count == 2 else { fail("ligne illisible : \(line)") }
        selectLayout(words[1])
    case "ouvrir-cible":
        openTarget(Array(words.dropFirst()))
    case "premier-plan-attendu":
        guard words.count == 2 else { fail("ligne illisible : \(line)") }
        if words[1] == "cible" {
            expectedFront = nil
        } else {
            guard let process = Int32(words[1]) else { fail("ligne illisible : \(line)") }
            expectedFront = process
        }
        let deadline = Date().addingTimeInterval(10)
        while Date() < deadline && !frontmostIsTarget() { wait(0.05) }
        guard frontmostIsTarget() else { fail("le processus attendu n'est pas au premier plan : rien n'est envoyé") }
        wait(0.3)
    case "activer-cible":
        guard words.count == 2, let index = Int(words[1]), cibles.indices.contains(index) else {
            fail("ligne illisible : \(line)")
        }
        activateTarget(cibles[index])
    case "presser", "relacher", "repeter":
        guard words.count >= 2, let code = parseCode(words[1]) else { fail("ligne illisible : \(line)") }
        var flags: UInt64 = 0
        for name in words.dropFirst(2) {
            guard let bits = flagBits[name] else { fail("indicateur inconnu : \(name)") }
            flags |= bits
        }
        guard frontmostIsTarget() else { fail("l'application attendue au premier plan l'a quitté : envoi arrêté") }
        post(code, down: verb != "relacher", repeating: verb == "repeter", flags: flags)
        if modifierCodes.contains(code) {
            if verb == "relacher" { pressedModifiers.remove(code) } else { pressedModifiers.insert(code) }
        }
    default:
        fail("ligne illisible : \(line)")
    }
}
restoreAll()
for cible in cibles { cible.terminate() }
exit(0)
