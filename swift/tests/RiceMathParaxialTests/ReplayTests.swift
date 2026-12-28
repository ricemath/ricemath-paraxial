import Foundation
import RiceMathParaxial
import XCTest

/// Replays the data that the Java tests replay, with the same bounds.
final class ReplayTests: XCTestCase {
    func replay(_ file: String, f32: Bool) -> (rows: Int, names: Set<String>) {
        let eps = f32 ? Double(Float.ulpOfOne) : Double.ulpOfOne
        var count = 0
        var names = Set<String>()
        var first = true
        for c in Support.rows(file) {
            if first { first = false; continue }  // the header line
            names.insert(c[0])
            count += 1
            check(c, eps: eps, f32: f32, file: file)
        }
        return (count, names)
    }

    func check(_ c: [String], eps: Double, f32: Bool, file: String) {
        let at = "\(file) \(c[0]) \(c[1]) args=\(c[2])"
        guard let fields = replayFields[c[0]] else { return XCTFail("\(file): unknown function \(c[0])") }
        var got: [Double]?
        var failure: ParaxialError?
        do { got = try replayCall(c[0], Support.numbers(c[2]), f32: f32) } catch let e as ParaxialError {
            failure = e
        } catch { return XCTFail("\(at) unexpected error \(error)") }
        if c[3] != "-" { return checkError(c[3], failure, at) }
        if let failure { return XCTFail("\(at) unexpected \(failure)") }
        let index = c[1] == "-" ? 0 : (fields.firstIndex(of: c[1]) ?? -1)
        guard let got, index >= 0, index < got.count else { return XCTFail("\(at) unknown variant") }
        let oracle = Support.number(c[4])
        let bound = (Double(c[7]) ?? .nan) * eps * Support.number(c[6])
        XCTAssertLessThanOrEqual(abs(got[index] - oracle), bound, "\(at) got \(got[index]) oracle \(oracle)")
        if c[8] != "-", let x = Support.numbers(c[8]).first {
            XCTAssertLessThanOrEqual(abs(got[index] - x), bound + abs(x - oracle), "\(at) route X \(x)")
        }
    }

    func checkError(_ want: String, _ failure: ParaxialError?, _ at: String) {
        guard let failure else { return XCTFail("\(at) expected error \(want)") }
        if want == "NoValue" {
            XCTAssertEqual(failure.kind, .noValue, "\(at) expected NoValue, got \(failure)")
        } else {
            let field = String(want.split(separator: ":").last ?? "")
            XCTAssertEqual(failure.kind, .invalidInput, "\(at) expected \(want), got \(failure)")
            XCTAssertEqual(failure.field, field, "\(at) expected \(want), got \(failure)")
        }
    }

    func testFixturesInDouble() {
        let result = replay("tests/fixtures/values.tsv", f32: false)
        XCTAssertGreaterThan(result.rows, 1000)
        XCTAssertGreaterThanOrEqual(result.names.count, 25)
    }

    func testFixturesInFloat() {
        let result = replay("tests/fixtures/values_f32.tsv", f32: true)
        XCTAssertGreaterThan(result.rows, 1000)
        XCTAssertGreaterThanOrEqual(result.names.count, 25)
    }

    func testModesInDoubleAndFloat() throws {
        var rows = 0
        for f in Support.rows("tests/data/modes.tsv") {
            let args = Support.numbers(f[1])
            let bound = 256 * Double.ulpOfOne * Support.number(f[6])
            let want = [Support.number(f[2]), Support.number(f[3])]
            let got = try XCTUnwrap(try replayCall(f[0], args, f32: false), "unknown function \(f[0])")
            for (i, value) in got.enumerated() {
                XCTAssertLessThanOrEqual(abs(value - want[i]), bound, "\(f[0]) \(f[1])")
            }
            rows += 1
        }
        XCTAssertGreaterThanOrEqual(rows, 300)
        let wide = try XCTUnwrap(try replayCall("hermite_gauss_amplitude",
            [0, 0, 0, 0, 0, 0.001, 1e-6, 1], f32: false))
        let narrow = try XCTUnwrap(try replayCall("hermite_gauss_amplitude",
            [0, 0, 0, 0, 0, 0.001, 1e-6, 1], f32: true))
        XCTAssertLessThan(abs(narrow[0] - wide[0]), 1e-3 * wide[0], "the float form gives the double value")
        XCTAssertThrowsError(try replayCall("hermite_gauss_amplitude",
            [0, 0, 0, 0, 0, -0.001, 1e-6, 1], f32: false), "a negative waist is rejected")
    }

    func testFunctionsWithoutReplayDataAreNamed() {
        var withData = Set<String>()
        for file in ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv", "tests/data/modes.tsv"] {
            for c in Support.rows(file) { withData.insert(c[0]) }
        }
        let without = replayFields.keys.filter { !withData.contains($0) }.sorted()
        print("no replay data (the data files hold no row; this is not a failure): \(without)")
        print("no replay data for the calls with a standard deviation (U and Propagate forms)")
        XCTAssertLessThan(without.count, replayFields.count)
    }
}
