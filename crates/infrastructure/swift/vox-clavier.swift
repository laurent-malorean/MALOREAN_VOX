// vox-clavier : écoute du clavier de tout le Mac pour MALOREAN_VOX.
// Écrit sur sa sortie standard une ligne JSON par message (contrat : crates/infrastructure/src/keyboard/contract.rs) :
//   {"type":"ready"} une fois, quand l'écoute est installée et active ;
//   {"type":"key","action":"down"|"up"|"repeat","code":…,"character":…|null,"flags":[…],"time_ns":…} par événement.
// Ne mesure aucune durée et ne décide rien : il transmet chaque événement avec son heure.
// Quitte à la fin de son entrée standard (code 0) ; code 2 si l'écoute ne peut pas être installée.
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

/// Unités de l'heure des événements → nanosecondes (sur Apple silicon, l'heure est en unités de mach_absolute_time).
var timebase = mach_timebase_info_data_t()
mach_timebase_info(&timebase)
func nanoseconds(_ timestamp: CGEventTimestamp) -> UInt64 {
    let (product, overflow) = timestamp.multipliedReportingOverflow(by: UInt64(timebase.numer))
    return overflow ? timestamp / UInt64(timebase.denom) * UInt64(timebase.numer) : product / UInt64(timebase.denom)
}

func write(_ message: [String: Any]) {
    guard let data = try? JSONSerialization.data(withJSONObject: message, options: [.sortedKeys]),
          let line = String(data: data, encoding: .utf8) else { return }
    print(line)
    fflush(stdout)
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

var machTap: CFMachPort?

let callback: CGEventTapCallBack = { _, type, event, _ in
    if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
        if let machTap { CGEvent.tapEnable(tap: machTap, enable: true) }
        return Unmanaged.passUnretained(event)
    }
    let code = event.getIntegerValueField(.keyboardEventKeycode)
    let character: Any = type == .flagsChanged ? NSNull() : ((characterOf(code) as Any?) ?? NSNull())
    write([
        "type": "key",
        "action": action(of: type, event, code: code),
        "code": code,
        "character": character,
        "flags": flagNames(event.flags),
        "time_ns": nanoseconds(event.timestamp),
    ])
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

// La fin de l'entrée standard (application arrêtée ou plantée) fait quitter : jamais d'écoute orpheline.
Thread.detachNewThread {
    _ = FileHandle.standardInput.readDataToEndOfFile()
    exit(0)
}

write(["type": "ready"])
CFRunLoopRun()
