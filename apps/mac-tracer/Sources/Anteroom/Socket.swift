import Darwin
import Foundation

enum ScreenError: LocalizedError {
    case invalid(String)
    case refused(String)

    var errorDescription: String? {
        switch self {
        case let .invalid(reason), let .refused(reason): return reason
        }
    }
}

private struct Envelope<T: Decodable>: Decodable {
    let ok: T?
    let error: String?
}

/// One length-prefixed JSON exchange per connection. Only the two screen roles are accessible.
struct ScreenSocket {
    enum Channel: String { case read, decision }
    let directory: URL
    private let limit = 1_048_576

    private func connect(_ channel: Channel) throws -> Int32 {
        var info = stat()
        guard lstat(directory.path, &info) == 0, info.st_mode & S_IFMT == S_IFDIR,
              info.st_uid == getuid(), info.st_mode & 0o077 == 0 else {
            throw ScreenError.invalid("Choose a private core directory owned by your account.")
        }
        let path = directory.appendingPathComponent(channel.rawValue + ".sock").path.utf8CString
        var address = sockaddr_un()
        guard path.count <= MemoryLayout.size(ofValue: address.sun_path) else {
            throw ScreenError.invalid("The path to the core is too long.")
        }
        address.sun_family = sa_family_t(AF_UNIX)
        address.sun_len = UInt8(MemoryLayout<sockaddr_un>.size)
        withUnsafeMutableBytes(of: &address.sun_path) { buffer in
            buffer.copyBytes(from: path.map { UInt8(bitPattern: $0) })
        }

        let fd = socket(AF_UNIX, SOCK_STREAM, 0)
        guard fd >= 0 else { throw POSIXError(.ENOTSOCK) }
        var timeout = timeval(tv_sec: 15, tv_usec: 0)
        var enabled: Int32 = 1
        let size = socklen_t(MemoryLayout.size(ofValue: timeout))
        let result = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                Darwin.connect(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
            }
        }
        guard result == 0,
              setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &enabled, 4) == 0,
              setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, size) == 0,
              setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &timeout, size) == 0 else {
            close(fd)
            throw ScreenError.invalid("Can’t reach the local core.")
        }
        return fd
    }

    private func read(_ count: Int, from fd: Int32) throws -> Data {
        var bytes = Data(count: count)
        try bytes.withUnsafeMutableBytes { buffer in
            var offset = 0
            while offset < count {
                let n = recv(fd, buffer.baseAddress! + offset, count - offset, 0)
                if n < 0 && errno == EINTR { continue }
                guard n > 0 else { throw ScreenError.invalid("The core response was incomplete.") }
                offset += n
            }
        }
        return bytes
    }

    func request<T: Decodable>(_ op: String, _ fields: [String: Any] = [:],
                               on channel: Channel = .read) throws -> T {
        var message = fields
        message["op"] = op
        let data = try JSONSerialization.data(withJSONObject: message)
        guard (1...limit).contains(data.count) else { throw ScreenError.invalid("Request too large.") }
        var length = UInt32(data.count).bigEndian
        var frame = Data(bytes: &length, count: 4)
        frame.append(data)

        let fd = try connect(channel)
        defer { close(fd) }
        try frame.withUnsafeBytes { buffer in
            var offset = 0
            while offset < buffer.count {
                let n = send(fd, buffer.baseAddress! + offset, buffer.count - offset, 0)
                if n < 0 && errno == EINTR { continue }
                guard n > 0 else { throw ScreenError.invalid("The core connection closed.") }
                offset += n
            }
        }
        let size = try read(4, from: fd).reduce(0) { ($0 << 8) | Int($1) }
        guard (1...limit).contains(size) else { throw ScreenError.invalid("Invalid frame size.") }
        let reply = try JSONDecoder().decode(Envelope<T>.self, from: read(size, from: fd))
        if let error = reply.error { throw ScreenError.refused(error) }
        guard let value = reply.ok else { throw ScreenError.invalid("Missing core response.") }
        return value
    }
}
