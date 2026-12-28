import RiceMathParaxial

let lens = try Paraxial.thinLens(focalLength: 0.1)
print("thin lens: c = \(lens.c)")
