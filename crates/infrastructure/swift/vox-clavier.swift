// vox-clavier : écoute du clavier de tout le Mac et frappe du texte pour MALOREAN_VOX.
// Contrat : crates/infrastructure/src/keyboard/contract.rs.
// Écrit sur sa sortie standard une ligne JSON par message :
//   {"type":"ready"} une fois, quand l'écoute est installée et active ;
//   {"type":"key","action":"down"|"up"|"repeat","code":…,"character":…|null,"flags":[…],"time_ns":…} par événement ;
//   {"type":"typed","id":…,"outcome":"written"|"secure-input"|"failed"} une fois par commande « type », dans l'ordre.
// Lit sur son entrée standard une commande JSON par ligne : {"type":"type","id":…,"text":…} tape « text » tel quel.
// Ligne illisible ou de plus de 1 Mio : ignorée.
// Ne mesure aucune durée et ne décide rien : il transmet chaque événement avec son heure, tape ce qu'il reçoit, et
// s'arrête de taper si la saisie sécurisée est active. Ne touche jamais au presse-papiers ; le texte ne va que dans
// les événements tapés, jamais dans un journal ni une erreur.
// « vox-clavier secure-input » : écrit {"type":"secure-input","active":true|false} et quitte (code 0), sans écoute.
// « vox-clavier system-shortcuts » : écrit {"type":"system-shortcuts","shortcuts":[{"code":49,"character":" "|null,
// "flags":["cmd"],"enabled":true}…]} (CopySymbolicHotKeys ; indicateurs sans côté : cmd, option, control, shift), ou
// {"type":"system-shortcuts","error":true} si le catalogue ne peut pas être lu, et quitte (code 0), sans écoute.
// « vox-clavier --tag <n> » : chaque événement tapé porte la marque n (`eventSourceUserData`, la constante
// SYNTHETIC_KEY_TAG de l'application) ; l'écoute n'écrit aucun événement qui porte n. Sans --tag : aucune marque.
// « vox-clavier event-time <ns> » : appui des tests, sans écoute ni autorisation. Fabrique la pression de ⌘ droite portant
// l'heure <ns> (nanosecondes), l'écrit par le chemin même de l'écoute (message « key ») et quitte (code 0).
// Quitte à la fin de son entrée standard (code 0) ; code 2 si l'écoute ne peut pas être installée, pour une commande
// inconnue ou un argument illisible (rien n'est alors écrit).
import Carbon.HIToolbox
import CoreGraphics
import Foundation

/// Bits par appareil et bit général de chaque touche de modificateur, avec son nom dans le contrat.
struct SidedFlag {
    let code: Int64
    let deviceBit: UInt64
    let generalBit: UInt64
    let name: String
}

let sidedFlags: [SidedFlag] = [
    SidedFlag(code: 55, deviceBit: 0x08, generalBit: CGEventFlags.maskCommand.rawValue, name: "cmd-left"),
    SidedFlag(code: 54, deviceBit: 0x10, generalBit: CGEventFlags.maskCommand.rawValue, name: "cmd-right"),
    SidedFlag(code: 58, deviceBit: 0x20, generalBit: CGEventFlags.maskAlternate.rawValue, name: "option-left"),
    SidedFlag(code: 61, deviceBit: 0x40, generalBit: CGEventFlags.maskAlternate.rawValue, name: "option-right"),
    SidedFlag(code: 59, deviceBit: 0x01, generalBit: CGEventFlags.maskControl.rawValue, name: "control-left"),
    SidedFlag(code: 62, deviceBit: 0x2000, generalBit: CGEventFlags.maskControl.rawValue, name: "control-right"),
    SidedFlag(code: 56, deviceBit: 0x02, generalBit: CGEventFlags.maskShift.rawValue, name: "shift-left"),
    SidedFlag(code: 60, deviceBit: 0x04, generalBit: CGEventFlags.maskShift.rawValue, name: "shift-right"),
]
let capsLockCode: Int64 = 57
let fnCode: Int64 = 63

/// Modificateurs enfoncés d'après les indicateurs. Un bit général sans bit par appareil (événement simulé incomplet)
/// est rapporté côté gauche.
func flagNames(_ flags: CGEventFlags) -> [String] {
    let raw = flags.rawValue
    var names: [String] = []
    for pair in stride(from: 0, to: sidedFlags.count, by: 2) {
        let left = sidedFlags[pair], right = sidedFlags[pair + 1]
        let hasLeft = raw & left.deviceBit != 0, hasRight = raw & right.deviceBit != 0
        if hasLeft || (raw & left.generalBit != 0 && !hasRight) { names.append(left.name) }
        if hasRight { names.append(right.name) }
    }
    if flags.contains(.maskAlphaShift) { names.append("caps-lock") }
    if flags.contains(.maskSecondaryFn) { names.append("fn") }
    return names
}

/// Le caractère que donne la touche `code`, sans modificateur, dans la disposition du clavier en cours (relue à
/// chaque appel). Seul endroit où un code de touche devient un caractère.
func characterOf(_ code: Int64) -> String? {
    guard let source = TISCopyCurrentKeyboardLayoutInputSource()?.takeRetainedValue(),
          let pointer = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData) else { return nil }
    let data = Unmanaged<CFData>.fromOpaque(pointer).takeUnretainedValue() as Data
    var deadKeys: UInt32 = 0
    var length = 0
    var chars = [UniChar](repeating: 0, count: 4)
    let status = data.withUnsafeBytes { bytes -> OSStatus in
        guard let layout = bytes.bindMemory(to: UCKeyboardLayout.self).baseAddress else { return -1 }
        return UCKeyTranslate(layout, UInt16(code), UInt16(kUCKeyActionDown), 0, UInt32(LMGetKbdType()),
                              OptionBits(kUCKeyTranslateNoDeadKeysBit), &deadKeys, chars.count, &length, &chars)
    }
    guard status == noErr, length > 0 else { return nil }
    return String(utf16CodeUnits: chars, count: length)
}

/// Modificateurs des raccourcis de macOS (modificateurs de Carbon) et leur nom dans le contrat.
let hotKeyFlags: [(bit: Int, name: String)] = [
    (cmdKey, "cmd"), (optionKey, "option"), (controlKey, "control"), (shiftKey, "shift"),
]

/// Le catalogue des raccourcis de macOS, actifs ou non ; `nil` s'il ne peut pas être lu.
func systemShortcuts() -> [[String: Any]]? {
    var list: Unmanaged<CFArray>?
    guard CopySymbolicHotKeys(&list) == noErr,
          let entries = list?.takeRetainedValue() as? [[String: Any]] else { return nil }
    return entries.compactMap { entry in
        guard let code = (entry[kHISymbolicHotKeyCode as String] as? NSNumber)?.intValue,
              let modifiers = (entry[kHISymbolicHotKeyModifiers as String] as? NSNumber)?.intValue,
              let enabled = (entry[kHISymbolicHotKeyEnabled as String] as? NSNumber)?.boolValue else { return nil }
        let character: Any = (0...127).contains(code) ? ((characterOf(Int64(code)) as Any?) ?? NSNull()) : NSNull()
        return [
            "code": code,
            "character": character,
            "flags": hotKeyFlags.filter { modifiers & $0.bit != 0 }.map(\.name),
            "enabled": enabled,
        ]
    }
}

/// Les messages viennent de deux fils (écoute et frappe) : une ligne à la fois.
let outputLock = NSLock()

func write(_ message: [String: Any]) {
    guard let data = try? JSONSerialization.data(withJSONObject: message, options: [.sortedKeys]),
          let line = String(data: data, encoding: .utf8) else { return }
    outputLock.lock()
    print(line)
    fflush(stdout)
    outputLock.unlock()
}

/// Les arguments : une commande facultative (`secure-input`), et l'option `--tag <n>`. Un argument illisible fait
/// quitter (code 2) : une marque mal transmise laisserait l'écoute entendre ses propres frappes.
var command: String?
var commandValue: UInt64?
var tag: Int64?
do {
    var rest = CommandLine.arguments.dropFirst()
    while let argument = rest.popFirst() {
        if argument == "--tag", let value = rest.popFirst().flatMap({ Int64($0) }), value != 0 {
            tag = value
        } else if command == nil, !argument.hasPrefix("-") {
            command = argument
        } else if command == "event-time", commandValue == nil, let value = UInt64(argument) {
            commandValue = value
        } else {
            FileHandle.standardError.write("vox-clavier : argument illisible : \(argument)\n".data(using: .utf8)!)
            exit(2)
        }
    }
}
if let command, !["secure-input", "system-shortcuts", "event-time"].contains(command) {
    FileHandle.standardError.write("vox-clavier : commande inconnue : \(command)\n".data(using: .utf8)!)
    exit(2)
}

// Raccourcis de macOS : lus, écrits, puis fin, avant toute écoute du clavier.
if command == "system-shortcuts" {
    if let shortcuts = systemShortcuts() {
        write(["type": "system-shortcuts", "shortcuts": shortcuts])
    } else {
        write(["type": "system-shortcuts", "error": true])
    }
    exit(0)
}

// Saisie sécurisée : lue, écrite, puis fin, avant toute écoute du clavier.
if command == "secure-input" {
    write(["type": "secure-input", "active": IsSecureEventInputEnabled()])
    exit(0)
}

// Heure des événements : la pression de ⌘ droite fabriquée avec l'heure reçue, écrite comme l'écoute l'écrit.
if command == "event-time" {
    guard let value = commandValue,
          let event = CGEvent(keyboardEventSource: nil, virtualKey: 54, keyDown: true) else {
        FileHandle.standardError.write("vox-clavier : event-time attend une heure en nanosecondes\n".data(using: .utf8)!)
        exit(2)
    }
    event.type = .flagsChanged
    event.flags = CGEventFlags(rawValue: CGEventFlags.maskCommand.rawValue | 0x10)
    event.timestamp = value
    write(keyMessage(.flagsChanged, event))
    exit(0)
}

/// Longueur maximale d'une commande, en octets.
let maxCommandBytes = 1 << 20
/// Unités UTF-16 au plus par événement tapé (limite de keyboardSetUnicodeString).
let chunkUnits = 20
/// Pause entre deux morceaux tapés (CHUNK_PAUSE), en secondes.
let chunkPause: TimeInterval = 0.01

/// Le texte en morceaux de `chunkUnits` unités UTF-16 au plus, sans couper un graphème ; un graphème plus long est
/// coupé entre deux points de code, jamais au milieu d'une paire de substitution.
func chunks(of text: String) -> [String] {
    var result: [String] = []
    var current = ""
    var units = 0
    func add(_ piece: String) {
        let count = piece.utf16.count
        if units + count > chunkUnits, !current.isEmpty {
            result.append(current)
            current = ""
            units = 0
        }
        current += piece
        units += count
    }
    for character in text {
        let piece = String(character)
        if piece.utf16.count > chunkUnits {
            for scalar in piece.unicodeScalars { add(String(scalar)) }
        } else {
            add(piece)
        }
    }
    if !current.isEmpty { result.append(current) }
    return result
}

/// Tape `text` par morceaux : touche enfoncée puis relâchée, code de touche 0, aucune touche de modification portée,
/// source d'événements privée (l'état du clavier réel ne s'y mêle pas), marque `tag` sur chaque événement. Saisie
/// sécurisée relue avant chaque morceau.
func typeText(_ text: String) -> String {
    guard let source = CGEventSource(stateID: .privateState) else { return "failed" }
    if let tag { source.userData = tag }
    for chunk in chunks(of: text) {
        if IsSecureEventInputEnabled() { return "secure-input" }
        let units = Array(chunk.utf16)
        guard let down = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: true),
              let up = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: false) else { return "failed" }
        for event in [down, up] {
            event.flags = []
            if let tag { event.setIntegerValueField(.eventSourceUserData, value: tag) }
            event.keyboardSetUnicodeString(stringLength: units.count, unicodeString: units)
            event.post(tap: .cghidEventTap)
        }
        Thread.sleep(forTimeInterval: chunkPause)
    }
    return "written"
}

/// Une écriture à la fois, dans l'ordre reçu ; la lecture de l'entrée continue pendant la frappe.
let typingQueue = DispatchQueue(label: "vox-clavier.frappe")

func handle(_ line: String) {
    guard line.utf8.count <= maxCommandBytes,
          let object = try? JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any],
          object["type"] as? String == "type",
          let id = object["id"] as? Int, id >= 1,
          let text = object["text"] as? String else { return }
    typingQueue.async {
        write(["type": "typed", "id": id, "outcome": typeText(text)])
    }
}

func action(of type: CGEventType, _ event: CGEvent, code: Int64) -> String {
    switch type {
    case .keyUp: return "up"
    case .keyDown: return event.getIntegerValueField(.keyboardEventAutorepeat) == 1 ? "repeat" : "down"
    default:
        let raw = event.flags.rawValue
        if let sided = sidedFlags.first(where: { $0.code == code }) { return raw & sided.deviceBit != 0 ? "down" : "up" }
        if code == capsLockCode { return event.flags.contains(.maskAlphaShift) ? "down" : "up" }
        if code == fnCode { return event.flags.contains(.maskSecondaryFn) ? "down" : "up" }
        return "down"
    }
}

/// Le message « key » d'un événement : seul endroit où un événement du clavier devient une ligne du contrat.
func keyMessage(_ type: CGEventType, _ event: CGEvent) -> [String: Any] {
    let code = event.getIntegerValueField(.keyboardEventKeycode)
    let character: Any = type == .flagsChanged ? NSNull() : ((characterOf(code) as Any?) ?? NSNull())
    return [
        "type": "key",
        "action": action(of: type, event, code: code),
        "code": code,
        "character": character,
        "flags": flagNames(event.flags),
        // CGEventTimestamp est déjà en nanosecondes depuis le démarrage : aucune conversion.
        "time_ns": event.timestamp,
    ]
}

var machTap: CFMachPort?

let callback: CGEventTapCallBack = { _, type, event, _ in
    if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
        if let machTap { CGEvent.tapEnable(tap: machTap, enable: true) }
        return Unmanaged.passUnretained(event)
    }
    // Une frappe de ce programme (marquée) n'est jamais rapportée : elle reste dans le flux, l'écoute ne fait que se taire.
    if let tag, event.getIntegerValueField(.eventSourceUserData) == tag { return Unmanaged.passUnretained(event) }
    write(keyMessage(type, event))
    return Unmanaged.passUnretained(event)
}

let mask = CGEventMask(1 << CGEventType.keyDown.rawValue)
    | CGEventMask(1 << CGEventType.keyUp.rawValue)
    | CGEventMask(1 << CGEventType.flagsChanged.rawValue)
guard let tap = CGEvent.tapCreate(tap: .cgSessionEventTap, place: .headInsertEventTap, options: .listenOnly,
                                  eventsOfInterest: mask, callback: callback, userInfo: nil) else {
    FileHandle.standardError.write("vox-clavier : écoute du clavier impossible (autorisation accessibilité ?)\n".data(using: .utf8)!)
    exit(2)
}
machTap = tap
CFRunLoopAddSource(CFRunLoopGetMain(), CFMachPortCreateRunLoopSource(nil, tap, 0), .commonModes)
CGEvent.tapEnable(tap: tap, enable: true)

// Commandes lues ligne par ligne. La fin de l'entrée standard (application arrêtée ou plantée) fait quitter : jamais
// d'écoute orpheline.
Thread.detachNewThread {
    while let line = readLine(strippingNewline: true) { handle(line) }
    exit(0)
}

write(["type": "ready"])
CFRunLoopRun()
