import Foundation
import RiceMathParaxial
import XCTest

/// Calls from four threads at the same time give the results of one thread.
final class ThreadTests: XCTestCase {
    final class Tally: @unchecked Sendable {
        private let lock = NSLock()
        private var wrong = 0
        func add(_ count: Int) { lock.lock(); wrong += count; lock.unlock() }
        var total: Int { lock.lock(); defer { lock.unlock() }; return wrong }
    }

    func testFourThreadsGiveTheSameResults() throws {
        let want = try Paraxial.rayleighRange(waistRadius: 0.001, wavelength: 1e-6, index: 1.0)
        let tally = Tally()
        let done = DispatchGroup()
        for _ in 0..<4 {
            done.enter()
            let thread = Thread {
                var wrong = 0
                for _ in 0..<2000 {
                    let got = try? Paraxial.rayleighRange(waistRadius: 0.001, wavelength: 1e-6, index: 1.0)
                    if got != want { wrong += 1 }
                    if (try? Paraxial.propagation(distance: Double.nan)) != nil { wrong += 1 }
                }
                tally.add(wrong)
                done.leave()
            }
            thread.start()
        }
        done.wait()
        XCTAssertEqual(tally.total, 0)
        XCTAssertEqual(want, Double.pi, accuracy: 1e-12)
    }
}
