import Foundation
import XCTest

/// Paths and file helpers of the tests.
enum Support {
    /// The root of the repository, found from the place of this file.
    static let root: URL = {
        var url = URL(fileURLWithPath: #filePath)
        for _ in 0..<4 { url.deleteLastPathComponent() }
        return url
    }()

    /// Reads a text file of the repository. A missing file is a failure.
    static func read(_ relative: String) -> String {
        let url = root.appendingPathComponent(relative)
        guard let text = try? String(contentsOf: url, encoding: .utf8) else {
            XCTFail("cannot read \(relative)")
            return ""
        }
        return text
    }

    /// Reads a number of a data file.
    static func number(_ text: String) -> Double {
        switch text {
        case "inf", "+inf", "Infinity": return Double.infinity
        case "-inf", "-Infinity": return -Double.infinity
        case "nan", "NaN": return Double.nan
        default:
            guard let value = Double(text) else {
                XCTFail("not a number: \(text)")
                return Double.nan
            }
            return value
        }
    }

    /// Reads a list of numbers that are divided by `;`.
    static func numbers(_ text: String) -> [Double] {
        if text == "-" || text.isEmpty { return [] }
        return text.split(separator: ";", omittingEmptySubsequences: false).map { number(String($0)) }
    }

    /// Gives the lines of a data file that are not comments and not empty.
    static func rows(_ relative: String) -> [[String]] {
        read(relative).split(separator: "\n", omittingEmptySubsequences: true)
            .filter { !$0.hasPrefix("#") }
            .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
    }
}
