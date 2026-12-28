import RiceMathParaxial
import XCTest

/// The error kind, the field, the position and the report of a result with a standard deviation.
final class ErrorTests: XCTestCase {
    func testAGapThatIsNotANumberThrowsInvalidInput() {
        XCTAssertThrowsError(try Paraxial.propagation(distance: Double.nan)) { error in
            guard let e = error as? ParaxialError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "distance")
            XCTAssertEqual(e.position, 0)
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testTheFloatFormThrowsToo() {
        XCTAssertThrowsError(try Paraxial.propagation(distance: Float.nan)) { error in
            XCTAssertEqual((error as? ParaxialError)?.kind, .invalidInput)
        }
    }

    func testAnElementThatIsNotANumberThrows() {
        let bad = RayMatrix(a: Double.nan, b: 0.0, c: 0.0, d: 1.0)
        XCTAssertThrowsError(try Paraxial.systemMatrix(elements: [bad])) { error in
            XCTAssertEqual((error as? ParaxialError)?.kind, .invalidInput)
        }
    }

    func testANegativeStandardDeviationNamesStdDev() {
        let bad = Measured(value: 0.1, stdDev: -1.0)
        XCTAssertThrowsError(try ParaxialUncertain.thinLensUncertain(focalLength: bad)) { error in
            let e = error as? ParaxialError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "std_dev")
            XCTAssertEqual(e?.position, 0)
        }
    }

    func testAListOfTheWrongSizeIsRejectedBeforeTheCall() {
        XCTAssertThrowsError(try ParaxialUncertain.thinLensPropagate(values: [0.1, 0.2], stdDev: [0.1])) { error in
            XCTAssertEqual((error as? ParaxialError)?.field, "values")
        }
    }

    func testAResultWithAStandardDeviation() throws {
        let c = try ParaxialUncertain.thinLensUncertain(focalLength: Measured(value: 0.1, stdDev: 0.001)).c
        XCTAssertEqual(c.value, -10.0, accuracy: 1e-9)
        XCTAssertEqual(c.stdDev, 0.1, accuracy: 1e-9)
        XCTAssertNil(c.report)
    }

    func testTheGradientOfACallWithACorrelationMatrix() throws {
        let r = try ParaxialUncertain.thinLensPropagate(values: [0.1], stdDev: [0.001], corr: [1.0])
        XCTAssertEqual(r.gradient.count, 4)
        XCTAssertEqual(r.result.c.value, -10.0, accuracy: 1e-9)
        let f = try ParaxialUncertain.thinLensPropagate(values: [Float(0.1)], stdDev: [Float(0.001)])
        XCTAssertEqual(f.gradient.count, 4)
    }

    func testTheLibraryHasAVersion() {
        XCTAssertFalse(libraryVersion().isEmpty)
    }
}
