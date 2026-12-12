import AVFoundation
import Observation
import Speech

@MainActor @Observable
final class Voice: NSObject, AVSpeechSynthesizerDelegate {
    private var engine: AVAudioEngine?
    private var task: SFSpeechRecognitionTask?
    private var request: SFSpeechAudioBufferRecognitionRequest?
    private var recognizer: SFSpeechRecognizer?
    private var session: UUID?
    private var released = false
    private var silence: Task<Void, Never>?
    private var finalText: ((String) -> Void)?
    private var speaker: AVSpeechSynthesizer?
    private var afterSpeech: (() -> Void)?
    private var readyToFill = false
    private(set) var field: String?
    private(set) var partial = ""
    private(set) var speaking = false
    var problem: String?

    func begin(field: String, handsFree: Bool, output: @escaping (String) -> Void) {
        stop()
        let token = UUID()
        session = token
        self.field = field
        problem = nil
        finalText = output
        Task { [self] in
            let allowed = await withCheckedContinuation { continuation in
                SFSpeechRecognizer.requestAuthorization { continuation.resume(returning: $0 == .authorized) }
            }
            guard session == token else { return }
            guard allowed, await AVCaptureDevice.requestAccess(for: .audio) else {
                fail("Allow Speech Recognition and Microphone access in System Settings.", token)
                return
            }
            guard session == token else { return }
            guard let recognizer = SFSpeechRecognizer(), recognizer.supportsOnDeviceRecognition,
                  recognizer.isAvailable else {
                fail("On-device speech is unavailable for this language. You can type instead.", token)
                return
            }
            let request = SFSpeechAudioBufferRecognitionRequest()
            request.requiresOnDeviceRecognition = true
            request.shouldReportPartialResults = true
            let engine = AVAudioEngine()
            let input = engine.inputNode
            let format = input.outputFormat(forBus: 0)
            guard format.sampleRate > 0, format.channelCount > 0 else {
                fail("No microphone available.", token)
                return
            }
            input.installTap(onBus: 0, bufferSize: 1024, format: format) { buffer, _ in
                request.append(buffer)
            }
            self.engine = engine
            self.request = request
            self.recognizer = recognizer
            task = recognizer.recognitionTask(with: request) { [weak self] result, error in
                let words = result?.bestTranscription.formattedString
                let final = result?.isFinal == true
                Task { @MainActor in
                    guard let self, self.session == token else { return }
                    if let words { self.partial = words }
                    if final {
                        self.stopAudio()
                        self.readyToFill = true
                        if handsFree || self.released { self.fill() }
                    } else if error != nil {
                        self.fail("Speech recognition stopped. Try again or type.", token)
                    } else if handsFree && !self.released {
                        self.silence?.cancel()
                        self.silence = Task {
                            try? await Task.sleep(for: .milliseconds(1500))
                            if !Task.isCancelled && self.session == token { self.release() }
                        }
                    }
                }
            }
            do { try engine.start() }
            catch { fail("Couldn’t start the microphone.", token) }
        }
    }

    private func fill() {
        let output = finalText
        let text = partial.trimmed
        cancelRecording()
        if !text.isEmpty { output?(text) }
    }

    func release() {
        guard let token = session, !released else { return }
        if readyToFill { fill(); return }
        guard let request else { cancelRecording(); return }
        released = true
        stopAudio()
        request.endAudio()
        silence?.cancel()
        silence = Task {
            try? await Task.sleep(for: .seconds(5))
            if !Task.isCancelled { fail("No final transcript. Try again.", token) }
        }
    }

    private func fail(_ message: String, _ token: UUID) {
        guard token == session else { return }
        problem = message
        cancelRecording()
    }

    private func stopAudio() {
        engine?.stop()
        engine?.inputNode.removeTap(onBus: 0)
        engine = nil
    }

    func cancelRecording() {
        session = nil
        field = nil
        partial = ""
        released = false
        readyToFill = false
        silence?.cancel()
        silence = nil
        finalText = nil
        stopAudio()
        task?.cancel()
        task = nil
        request = nil
        recognizer = nil
    }

    func speak(_ words: String, completion: @escaping () -> Void) {
        stop()
        afterSpeech = completion
        let speaker = AVSpeechSynthesizer()
        speaker.delegate = self
        self.speaker = speaker
        let speech = AVSpeechUtterance(string: words)
        let rate = Float(UserDefaults.standard.double(forKey: "speechRate"))
        speech.rate = (0.25...0.65).contains(rate) ? rate : AVSpeechUtteranceDefaultSpeechRate
        speaking = true
        speaker.speak(speech)
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        Task { @MainActor in
            guard speaker === synthesizer else { return }
            speaking = false
            let completion = afterSpeech
            afterSpeech = nil
            completion?()
        }
    }

    func stop() {
        cancelRecording()
        afterSpeech = nil
        speaker?.stopSpeaking(at: .immediate)
        speaker = nil
        speaking = false
    }
}
