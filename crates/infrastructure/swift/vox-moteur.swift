// vox-moteur : moteur de dictée de MALOREAN_VOX. SpeechAnalyzer d'Apple (macOS 26) écoute le micro et transcrit
// sur le Mac. Le son n'est ni envoyé ni écrit sur le disque : seul le texte reconnu sort (règle
// `dictee.son-reste-sur-le-mac`).
//
// Repris de MALOREAN_NOTES (crates/infrastructure/swift/voice.swift, https://github.com/laurent-malorean/MALOREAN_NOTES),
// sous licence AGPL-3.0-or-later, comme ce projet. Adapté au contrat de MALOREAN_VOX : clé `type`, événements
// `no-microphone`, `preparation-failed`, `microphone-opened`, options `--microphone` et `--audio-file`, commande
// `microphones` ; commande `listen` seulement pour la dictée.
//
// Contrat (source unique : crates/infrastructure/src/engine/contract.rs) :
//   vox-moteur listen [--language <identifiant>] [--microphone <identifiant>] [--audio-file <chemin>]
//     Arrêt : une ligne `stop` sur l'entrée, ou sa fermeture. Sans `--language` : la langue du Mac (première langue
//     préférée que macOS sait transcrire, sinon en-US). Sans `--microphone` : le micro par défaut de macOS.
//     `--audio-file` : le fichier est écouté à la place du micro, au rythme réel, puis l'écoute reste ouverte (du
//     silence) jusqu'à l'ordre d'arrêt ; aucun micro n'est ouvert ni demandé (couture des tests).
//     Une ligne JSON par message : {"type":"preparing"} {"type":"preparation-failed"} {"type":"no-microphone"}
//     {"type":"microphone-opened","id":"…"} {"type":"listening"} {"type":"provisional","text":"…"}
//     {"type":"fixed","text":"…"} {"type":"level","value":0.3} {"type":"failed","reason":"…"}
//     {"type":"ended"} (toujours le dernier, même après un échec).
//   vox-moteur microphones
//     Une ligne {"microphones":[{"id":"…","name":"…"}…]} : les micros branchés, puis fin.
//   vox-moteur languages
//     Une ligne {"languages":[{"id":"fr-FR","name":"Français (France)"}…]} : les langues que macOS sait transcrire
//     (SpeechTranscriber.supportedLocales), nommées dans leur propre langue, première lettre en capitale, puis fin.
//   Toute autre commande : rien sur la sortie, code 2.
//
// Ce programme ne décide de rien d'autre : texte provisoire à l'arrêt, silence de trente secondes, messages et
// délais sont dans l'application.

import AudioToolbox
import AVFoundation
import CoreAudio
import Foundation
import Speech

let output = NSLock()

/// Écrit une ligne JSON sur la sortie, d'un seul tenant (plusieurs fils écrivent), aussitôt vidée.
func send(_ object: [String: Any]) {
    guard let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
    else { return }
    output.lock()
    FileHandle.standardOutput.write(data + Data([0x0A]))
    output.unlock()
}

func event(_ type: String, _ fields: [String: Any] = [:]) {
    send(fields.merging(["type": type]) { _, new in new })
}

// MARK: - Micros (CoreAudio)

func globalAddress(_ selector: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress(
        mSelector: selector, mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
}

/// Une propriété texte d'un objet de CoreAudio (identifiant, nom).
func stringProperty(_ object: AudioObjectID, _ selector: AudioObjectPropertySelector) -> String? {
    var address = globalAddress(selector)
    var value: Unmanaged<CFString>?
    var size = UInt32(MemoryLayout<Unmanaged<CFString>?>.size)
    guard AudioObjectGetPropertyData(object, &address, 0, nil, &size, &value) == noErr, let value else {
        return nil
    }
    return value.takeRetainedValue() as String
}

/// Vrai si l'appareil a au moins un flux d'entrée.
func hasInput(_ device: AudioDeviceID) -> Bool {
    var address = AudioObjectPropertyAddress(
        mSelector: kAudioDevicePropertyStreams, mScope: kAudioObjectPropertyScopeInput,
        mElement: kAudioObjectPropertyElementMain)
    var size: UInt32 = 0
    return AudioObjectGetPropertyDataSize(device, &address, 0, nil, &size) == noErr && size > 0
}

/// Les micros branchés : identifiant (UID de CoreAudio) et nom.
func inputDevices() -> [(id: String, name: String)] {
    var address = globalAddress(kAudioHardwarePropertyDevices)
    let system = AudioObjectID(kAudioObjectSystemObject)
    var size: UInt32 = 0
    guard AudioObjectGetPropertyDataSize(system, &address, 0, nil, &size) == noErr else { return [] }
    var devices = [AudioDeviceID](repeating: 0, count: Int(size) / MemoryLayout<AudioDeviceID>.size)
    guard AudioObjectGetPropertyData(system, &address, 0, nil, &size, &devices) == noErr else { return [] }
    return devices.filter(hasInput).compactMap { device in
        guard let id = stringProperty(device, kAudioDevicePropertyDeviceUID) else { return nil }
        return (id, stringProperty(device, kAudioObjectPropertyName) ?? id)
    }
}

/// L'identifiant du micro par défaut de macOS.
func defaultInputID() -> String? {
    var address = globalAddress(kAudioHardwarePropertyDefaultInputDevice)
    var device = AudioDeviceID(0)
    var size = UInt32(MemoryLayout<AudioDeviceID>.size)
    guard
        AudioObjectGetPropertyData(AudioObjectID(kAudioObjectSystemObject), &address, 0, nil, &size, &device)
            == noErr, device != 0
    else { return nil }
    return stringProperty(device, kAudioDevicePropertyDeviceUID)
}

func listMicrophones() {
    send(["microphones": inputDevices().map { ["id": $0.id, "name": $0.name] }])
}

// MARK: - Langues transcrites

/// Le nom d'une langue dans sa propre langue, première lettre en capitale ; l'identifiant s'il n'a pas de nom.
func ownName(_ id: String) -> String {
    let name = Locale(identifier: id).localizedString(forIdentifier: id) ?? id
    return name.prefix(1).uppercased() + name.dropFirst()
}

func listLanguages() async {
    let ids = await SpeechTranscriber.supportedLocales.map(identifier)
    send(["languages": ids.map { ["id": $0, "name": ownName($0)] }])
}

// MARK: - Options de `listen`

struct ListenOptions {
    var language: String?
    var microphone: String?
    var audioFile: String?

    /// Les options lues ; `nil` pour une option inconnue ou sans valeur.
    init?(_ arguments: ArraySlice<String>) {
        var rest = arguments
        while let option = rest.popFirst() {
            guard let value = rest.popFirst() else { return nil }
            switch option {
            case "--language": language = value
            case "--microphone": microphone = value
            case "--audio-file": audioFile = value
            default: return nil
            }
        }
    }
}

// MARK: - Langue

/// L'identifiant d'une langue, tel que l'application le garde (`fr-FR`).
func identifier(_ locale: Locale) -> String {
    locale.identifier(.bcp47)
}

/// La langue demandée, ou, sans nom, la langue du Mac : la première des langues préférées que macOS sait
/// transcrire, sinon en-US.
func language(_ name: String?) async -> Locale? {
    let candidates = name.map { [$0] } ?? (Locale.preferredLanguages + ["en-US"])
    for candidate in candidates {
        if let locale = await SpeechTranscriber.supportedLocale(equivalentTo: Locale(identifier: candidate)) {
            return locale
        }
    }
    return nil
}

/// Télécharge le modèle de la langue s'il manque ; rend la raison de l'échec sinon.
func prepare(_ transcriber: SpeechTranscriber) async -> String? {
    do {
        if let request = try await AssetInventory.assetInstallationRequest(supporting: [transcriber]) {
            try await request.downloadAndInstall()
        }
        return nil
    } catch {
        return "languageDownload"
    }
}

// MARK: - Son

/// Le son sur son chemin vers l'analyseur. La source (micro ou fichier) s'ouvre tout de suite, pendant que le
/// modèle se prépare : ce qui est dit entre-temps attend ici, puis part à l'analyseur dès qu'il est prêt, dans
/// l'ordre et sans rien perdre. C'est aussi lui qui annonce « listening », une fois la source ouverte et le modèle
/// prêt à servir.
final class Feed: @unchecked Sendable {
    private let lock = NSLock()
    private let announce: () -> Void
    private let measure: (AVAudioPCMBuffer) -> Void
    private var backlog: [AVAudioPCMBuffer] = []
    private var deliver: ((AVAudioPCMBuffer) -> Void)?
    private var keeping = true
    private var captured = false
    private var cleared = false
    private var announced = false
    private var sourceFormat: AVAudioFormat?

    /// `announce` : dire « listening » ; `measure` : le niveau d'un tampon, appelé une fois l'écoute annoncée.
    init(announce: @escaping () -> Void, measure: @escaping (AVAudioPCMBuffer) -> Void) {
        self.announce = announce
        self.measure = measure
    }

    var format: AVAudioFormat? {
        lock.lock()
        defer { lock.unlock() }
        return sourceFormat
    }

    func setFormat(_ format: AVAudioFormat) {
        lock.lock()
        sourceFormat = format
        lock.unlock()
    }

    /// Un tampon sorti de la source : il est annoncé, mesuré, puis gardé ou envoyé.
    func receive(_ buffer: AVAudioPCMBuffer) {
        lock.lock()
        defer { lock.unlock() }
        captured = true
        announceIfReady()
        if announced { measure(buffer) }
        if let deliver {
            deliver(buffer)
        } else if keeping, let copy = Feed.copy(of: buffer) {
            backlog.append(copy)
        }
    }

    /// La source est ouverte : tout ce qu'elle capte à partir d'ici est gardé ou envoyé.
    func sourceStarted() {
        lock.lock()
        captured = true
        announceIfReady()
        lock.unlock()
    }

    /// Le modèle se télécharge : ce qui est dit pendant ce temps n'est pas gardé.
    func pauseKeeping() {
        lock.lock()
        keeping = false
        backlog.removeAll()
        lock.unlock()
    }

    func resumeKeeping() {
        lock.lock()
        keeping = true
        lock.unlock()
    }

    /// Le modèle est prêt à servir : « listening » peut sortir.
    func clearToAnnounce() {
        lock.lock()
        cleared = true
        announceIfReady()
        lock.unlock()
    }

    /// L'analyseur est prêt : ce qui attendait lui est envoyé dans l'ordre, puis le son passe directement.
    func open(deliver target: @escaping (AVAudioPCMBuffer) -> Void) {
        lock.lock()
        defer { lock.unlock() }
        for buffer in backlog { target(buffer) }
        backlog.removeAll()
        deliver = target
    }

    private func announceIfReady() {
        guard captured, cleared, !announced else { return }
        announced = true
        announce()
    }

    /// Une copie du tampon : la source peut réutiliser le sien pendant qu'il attend ici.
    private static func copy(of buffer: AVAudioPCMBuffer) -> AVAudioPCMBuffer? {
        guard let copy = AVAudioPCMBuffer(pcmFormat: buffer.format, frameCapacity: buffer.frameLength),
            let source = buffer.floatChannelData, let target = copy.floatChannelData
        else { return nil }
        copy.frameLength = buffer.frameLength
        for channel in 0..<Int(buffer.format.channelCount) {
            target[channel].update(from: source[channel], count: Int(buffer.frameLength))
        }
        return copy
    }
}

/// Le tampon converti au format de l'analyseur ; rien si la conversion échoue.
func convert(
    _ buffer: AVAudioPCMBuffer, with converter: AVAudioConverter, to format: AVAudioFormat
) -> AVAudioPCMBuffer? {
    let ratio = format.sampleRate / buffer.format.sampleRate
    let capacity = AVAudioFrameCount(Double(buffer.frameLength) * ratio) + 1
    guard let converted = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: capacity) else {
        return nil
    }
    var delivered = false
    var error: NSError?
    converter.convert(to: converted, error: &error) { _, status in
        if delivered {
            status.pointee = .noDataNow
            return nil
        }
        delivered = true
        status.pointee = .haveData
        return buffer
    }
    return error == nil && converted.frameLength > 0 ? converted : nil
}

/// Dit le niveau sonore du tampon, de 0 à 1 (échelle en décibels), au plus dix fois par seconde.
final class Gauge: @unchecked Sendable {
    let lock = NSLock()
    var last = Date.distantPast
}

let gauge = Gauge()

func levelEvent(_ buffer: AVAudioPCMBuffer) {
    gauge.lock.lock()
    defer { gauge.lock.unlock() }
    guard Date().timeIntervalSince(gauge.last) > 0.1, let channel = buffer.floatChannelData?[0]
    else { return }
    gauge.last = Date()
    let count = Int(buffer.frameLength)
    var sum: Float = 0
    for index in 0..<count { sum += channel[index] * channel[index] }
    let rms = count > 0 ? (sum / Float(count)).squareRoot() : 0
    let decibels = 20 * log10(max(rms, 0.00001))
    let value = min(1, max(0, (decibels + 50) / 50))
    event("level", ["value": (Double(value) * 100).rounded() / 100])
}

/// Un fichier audio écouté à la place du micro (couture des tests) : poussé au rythme réel, par tranches de
/// 100 ms, puis du silence jusqu'à l'arrêt, pour que le niveau et le silence gardent leur sens.
final class AudioFileSource: @unchecked Sendable {
    private let file: AVAudioFile
    private let lock = NSLock()
    private var running = true

    init?(path: String) {
        guard let file = try? AVAudioFile(forReading: URL(fileURLWithPath: path)) else { return nil }
        self.file = file
    }

    var format: AVAudioFormat { file.processingFormat }

    private var isRunning: Bool {
        lock.lock()
        defer { lock.unlock() }
        return running
    }

    func start(into feed: Feed) {
        let format = format
        let frames = AVAudioFrameCount(max(1, format.sampleRate / 10))
        feed.sourceStarted()
        Thread.detachNewThread { [self] in
            let start = Date()
            var elapsed = 0.0
            var ended = false
            while isRunning, let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: frames) {
                if !ended {
                    // Fin du fichier ou lecture impossible : la suite n'est que du silence.
                    ended = (try? file.read(into: buffer, frameCount: frames)) == nil || buffer.frameLength == 0
                }
                if ended { silence(buffer, frames) }
                feed.receive(buffer)
                elapsed += Double(buffer.frameLength) / format.sampleRate
                Thread.sleep(until: start.addingTimeInterval(elapsed))
            }
        }
    }

    private func silence(_ buffer: AVAudioPCMBuffer, _ frames: AVAudioFrameCount) {
        buffer.frameLength = frames
        guard let channels = buffer.floatChannelData else { return }
        for channel in 0..<Int(buffer.format.channelCount) {
            channels[channel].update(repeating: 0, count: Int(frames))
        }
    }

    func stop() {
        lock.lock()
        running = false
        lock.unlock()
    }
}

/// Ce que la préparation du modèle rend : de quoi analyser.
struct Recognition {
    let transcriber: SpeechTranscriber
    let analyzer: SpeechAnalyzer
    let format: AVAudioFormat
    let input: AsyncStream<AnalyzerInput>.Continuation
}

/// Ce que le micro demande à la file audio : 16 kHz, flottants, un tampon de 40 ms (640 trames).
enum Microphone {
    static let sampleRate = 16_000.0
    static let buffers = 3
    static let bufferBytes: UInt32 = 640 * 4
}

/// Une écoute : la source (micro ou fichier) vers l'analyseur, les résultats vers la sortie.
final class Listener: @unchecked Sendable {
    private let options: ListenOptions
    private var queue: AudioQueueRef?
    private var file: AudioFileSource?
    private var microphoneWatch: AudioObjectPropertyListenerBlock?
    private var watchedProperty: AudioObjectPropertySelector = kAudioHardwarePropertyDefaultInputDevice
    private let stopped = AsyncStream<Void>.makeStream()
    private let feed = Feed(announce: { event("listening") }, measure: levelEvent)

    init(_ options: ListenOptions) {
        self.options = options
    }

    /// Demande l'arrêt, d'où que ce soit (ordre d'arrêt, entrée fermée, échec du moteur).
    func stop() { stopped.continuation.yield() }

    /// Échoue pour cette raison : dit pourquoi, puis arrête.
    func fail(_ reason: String) {
        event("failed", ["reason": reason])
        stop()
    }

    /// L'accès au micro (demandé à macOS la première fois) ; rend la raison du refus.
    private func microphoneAccess() async -> String? {
        var status = AVCaptureDevice.authorizationStatus(for: .audio)
        if status == .notDetermined {
            _ = await AVCaptureDevice.requestAccess(for: .audio)
            status = AVCaptureDevice.authorizationStatus(for: .audio)
        }
        return status == .authorized ? nil : "accessDenied"
    }

    /// Crée la file d'entrée audio sur le micro choisi, ou celui de macOS. Rend la raison de l'échec.
    private func createQueue() -> String? {
        var description = AudioStreamBasicDescription(
            mSampleRate: Microphone.sampleRate, mFormatID: kAudioFormatLinearPCM,
            mFormatFlags: kLinearPCMFormatFlagIsFloat | kLinearPCMFormatFlagIsPacked,
            mBytesPerPacket: 4, mFramesPerPacket: 1, mBytesPerFrame: 4, mChannelsPerFrame: 1,
            mBitsPerChannel: 32, mReserved: 0)
        guard
            let format = AVAudioFormat(
                commonFormat: .pcmFormatFloat32, sampleRate: Microphone.sampleRate, channels: 1,
                interleaved: false)
        else { return "noMicrophone" }
        var created: AudioQueueRef?
        let status = AudioQueueNewInputWithDispatchQueue(
            &created, &description, 0, DispatchQueue(label: "vox-moteur.micro")
        ) { [feed] queue, buffer, _, _, _ in
            let frames = AVAudioFrameCount(buffer.pointee.mAudioDataByteSize) / 4
            if frames > 0, let copy = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: frames),
                let channel = copy.floatChannelData
            {
                copy.frameLength = frames
                channel[0].update(
                    from: buffer.pointee.mAudioData.assumingMemoryBound(to: Float.self), count: Int(frames))
                feed.receive(copy)
            }
            AudioQueueEnqueueBuffer(queue, buffer, 0, nil)
        }
        guard status == noErr, let created else { return "noMicrophone" }
        queue = created
        if let chosen = options.microphone {
            var device = chosen as CFString
            let size = UInt32(MemoryLayout<CFString>.size)
            let status = withUnsafeMutablePointer(to: &device) {
                AudioQueueSetProperty(created, kAudioQueueProperty_CurrentDevice, $0, size)
            }
            guard status == noErr else { return "noMicrophone" }
        }
        for _ in 0..<Microphone.buffers {
            var buffer: AudioQueueBufferRef?
            AudioQueueAllocateBuffer(created, Microphone.bufferBytes, &buffer)
            if let buffer { AudioQueueEnqueueBuffer(created, buffer, 0, nil) }
        }
        feed.setFormat(format)
        return nil
    }

    /// Le micro ouvert disparaît pendant l'écoute (micro choisi débranché, ou micro par défaut de macOS qui
    /// change) : l'écoute échoue.
    private func watchMicrophone() {
        let chosen = options.microphone
        watchedProperty = chosen == nil ? kAudioHardwarePropertyDefaultInputDevice : kAudioHardwarePropertyDevices
        var address = globalAddress(watchedProperty)
        let block: AudioObjectPropertyListenerBlock = { [self] _, _ in
            if let chosen, inputDevices().contains(where: { $0.id == chosen }) { return }
            fail("noMicrophone")
        }
        microphoneWatch = block
        AudioObjectAddPropertyListenerBlock(
            AudioObjectID(kAudioObjectSystemObject), &address, DispatchQueue.global(), block)
    }

    /// Ouvre le micro : l'accès se vérifie pendant que la file audio se crée, puis la file démarre. Rend la
    /// raison de l'échec.
    private func openMicrophone() async -> String? {
        async let access = microphoneAccess()
        let creation = createQueue()
        if let reason = await access ?? creation {
            closeSource()
            return reason
        }
        guard let queue, AudioQueueStart(queue, nil) == noErr else {
            closeSource()
            return "noMicrophone"
        }
        watchMicrophone()
        if let id = options.microphone ?? defaultInputID() {
            event("microphone-opened", ["id": id])
        }
        feed.sourceStarted()
        return nil
    }

    /// Ouvre la source : le fichier audio s'il y en a un (déjà lu), le micro sinon.
    private func openSource() async -> String? {
        if let file {
            file.start(into: feed)
            return nil
        }
        return await openMicrophone()
    }

    private func closeSource() {
        file?.stop()
        if let microphoneWatch {
            var address = globalAddress(watchedProperty)
            AudioObjectRemovePropertyListenerBlock(
                AudioObjectID(kAudioObjectSystemObject), &address, DispatchQueue.global(), microphoneWatch)
            self.microphoneWatch = nil
        }
        guard let queue else { return }
        self.queue = nil
        AudioQueueStop(queue, true)
        AudioQueueDispose(queue, true)
    }

    /// Prépare la reconnaissance pendant que la source s'ouvre : la langue, le modèle (téléchargé s'il manque :
    /// « preparing », sans garder le son), l'analyseur. Rend la raison de l'échec.
    private func prepareRecognition() async -> (Recognition?, String?) {
        guard let locale = await language(options.language) else { return (nil, "languageUnsupported") }
        let transcriber = SpeechTranscriber(locale: locale, preset: .progressiveTranscription)
        let installed = await SpeechTranscriber.installedLocales.map(identifier).contains(identifier(locale))
        if installed {
            feed.clearToAnnounce()
        } else {
            feed.pauseKeeping()
            event("preparing")
        }
        if let reason = await prepare(transcriber) { return (nil, reason) }
        feed.resumeKeeping()
        feed.clearToAnnounce()
        let analyzer = SpeechAnalyzer(modules: [transcriber])
        guard let format = await SpeechAnalyzer.bestAvailableAudioFormat(compatibleWith: [transcriber])
        else { return (nil, "stopped") }
        let (stream, continuation) = AsyncStream<AnalyzerInput>.makeStream()
        do { try await analyzer.start(inputSequence: stream) } catch { return (nil, "stopped") }
        return (Recognition(transcriber: transcriber, analyzer: analyzer, format: format, input: continuation), nil)
    }

    /// Dit l'échec qui empêche l'écoute de commencer.
    private func report(_ reason: String) {
        switch reason {
        case "noMicrophone": event("no-microphone")
        case "languageDownload": event("preparation-failed")
        default: event("failed", ["reason": reason])
        }
    }

    func run() async {
        defer { event("ended") }
        defer { closeSource() }
        if let path = options.audioFile {
            // Un fichier illisible est une source absente : rien d'autre n'est lancé.
            guard let source = AudioFileSource(path: path) else { return report("noMicrophone") }
            file = source
            feed.setFormat(source.format)
        }
        async let opening = openSource()
        let (recognition, recognitionFailure) = await prepareRecognition()
        let sourceFailure = await opening
        guard let recognition, sourceFailure == nil, let sourceFormat = feed.format,
            let converter = AVAudioConverter(from: sourceFormat, to: recognition.format)
        else { return report(sourceFailure ?? recognitionFailure ?? "stopped") }
        let target = recognition.format
        feed.open { buffer in
            if let converted = convert(buffer, with: converter, to: target) {
                recognition.input.yield(AnalyzerInput(buffer: converted))
            }
        }
        let reading = Task { [self] in
            do {
                for try await result in recognition.transcriber.results {
                    event(result.isFinal ? "fixed" : "provisional", ["text": String(result.text.characters)])
                }
            } catch { fail("stopped") }
            stop()
        }
        for await _ in stopped.stream { break }
        closeSource()
        recognition.input.finish()
        try? await recognition.analyzer.finalizeAndFinishThroughEndOfInput()
        await reading.value
    }
}

@main
struct VoxMoteur {
    static func main() async {
        let arguments = CommandLine.arguments.dropFirst()
        switch arguments.first {
        case "microphones":
            listMicrophones()
        case "languages":
            await listLanguages()
        case "listen":
            guard let options = ListenOptions(arguments.dropFirst()) else {
                event("failed", ["reason": "unknownOption"])
                event("ended")
                return
            }
            let listener = Listener(options)
            // L'arrêt : une ligne « stop », ou l'entrée fermée (l'application a quitté ou planté).
            Thread.detachNewThread {
                while let line = readLine() {
                    if line == "stop" { break }
                }
                listener.stop()
            }
            await listener.run()
        default:
            FileHandle.standardError.write(Data("usage : vox-moteur listen [options] | vox-moteur microphones | vox-moteur languages\n".utf8))
            exit(2)
        }
    }
}
