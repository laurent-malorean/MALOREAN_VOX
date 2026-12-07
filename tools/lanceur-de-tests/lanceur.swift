// Lanceur de tests de MALOREAN_VOX : petite application autorisée une fois pour l'accessibilité et jamais
// reconstruite. Le programme qu'elle lance hérite de son autorisation (tests des niveaux 3 et 4).
// Usage :
//   LanceurDeTests --demander               demande l'autorisation (une fois) ; 0 si accordée, 77 sinon (15 min).
//   LanceurDeTests <programme> [arguments…]  lance le programme et rend son code ; 77 sans autorisation, sans la
//                                            demander.
// Elle ne connaît ni Rust ni les tests : rien ne doit obliger à la reconstruire.
import ApplicationServices
import Foundation

let notTrusted: Int32 = 77

func say(_ text: String) { print("lanceur de tests : \(text)"); fflush(stdout) }

let arguments = Array(CommandLine.arguments.dropFirst())
if arguments == ["--demander"] {
    let prompt = kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String
    var trusted = AXIsProcessTrustedWithOptions([prompt: true] as CFDictionary)
    let deadline = Date().addingTimeInterval(900)
    while !trusted && Date() < deadline {
        Thread.sleep(forTimeInterval: 1)
        trusted = AXIsProcessTrusted()
    }
    say(trusted ? "autorisation accessibilité accordée" : "autorisation accessibilité non accordée")
    exit(trusted ? 0 : notTrusted)
}
guard let program = arguments.first else {
    say("usage : LanceurDeTests --demander | <programme> [arguments…]")
    exit(2)
}
guard AXIsProcessTrusted() else {
    say("autorisation accessibilité non accordée ; l'autoriser une fois : scripts/lanceur-de-tests.sh --installer")
    exit(notTrusted)
}
let process = Process()
process.executableURL = URL(fileURLWithPath: program)
process.arguments = Array(arguments.dropFirst())
do {
    try process.run()
} catch {
    say("lancement impossible de \(program) : \(error)")
    exit(1)
}
process.waitUntilExit()
exit(process.terminationStatus)
