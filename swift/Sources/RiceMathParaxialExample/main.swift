import Foundation
import RiceMathParaxial

// A beam with q parameter i metres goes through a lens with focal length 0.1 metres.
let lens = try Paraxial.thinLens(focalLength: 0.1)
let q = try Paraxial.transformQ(m: lens, q: Complex(re: 0.0, im: 1.0))
print(String(format: "transformQ: %.10g %.10g", q.re, q.im))

// A gap that is not a number is not valid. The call throws an error.
do {
    _ = try Paraxial.propagation(distance: Double.nan)
} catch let error as ParaxialError {
    print("kind: \(error.kind)")
    print("field: \(error.field); reason: \(error.reason)")
    print("position: \(error.position ?? -1)")
    print("error: \(error)")
}

// A focal length with a standard deviation gives a power with a standard deviation.
let power = try ParaxialUncertain.thinLensUncertain(
    focalLength: Measured(value: 0.1, stdDev: 0.001))
print(String(format: "c: %.6g +- %.6g note %d", power.c.value, power.c.stdDev, power.c.note))
