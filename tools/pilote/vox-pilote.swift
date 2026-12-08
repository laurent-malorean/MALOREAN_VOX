// Pilote des tests du niveau 4 : lit l'application construite comme un utilisateur la voit, par l'accessibilité
// (fenêtres, éléments, icône et menu), par le serveur de fenêtres (niveaux) et par AppKit (écrans, application au
// premier plan) ; simule un clic. Une commande par lancement, résultat en une ligne JSON sur la sortie standard.
// Les éléments sont cherchés par leur identifiant d'accessibilité (fixe, jamais traduit), jamais par leur nom.
// Coordonnées : celles de l'accessibilité et du serveur de fenêtres (origine en haut à gauche de l'écran principal).
// Les attentes sont bornées par la durée donnée en millisecondes ; aucune attente fixe.
//
// Commandes :
//   autorisations                               autorisations micro et accessibilité de ce processus
//   ecrans                                      cadres des écrans (principal en premier) et de leur zone visible
//   premier-plan                                application au premier plan et rôle de l'élément qui a le focus
//   element <pid> <identifiant>                 élément de l'application (fenêtres, puis icône de la barre des menus)
//   attendre <pid> <identifiant> present|absent <ms>
//   textes <pid> <identifiant>                  tous les textes (valeur, titre, description) sous un élément
//   elements <pid> <identifiant>                chaque élément sous un élément, dans l'ordre de lecture (rôle,
//                                               identifiant, nom : titre, sinon description, sinon valeur texte)
//   niveaux <pid>                               niveau et cadre de chaque fenêtre à l'écran de l'application
//   attendre-plein-ecran <pid> <ms>             une fenêtre de l'application en plein écran
//   attendre-ecoute-clavier <pid> <ms>          une interception du clavier active d'un programme lancé par <pid>
//   menu <pid> <identifiant-icone> <identifiant-element> [choisir]
//                                               ouvre le menu de l'icône, lit sa description et le libellé de
//                                               l'élément, puis le choisit ou referme le menu
//   menu <pid> <identifiant-icone> <identifiant-element> choisir <fois> <intervalle-ms>
//                                               comme ci-dessus, mais presse l'élément <fois> fois à <intervalle-ms>
//                                               d'intervalle (rythme du scénario) et rend le nombre de pressions
//                                               acceptées (« pressions »)
//   menu-clavier <pid> <identifiant-icone> <identifiant-element>
//                                               ouvre le menu de l'icône, presse la flèche bas jusqu'à l'élément,
//                                               puis Retour (événements Quartz) ; rend l'élément atteint
//   menu-elements <pid> <identifiant-icone>     ouvre le menu de l'icône, lit chacun de ses éléments dans l'ordre
//                                               (rôle, ou « separateur » ; titre ; identifiant ; équivalent
//                                               clavier), puis referme le menu
//   cliquer <x> <y> [<fois> <intervalle-ms>]    clic gauche simulé, une fois ou <fois> fois à <intervalle-ms>
//                                               d'intervalle (rythme du scénario, pas une attente de l'écran)
//   fenetres <pid>                              fenêtres de l'application (identifiant, titre, principale) et
//                                               l'identifiant de celle qui a le focus
//   focus <pid>                                 identifiant et rôle de l'élément de l'application qui a le focus
//   focaliser <pid> <identifiant>               donne le focus à l'élément, comme un clic dans un champ
//   ecrire-valeur <pid> <identifiant> <texte>   remplace la valeur de l'élément (contenu d'un champ de texte)
//   selection <pid> <identifiant>               texte sélectionné et plage de la sélection (début, longueur)
//   liste-ouverte <pid> <identifiant>           vrai si la liste (menu) de l'élément est ouverte
//   fermer <pid> <identifiant-fenetre>          appuie sur le bouton de fermeture de la fenêtre
//   ecouter-annonce <pid> <ms>                  suit les annonces d'accessibilité de l'application : écrit
//                                               {"pret":true} une fois à l'écoute, puis la première annonce entendue
//                                               (ou null au bout de <ms>)
import AppKit
import ApplicationServices
import AVFoundation
import CoreGraphics
import Darwin

func emit(_ object: [String: Any]) {
    guard let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys]),
          let text = String(data: data, encoding: .utf8) else { fail("résultat impossible à écrire en JSON") }
    print(text)
    fflush(stdout)
}

func fail(_ text: String) -> Never {
    FileHandle.standardError.write("vox-pilote : \(text)\n".data(using: .utf8)!)
    exit(3)
}

func now() -> Double { Date().timeIntervalSince1970 * 1000 }

/// Répète `test` toutes les 20 ms jusqu'à `ms` millisecondes ; rend la durée écoulée si le test a réussi.
func poll(_ ms: Double, _ test: () -> Bool) -> Double? {
    let start = now()
    while true {
        if test() { return now() - start }
        if now() - start >= ms { return nil }
        RunLoop.current.run(until: Date().addingTimeInterval(0.02))
    }
}

func number(_ text: String, _ what: String) -> Double {
    guard let value = Double(text) else { fail("\(what) illisible : \(text)") }
    return value
}

func pid(_ text: String) -> pid_t {
    guard let value = Int32(text) else { fail("numéro de processus illisible : \(text)") }
    return value
}

// MARK: accessibilité

func attribute(_ element: AXUIElement, _ name: String) -> AnyObject? {
    var value: AnyObject?
    guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
    return value
}

func children(_ element: AXUIElement) -> [AXUIElement] {
    (attribute(element, kAXChildrenAttribute) as? [AXUIElement]) ?? []
}

func text(_ element: AXUIElement, _ name: String) -> String? { attribute(element, name) as? String }

func frame(_ element: AXUIElement) -> CGRect? {
    guard let position = attribute(element, kAXPositionAttribute), let size = attribute(element, kAXSizeAttribute)
    else { return nil }
    var point = CGPoint.zero
    var extent = CGSize.zero
    // swiftlint:disable:next force_cast
    guard AXValueGetValue(position as! AXValue, .cgPoint, &point),
          AXValueGetValue(size as! AXValue, .cgSize, &extent) else { return nil }
    return CGRect(origin: point, size: extent)
}

func json(_ rect: CGRect?) -> Any {
    guard let rect else { return NSNull() }
    return ["x": rect.origin.x, "y": rect.origin.y, "largeur": rect.size.width, "hauteur": rect.size.height]
}

func value(_ element: AXUIElement) -> Any {
    switch attribute(element, kAXValueAttribute) {
    case let string as String: return string
    case let number as NSNumber: return number.doubleValue
    default: return NSNull()
    }
}

func find(_ root: AXUIElement, _ identifier: String, depth: Int = 0) -> AXUIElement? {
    if text(root, "AXIdentifier") == identifier { return root }
    guard depth < 40 else { return nil }
    for child in children(root) {
        if let found = find(child, identifier, depth: depth + 1) { return found }
    }
    return nil
}

func application(_ process: pid_t) -> AXUIElement {
    let element = AXUIElementCreateApplication(process)
    AXUIElementSetMessagingTimeout(element, 2)
    return element
}

/// Les fenêtres de l'application, puis les éléments de sa partie de la barre des menus (icône).
func roots(_ process: pid_t) -> [AXUIElement] {
    let app = application(process)
    let windows = (attribute(app, kAXWindowsAttribute) as? [AXUIElement]) ?? []
    // swiftlint:disable:next force_cast
    let extras = attribute(app, "AXExtrasMenuBar").map { children($0 as! AXUIElement) } ?? []
    return windows + extras
}

func element(_ process: pid_t, _ identifier: String) -> AXUIElement? {
    for root in roots(process) {
        if let found = find(root, identifier) { return found }
    }
    return nil
}

func describe(_ element: AXUIElement?) -> [String: Any] {
    guard let element else { return ["trouve": false] }
    return [
        "trouve": true,
        "role": text(element, kAXRoleAttribute) ?? NSNull(),
        "valeur": value(element),
        "titre": text(element, kAXTitleAttribute) ?? NSNull(),
        "description": text(element, kAXDescriptionAttribute) ?? NSNull(),
        "cadre": json(frame(element)),
    ]
}

func texts(_ element: AXUIElement, depth: Int = 0) -> [String] {
    var found = [kAXTitleAttribute, kAXDescriptionAttribute, kAXHelpAttribute].compactMap { text(element, $0) }
    if let string = attribute(element, kAXValueAttribute) as? String { found.append(string) }
    guard depth < 40 else { return found }
    return found + children(element).flatMap { texts($0, depth: depth + 1) }
}

/// Chaque élément sous `element`, en profondeur d'abord (ordre de lecture de l'accessibilité) : rôle, identifiant et
/// nom (titre, sinon description, sinon valeur texte ; vide s'il n'en a aucun).
func named(_ element: AXUIElement, depth: Int = 0) -> [[String: Any]] {
    guard depth < 40 else { return [] }
    return children(element).flatMap { child -> [[String: Any]] in
        let candidates: [String?] = [
            text(child, kAXTitleAttribute), text(child, kAXDescriptionAttribute), attribute(child, kAXValueAttribute) as? String,
        ]
        let name = candidates.compactMap { $0 }.first { !$0.isEmpty } ?? ""
        let entry: [String: Any] = [
            "role": text(child, kAXRoleAttribute) ?? NSNull(),
            "sous_role": text(child, kAXSubroleAttribute) ?? NSNull(),
            "profondeur": depth,
            "identifiant": text(child, "AXIdentifier") ?? NSNull(),
            "nom": name,
        ]
        return [entry] + named(child, depth: depth + 1)
    }
}

// MARK: commandes

func permissions() {
    let microphone: String
    switch AVCaptureDevice.authorizationStatus(for: .audio) {
    case .authorized: microphone = "accordee"
    case .notDetermined: microphone = "jamais-demandee"
    default: microphone = "refusee"
    }
    emit(["micro": microphone, "accessibilite": AXIsProcessTrusted()])
}

func screens() {
    guard let main = NSScreen.screens.first else { emit(["ecrans": []]); return }
    let height = main.frame.height
    func flipped(_ rect: CGRect) -> CGRect {
        CGRect(x: rect.origin.x, y: height - rect.origin.y - rect.height, width: rect.width, height: rect.height)
    }
    emit(["ecrans": NSScreen.screens.map { ["cadre": json(flipped($0.frame)), "visible": json(flipped($0.visibleFrame))] }])
}

func frontmost() {
    guard let front = NSWorkspace.shared.frontmostApplication else { emit(["pid": NSNull()]); return }
    let focused = attribute(application(front.processIdentifier), kAXFocusedUIElementAttribute)
    // swiftlint:disable:next force_cast
    let role = focused.flatMap { text($0 as! AXUIElement, kAXRoleAttribute) }
    emit(["pid": front.processIdentifier, "bundle": front.bundleIdentifier ?? NSNull(), "role_du_focus": role ?? NSNull()])
}

func levels(_ process: pid_t) {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    let windows = list.filter { ($0[kCGWindowOwnerPID as String] as? Int32) == process }.map { info -> [String: Any] in
        let bounds = (info[kCGWindowBounds as String] as? NSDictionary).flatMap { CGRect(dictionaryRepresentation: $0) }
        return ["niveau": info[kCGWindowLayer as String] as? Int ?? NSNull(), "cadre": json(bounds)]
    }
    emit(["fenetres": windows])
}

func parent(of process: pid_t) -> pid_t? {
    var info = kinfo_proc()
    var size = MemoryLayout<kinfo_proc>.stride
    var mib: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, process]
    guard sysctl(&mib, 4, &info, &size, nil, 0) == 0, size > 0 else { return nil }
    return info.kp_eproc.e_ppid
}

func keyboardTapOfChild(_ process: pid_t) -> Bool {
    var count: UInt32 = 0
    guard CGGetEventTapList(0, nil, &count) == .success, count > 0 else { return false }
    var taps = [CGEventTapInformation](repeating: CGEventTapInformation(), count: Int(count))
    guard CGGetEventTapList(count, &taps, &count) == .success else { return false }
    return taps.prefix(Int(count)).contains { $0.enabled && parent(of: $0.tappingProcess) == process }
}

func fullScreen(_ process: pid_t) -> Bool {
    let windows = (attribute(application(process), kAXWindowsAttribute) as? [AXUIElement]) ?? []
    return windows.contains { (attribute($0, "AXFullScreen") as? Bool) == true }
}

func menu(
    _ process: pid_t, icon identifier: String, item itemIdentifier: String, choose: Bool, times: Int = 1,
    intervalMs: Double = 0
) {
    guard let icon = element(process, identifier) else { emit(["trouve": false]); return }
    let description = text(icon, kAXDescriptionAttribute) ?? text(icon, kAXTitleAttribute)
    // Le menu s'ouvre dans une boucle de suivi de l'application : l'action ne répond qu'à sa fermeture. Une attente
    // courte laisse le menu ouvert, puis ses éléments se lisent.
    AXUIElementSetMessagingTimeout(icon, 0.5)
    _ = AXUIElementPerformAction(icon, kAXPressAction as CFString)
    AXUIElementSetMessagingTimeout(icon, 2)
    var item: AXUIElement?
    _ = poll(2000) {
        item = find(icon, itemIdentifier)
        return item != nil
    }
    guard let item else { emit(["trouve": true, "description": description ?? NSNull(), "libelle": NSNull()]); return }
    let label = text(item, kAXTitleAttribute)
    var pressed = 0
    if choose {
        for index in 0..<times {
            if index > 0 { usleep(useconds_t(intervalMs * 1000)) }
            if AXUIElementPerformAction(item, kAXPressAction as CFString) == .success { pressed += 1 }
        }
    } else if let opened = children(icon).first(where: { text($0, kAXRoleAttribute) == kAXMenuRole }) {
        _ = AXUIElementPerformAction(opened, kAXCancelAction as CFString)
    }
    emit([
        "trouve": true, "description": description ?? NSNull(), "libelle": label ?? NSNull(),
        "pressions": pressed,
    ])
}

/// Presse une touche (code de touche virtuel) : appui puis relâchement, comme au clavier.
func pressKey(_ code: CGKeyCode) {
    for down in [true, false] {
        guard let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)
        else { fail("frappe impossible") }
        event.post(tap: .cghidEventTap)
    }
}

/// Ouvre le menu de l'icône et le parcourt au clavier jusqu'à l'élément, puis valide par Retour. Les séparateurs
/// ne comptent pas : la flèche bas passe d'un élément à l'autre.
func menuByKeyboard(_ process: pid_t, icon identifier: String, item itemIdentifier: String) {
    guard let icon = element(process, identifier) else { emit(["trouve": false]); return }
    AXUIElementSetMessagingTimeout(icon, 0.5)
    _ = AXUIElementPerformAction(icon, kAXPressAction as CFString)
    AXUIElementSetMessagingTimeout(icon, 2)
    var opened: AXUIElement?
    _ = poll(2000) {
        opened = children(icon).first { text($0, kAXRoleAttribute) == kAXMenuRole }
        return opened.map { !children($0).isEmpty } ?? false
    }
    guard let opened else { emit(["trouve": true, "atteint": NSNull()]); return }
    let items = children(opened).filter { entry in
        !(text(entry, kAXTitleAttribute) ?? "").isEmpty
    }
    guard let index = items.firstIndex(where: { text($0, "AXIdentifier") == itemIdentifier }) else {
        _ = AXUIElementPerformAction(opened, kAXCancelAction as CFString)
        emit(["trouve": true, "atteint": NSNull()])
        return
    }
    for _ in 0...index {
        pressKey(125)
        usleep(80_000)
    }
    pressKey(36)
    emit(["trouve": true, "atteint": itemIdentifier])
}

/// Un élément du menu tel que le lit l'accessibilité. Un séparateur est un élément de menu sans titre ni identifiant.
func menuEntry(_ item: AXUIElement) -> [String: Any] {
    let role = text(item, kAXRoleAttribute)
    let title = text(item, kAXTitleAttribute).flatMap { $0.isEmpty ? nil : $0 }
    let identifier = text(item, "AXIdentifier").flatMap { $0.isEmpty ? nil : $0 }
    let shortcut = text(item, kAXMenuItemCmdCharAttribute).flatMap { $0.isEmpty ? nil : $0 }
    let separator = role == kAXMenuItemRole && title == nil && identifier == nil
    return [
        "role": separator ? "separateur" : (role.map { $0 as Any } ?? NSNull()),
        "titre": title ?? NSNull(),
        "identifiant": identifier ?? NSNull(),
        "raccourci": shortcut ?? NSNull(),
    ]
}

func menuEntries(_ process: pid_t, icon identifier: String) {
    guard let icon = element(process, identifier) else { emit(["trouve": false, "elements": []]); return }
    // Comme `menu` : l'action ne répond qu'à la fermeture du menu, une attente courte le laisse ouvert.
    AXUIElementSetMessagingTimeout(icon, 0.5)
    _ = AXUIElementPerformAction(icon, kAXPressAction as CFString)
    AXUIElementSetMessagingTimeout(icon, 2)
    var opened: AXUIElement?
    _ = poll(2000) {
        opened = children(icon).first { text($0, kAXRoleAttribute) == kAXMenuRole }
        return opened.map { !children($0).isEmpty } ?? false
    }
    guard let opened else { emit(["trouve": true, "elements": []]); return }
    let entries = children(opened).map(menuEntry)
    _ = AXUIElementPerformAction(opened, kAXCancelAction as CFString)
    emit(["trouve": true, "elements": entries])
}

func click(_ x: Double, _ y: Double, times: Int = 1, intervalMs: Double = 0) {
    let point = CGPoint(x: x, y: y)
    for index in 0..<times {
        if index > 0 { usleep(useconds_t(intervalMs * 1000)) }
        for type in [CGEventType.leftMouseDown, .leftMouseUp] {
            guard let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)
            else { fail("clic impossible") }
            event.post(tap: .cghidEventTap)
        }
    }
    emit(["fait": true])
}

/// La première annonce d'accessibilité reçue (texte de la clé `AXAnnouncementKey`), posée par le rappel de
/// l'observateur ; `nil` tant qu'aucune n'est arrivée.
var heard: String?

func announcement(_ process: pid_t, _ ms: Double) {
    var created: AXObserver?
    let made = AXObserverCreateWithInfoCallback(process, { _, _, _, info, _ in
        heard = (info as NSDictionary)[kAXAnnouncementKey as String] as? String ?? ""
    }, &created)
    guard made == .success, let observer = created else { fail("observateur d'accessibilité impossible à créer") }
    let followed = AXObserverAddNotification(
        observer, application(process), kAXAnnouncementRequestedNotification as CFString, nil)
    guard followed == .success else { fail("annonces de l'application impossibles à suivre : \(followed.rawValue)") }
    CFRunLoopAddSource(CFRunLoopGetCurrent(), AXObserverGetRunLoopSource(observer), .defaultMode)
    emit(["pret": true])
    let elapsed = poll(ms) { heard != nil }
    emit(["annonce": heard ?? NSNull(), "apres_ms": elapsed ?? NSNull()])
}

func windows(_ process: pid_t) {
    let app = application(process)
    let list = (attribute(app, kAXWindowsAttribute) as? [AXUIElement]) ?? []
    // swiftlint:disable:next force_cast
    let focused = attribute(app, kAXFocusedWindowAttribute).map { $0 as! AXUIElement }
    emit([
        "fenetres": list.map { window -> [String: Any] in
            [
                "identifiant": text(window, "AXIdentifier") ?? NSNull(),
                "titre": text(window, kAXTitleAttribute) ?? NSNull(),
                "principale": (attribute(window, kAXMainAttribute) as? Bool) ?? false,
            ]
        },
        "fenetre_au_focus": focused.flatMap { text($0, "AXIdentifier") } ?? NSNull(),
    ])
}

func focus(_ process: pid_t) {
    // swiftlint:disable:next force_cast
    let focused = attribute(application(process), kAXFocusedUIElementAttribute).map { $0 as! AXUIElement }
    emit([
        "identifiant": focused.flatMap { text($0, "AXIdentifier") } ?? NSNull(),
        "role": focused.flatMap { text($0, kAXRoleAttribute) } ?? NSNull(),
    ])
}

func set(_ process: pid_t, _ identifier: String, _ name: String, _ newValue: CFTypeRef) {
    guard let found = element(process, identifier) else { emit(["trouve": false, "fait": false]); return }
    let status = AXUIElementSetAttributeValue(found, name as CFString, newValue)
    emit(["trouve": true, "fait": status == .success])
}

func selection(_ process: pid_t, _ identifier: String) {
    guard let found = element(process, identifier) else { emit(["trouve": false]); return }
    var range = CFRange(location: 0, length: 0)
    // swiftlint:disable:next force_cast
    let read = attribute(found, kAXSelectedTextRangeAttribute).map { AXValueGetValue($0 as! AXValue, .cfRange, &range) }
    emit([
        "trouve": true,
        "texte_selectionne": text(found, kAXSelectedTextAttribute) ?? NSNull(),
        "debut": read == true ? range.location : NSNull(),
        "longueur": read == true ? range.length : NSNull(),
    ])
}

func listOpen(_ process: pid_t, _ identifier: String) {
    guard let found = element(process, identifier) else { emit(["trouve": false, "ouverte": false]); return }
    let open = children(found).contains { text($0, kAXRoleAttribute) == kAXMenuRole }
    emit(["trouve": true, "ouverte": open])
}

func close(_ process: pid_t, _ identifier: String) {
    guard let window = element(process, identifier) else { emit(["trouve": false, "fait": false]); return }
    // swiftlint:disable:next force_cast
    guard let button = attribute(window, kAXCloseButtonAttribute).map({ $0 as! AXUIElement }) else {
        emit(["trouve": true, "fait": false]); return
    }
    emit(["trouve": true, "fait": AXUIElementPerformAction(button, kAXPressAction as CFString) == .success])
}

func waited(_ elapsed: Double?) -> [String: Any] {
    ["atteint": elapsed != nil, "apres_ms": elapsed ?? NSNull()]
}

// MARK: lancement

let args = Array(CommandLine.arguments.dropFirst())
guard let command = args.first else { fail("commande attendue (voir l'en-tête de vox-pilote.swift)") }
if !["autorisations", "ecrans"].contains(command) && !AXIsProcessTrusted() {
    fail("autorisation accessibilité absente : lancer par scripts/lanceur-de-tests.sh")
}
switch (command, args.count) {
case ("autorisations", 1): permissions()
case ("ecrans", 1): screens()
case ("premier-plan", 1): frontmost()
case ("element", 3): emit(describe(element(pid(args[1]), args[2])))
case ("attendre", 5):
    let process = pid(args[1])
    let present = args[3] == "present"
    guard present || args[3] == "absent" else { fail("present ou absent attendu : \(args[3])") }
    emit(waited(poll(number(args[4], "durée")) { (element(process, args[2]) != nil) == present }))
case ("textes", 3):
    guard let root = element(pid(args[1]), args[2]) else { emit(["trouve": false, "textes": []]); break }
    emit(["trouve": true, "textes": texts(root)])
case ("elements", 3):
    guard let root = element(pid(args[1]), args[2]) else { emit(["trouve": false, "elements": []]); break }
    emit(["trouve": true, "elements": named(root)])
case ("niveaux", 2): levels(pid(args[1]))
case ("attendre-plein-ecran", 3):
    let process = pid(args[1])
    emit(waited(poll(number(args[2], "durée")) { fullScreen(process) }))
case ("attendre-ecoute-clavier", 3):
    let process = pid(args[1])
    emit(waited(poll(number(args[2], "durée")) { keyboardTapOfChild(process) }))
case ("menu", 4), ("menu", 5):
    guard args.count == 4 || args[4] == "choisir" else { fail("choisir attendu : \(args[4])") }
    menu(pid(args[1]), icon: args[2], item: args[3], choose: args.count == 5)
case ("menu", 7):
    guard args[4] == "choisir", let times = Int(args[5]), times >= 1 else { fail("choisir <fois> attendu") }
    menu(pid(args[1]), icon: args[2], item: args[3], choose: true, times: times, intervalMs: number(args[6], "intervalle"))
case ("menu-clavier", 4): menuByKeyboard(pid(args[1]), icon: args[2], item: args[3])
case ("menu-elements", 3): menuEntries(pid(args[1]), icon: args[2])
case ("ecouter-annonce", 3): announcement(pid(args[1]), number(args[2], "durée"))
case ("cliquer", 3): click(number(args[1], "x"), number(args[2], "y"))
case ("cliquer", 5):
    guard let times = Int(args[3]), times >= 1 else { fail("nombre de clics illisible : \(args[3])") }
    click(number(args[1], "x"), number(args[2], "y"), times: times, intervalMs: number(args[4], "intervalle"))
case ("fenetres", 2): windows(pid(args[1]))
case ("focus", 2): focus(pid(args[1]))
case ("focaliser", 3): set(pid(args[1]), args[2], kAXFocusedAttribute, kCFBooleanTrue)
case ("ecrire-valeur", 4): set(pid(args[1]), args[2], kAXValueAttribute, args[3] as CFString)
case ("selection", 3): selection(pid(args[1]), args[2])
case ("liste-ouverte", 3): listOpen(pid(args[1]), args[2])
case ("fermer", 3): close(pid(args[1]), args[2])
default: fail("commande inconnue ou arguments en trop : \(args.joined(separator: " "))")
}
exit(0)
