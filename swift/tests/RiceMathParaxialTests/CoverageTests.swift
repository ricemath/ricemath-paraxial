import XCTest

/// Each function of the C headers has a call in the wrapper or a line in not-in-this-package.tsv.
final class CoverageTests: XCTestCase {
    /// Gives the names of the functions that have no call and no line.
    func uncovered(_ names: [String], source: String, listed: Set<String>) -> [String] {
        names.filter { !source.contains($0 + "(") && !listed.contains($0) }
    }

    func headerNames() throws -> [String] {
        var names: [String] = []
        let pattern = try NSRegularExpression(
            pattern: "^(?:int32_t|const char \\*) ?(rm_paraxial_\\w+)\\(", options: [.anchorsMatchLines])
        for header in ["ricemath_paraxial.h", "ricemath_paraxial_uncertain.h"] {
            let text = Support.read("capi/include/" + header)
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
            }
        }
        return names
    }

    func wrapperSource() throws -> String {
        let folder = Support.root.appendingPathComponent("swift/Sources/RiceMathParaxial")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }.sorted()
        return files.map { Support.read("swift/Sources/RiceMathParaxial/" + $0) }.joined(separator: "\n")
    }

    func listedNames() -> Set<String> {
        var names = Set<String>()
        for line in Support.read("swift/not-in-this-package.tsv").split(separator: "\n")
        where !line.hasPrefix("#") {
            let parts = line.split(separator: "\t", maxSplits: 1)
            XCTAssertEqual(parts.count, 2, "a line of the list needs a function, a tab and a reason")
            if let first = parts.first { names.insert(String(first)) }
        }
        return names
    }

    func testEveryFunctionOfTheHeadersIsWrappedOrListed() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "the headers have no function")
        let missing = uncovered(names, source: try wrapperSource(), listed: listedNames())
        XCTAssertEqual(missing, [], "no Swift call and no line in not-in-this-package.tsv: \(missing)")
    }

    func testAListedFunctionIsInTheHeaders() throws {
        let names = Set(try headerNames())
        for name in listedNames() {
            XCTAssertTrue(names.contains(name), "the list names \(name), the headers do not")
        }
    }

    func testAMissingFunctionIsFoundAndNamed() {
        let missing = uncovered(["rm_paraxial_made_up"], source: "rm_paraxial_other(", listed: [])
        XCTAssertEqual(missing, ["rm_paraxial_made_up"])
        XCTAssertEqual(uncovered(["rm_paraxial_made_up"], source: "", listed: ["rm_paraxial_made_up"]), [])
    }
}
