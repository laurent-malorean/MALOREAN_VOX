// Appui de test : programme d'aide qui active la saisie sécurisée sans être au premier plan (aucune fenêtre, aucune
// activation). Écrit « pret » une fois la saisie sécurisée active, puis la relâche à la fin de son entrée standard.
// Si le programme est tué, macOS relâche aussi sa saisie sécurisée.
import Carbon.HIToolbox
import Foundation

guard EnableSecureEventInput() == noErr, IsSecureEventInputEnabled() else {
    FileHandle.standardError.write("vox-saisie-securisee : saisie sécurisée impossible à activer\n".data(using: .utf8)!)
    exit(3)
}
print("pret")
fflush(stdout)
while readLine() != nil {}
DisableSecureEventInput()
exit(0)
