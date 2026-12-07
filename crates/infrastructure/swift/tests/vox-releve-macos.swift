// Appui de test : lit directement auprès de macOS ce que les tests comparent aux adaptateurs de l'application.
// Usage :
//   vox-releve-macos langues            les identifiants (BCP 47) de SpeechTranscriber.supportedLocales, un par ligne ;
//   vox-releve-macos micro-par-defaut   l'identifiant (UID de CoreAudio) de l'appareil d'entrée par défaut, une ligne.
// Code 2 pour une autre commande ou si macOS ne répond pas.
import CoreAudio
import Foundation
import Speech

func defaultInputUID() -> String? {
    var address = AudioObjectPropertyAddress(
        mSelector: kAudioHardwarePropertyDefaultInputDevice, mScope: kAudioObjectPropertyScopeGlobal,
        mElement: kAudioObjectPropertyElementMain)
    var device = AudioDeviceID(0)
    var size = UInt32(MemoryLayout<AudioDeviceID>.size)
    guard AudioObjectGetPropertyData(AudioObjectID(kAudioObjectSystemObject), &address, 0, nil, &size, &device)
        == noErr, device != 0 else { return nil }
    address.mSelector = kAudioDevicePropertyDeviceUID
    var uid: Unmanaged<CFString>?
    size = UInt32(MemoryLayout<Unmanaged<CFString>?>.size)
    guard AudioObjectGetPropertyData(device, &address, 0, nil, &size, &uid) == noErr, let uid else { return nil }
    return uid.takeRetainedValue() as String
}

@main
struct VoxReleveMacos {
    static func main() async {
        switch CommandLine.arguments.dropFirst().first {
        case "langues":
            for locale in await SpeechTranscriber.supportedLocales { print(locale.identifier(.bcp47)) }
        case "micro-par-defaut":
            guard let uid = defaultInputUID() else { exit(2) }
            print(uid)
        default:
            exit(2)
        }
    }
}
