// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathParaxial

/// The kind of an error of the C library.
public enum ParaxialErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// The error that a call throws when the library rejects the input or has no value.
public struct ParaxialError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ParaxialErrorKind
    /// The place of the input in the C call, counted from 0, or nil.
    public let position: Int?
    /// The name of the input that is not valid, or an empty text.
    public let field: String
    /// A short text that says why.
    public let reason: String
    /// The status code of the C library.
    public let code: Int32

    public var description: String {
        "\(kind) \(field): \(reason)"
    }
}

/// The report of a result with a standard deviation (a note is not an error).
public struct MeasuredReport: Sendable, Equatable {
    /// True when the input is near a limit of the method, false when no result is possible.
    public let nearLimit: Bool
    /// The place of the input that causes the report, counted from 0.
    public let position: Int
}

/// The result of a call with a correlation matrix.
public struct Propagated<Result: Sendable, Scalar: Sendable>: Sendable {
    /// The result with its standard deviations.
    public let result: Result
    /// The gradient of each output by each input, row by row (output by input).
    public let gradient: [Scalar]
}

func reportOf(_ note: Int32) -> MeasuredReport? {
    if note == 0 { return nil }
    return MeasuredReport(nearLimit: note & 255 == 1, position: Int(note >> 8) - 1)
}

extension MeasuredOut {
    /// The report of this number, or nil when the library has nothing to report.
    public var report: MeasuredReport? { reportOf(note) }
}

extension MeasuredOutF32 {
    /// The report of this number, or nil when the library has nothing to report.
    public var report: MeasuredReport? { reportOf(note) }
}

/// The version text of the C library.
public func libraryVersion() -> String {
    String(cString: rm_paraxial_version())
}

func text<T>(of tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func raiseIfFailed(_ code: Int32, _ detail: rm_paraxial_error_detail) throws {
    if code == 0 { return }
    let slot = Int(code >> 8)
    throw ParaxialError(
        kind: ParaxialErrorKind(rawValue: code & 255) ?? .unknownError,
        position: slot > 0 ? slot - 1 : nil,
        field: text(of: detail.field),
        reason: text(of: detail.reason),
        code: code)
}

func badInput(_ field: String, _ reason: String) -> ParaxialError {
    ParaxialError(kind: .invalidInput, position: nil, field: field, reason: reason, code: 1)
}

func withOptionalBuffer<T, R>(_ values: [T]?, _ body: (UnsafePointer<T>?) -> R) -> R {
    guard let values else { return body(nil) }
    return values.withUnsafeBufferPointer { body($0.baseAddress) }
}
