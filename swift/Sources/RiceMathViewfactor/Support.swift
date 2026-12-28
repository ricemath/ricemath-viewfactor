import CRiceMathViewfactor

/// The kind of an error of the library.
public enum ErrorKind: Int32, Sendable, Equatable {
    /// An input is not a finite number or is outside its range.
    case invalidInput = 1
    /// The inputs are valid, but the result is not a finite number.
    case noValue = 2
    /// A required pointer was null (an empty array gives this kind).
    case nullPointer = 3
    /// The computation stopped with a panic.
    case panic = 4
    /// An error that this version does not know.
    case unknownError = 5
}

/// The error that a call throws when the library rejects the input.
public struct ViewFactorError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The zero-based position of the bad argument, or nil when no argument is named.
    public let position: Int?
    /// The name of the bad input, or an empty text.
    public let field: String
    /// The reason, or an empty text.
    public let reason: String
    /// The status code of the C library.
    public let code: Int32

    /// Makes an error from its parts.
    public init(kind: ErrorKind, position: Int?, field: String, reason: String) {
        self.kind = kind
        self.position = position
        self.field = field
        self.reason = reason
        self.code = kind.rawValue + 256 * Int32((position ?? -1) + 1)
    }

    init(code: Int32, detail: rm_viewfactor_error_detail) {
        self.code = code
        self.kind = ErrorKind(rawValue: code & 255) ?? .unknownError
        let slot = Int(code >> 8)
        self.position = slot > 0 ? slot - 1 : nil
        self.field = withUnsafeBytes(of: detail.field) { Self.text($0) }
        self.reason = withUnsafeBytes(of: detail.reason) { Self.text($0) }
    }

    private static func text(_ bytes: UnsafeRawBufferPointer) -> String {
        let end = bytes.firstIndex(of: 0) ?? bytes.count
        return String(decoding: bytes[..<end], as: UTF8.self)
    }

    public var description: String {
        "ViewFactorError(\(kind), field: \(field), reason: \(reason))"
    }
}

/// Run one C call with an error detail and throw when the status is not 0.
func checked(_ body: (UnsafeMutablePointer<rm_viewfactor_error_detail>) -> Int32) throws {
    var detail = rm_viewfactor_error_detail()
    let code = withUnsafeMutablePointer(to: &detail) { body($0) }
    if code != 0 {
        throw ViewFactorError(code: code, detail: detail)
    }
}

/// Throw an invalid-input error when a count is not the one that the function needs.
func requireLength(_ count: Int, _ expected: Int, _ field: String, _ position: Int) throws {
    if count != expected {
        throw ViewFactorError(
            kind: .invalidInput, position: position, field: field,
            reason: "needs \(expected) numbers")
    }
}

/// Throw an invalid-input error when a number is outside a range.
func requireRange(_ n: Int, _ low: Int, _ high: Int, _ field: String, _ position: Int) throws {
    if n < low || n > high {
        throw ViewFactorError(
            kind: .invalidInput, position: position, field: field,
            reason: "must be from \(low) to \(high)")
    }
}

/// Give a pointer to the elements of an optional array, or nil.
func withOptionalBuffer<T, R>(_ array: [T]?, _ body: (UnsafePointer<T>?) -> R) -> R {
    guard let array else { return body(nil) }
    return array.withUnsafeBufferPointer { body($0.baseAddress) }
}

/// Gives the version text of the C library.
public func version() -> String {
    String(cString: rm_viewfactor_version())
}

/// Gives the text of a note code of an uncertain result.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_viewfactor_note_text(note))
}
