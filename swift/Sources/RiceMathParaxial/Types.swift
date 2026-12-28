// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathParaxial

/// The C type `rm_paraxial_ray_matrix` as a value.
public struct RayMatrix: Sendable, Equatable {
    public var a: Double
    public var b: Double
    public var c: Double
    public var d: Double
    public init(a: Double, b: Double, c: Double, d: Double) {
        self.a = a
        self.b = b
        self.c = c
        self.d = d
    }
    init(_ c: rm_paraxial_ray_matrix) {
        self.a = c.a
        self.b = c.b
        self.c = c.c
        self.d = c.d
    }
    var cValue: rm_paraxial_ray_matrix {
        rm_paraxial_ray_matrix(a: a, b: b, c: c, d: d)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(a))
        all.append(Double(b))
        all.append(Double(c))
        all.append(Double(d))
        return all
    }
}

/// The C type `rm_paraxial_ray_matrix_f32` as a value.
public struct RayMatrixF32: Sendable, Equatable {
    public var a: Float
    public var b: Float
    public var c: Float
    public var d: Float
    public init(a: Float, b: Float, c: Float, d: Float) {
        self.a = a
        self.b = b
        self.c = c
        self.d = d
    }
    init(_ c: rm_paraxial_ray_matrix_f32) {
        self.a = c.a
        self.b = c.b
        self.c = c.c
        self.d = c.d
    }
    var cValue: rm_paraxial_ray_matrix_f32 {
        rm_paraxial_ray_matrix_f32(a: a, b: b, c: c, d: d)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(a))
        all.append(Double(b))
        all.append(Double(c))
        all.append(Double(d))
        return all
    }
}

/// The C type `rm_paraxial_ray` as a value.
public struct Ray: Sendable, Equatable {
    public var height: Double
    public var slope: Double
    public init(height: Double, slope: Double) {
        self.height = height
        self.slope = slope
    }
    init(_ c: rm_paraxial_ray) {
        self.height = c.height
        self.slope = c.slope
    }
    var cValue: rm_paraxial_ray {
        rm_paraxial_ray(height: height, slope: slope)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(height))
        all.append(Double(slope))
        return all
    }
}

/// The C type `rm_paraxial_ray_f32` as a value.
public struct RayF32: Sendable, Equatable {
    public var height: Float
    public var slope: Float
    public init(height: Float, slope: Float) {
        self.height = height
        self.slope = slope
    }
    init(_ c: rm_paraxial_ray_f32) {
        self.height = c.height
        self.slope = c.slope
    }
    var cValue: rm_paraxial_ray_f32 {
        rm_paraxial_ray_f32(height: height, slope: slope)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(height))
        all.append(Double(slope))
        return all
    }
}

/// The C type `rm_paraxial_complex` as a value.
public struct Complex: Sendable, Equatable {
    public var re: Double
    public var im: Double
    public init(re: Double, im: Double) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_paraxial_complex) {
        self.re = c.re
        self.im = c.im
    }
    var cValue: rm_paraxial_complex {
        rm_paraxial_complex(re: re, im: im)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(re))
        all.append(Double(im))
        return all
    }
}

/// The C type `rm_paraxial_complex_f32` as a value.
public struct ComplexF32: Sendable, Equatable {
    public var re: Float
    public var im: Float
    public init(re: Float, im: Float) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_paraxial_complex_f32) {
        self.re = c.re
        self.im = c.im
    }
    var cValue: rm_paraxial_complex_f32 {
        rm_paraxial_complex_f32(re: re, im: im)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(re))
        all.append(Double(im))
        return all
    }
}

/// The C type `rm_paraxial_waist` as a value.
public struct Waist: Sendable, Equatable {
    public var radius: Double
    public var position: Double
    public init(radius: Double, position: Double) {
        self.radius = radius
        self.position = position
    }
    init(_ c: rm_paraxial_waist) {
        self.radius = c.radius
        self.position = c.position
    }
    var cValue: rm_paraxial_waist {
        rm_paraxial_waist(radius: radius, position: position)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(radius))
        all.append(Double(position))
        return all
    }
}

/// The C type `rm_paraxial_waist_f32` as a value.
public struct WaistF32: Sendable, Equatable {
    public var radius: Float
    public var position: Float
    public init(radius: Float, position: Float) {
        self.radius = radius
        self.position = position
    }
    init(_ c: rm_paraxial_waist_f32) {
        self.radius = c.radius
        self.position = c.position
    }
    var cValue: rm_paraxial_waist_f32 {
        rm_paraxial_waist_f32(radius: radius, position: position)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(radius))
        all.append(Double(position))
        return all
    }
}

/// The C type `rm_paraxial_image` as a value.
public struct Image: Sendable, Equatable {
    public var distance: Double
    public var magnification: Double
    public init(distance: Double, magnification: Double) {
        self.distance = distance
        self.magnification = magnification
    }
    init(_ c: rm_paraxial_image) {
        self.distance = c.distance
        self.magnification = c.magnification
    }
    var cValue: rm_paraxial_image {
        rm_paraxial_image(distance: distance, magnification: magnification)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(distance))
        all.append(Double(magnification))
        return all
    }
}

/// The C type `rm_paraxial_image_f32` as a value.
public struct ImageF32: Sendable, Equatable {
    public var distance: Float
    public var magnification: Float
    public init(distance: Float, magnification: Float) {
        self.distance = distance
        self.magnification = magnification
    }
    init(_ c: rm_paraxial_image_f32) {
        self.distance = c.distance
        self.magnification = c.magnification
    }
    var cValue: rm_paraxial_image_f32 {
        rm_paraxial_image_f32(distance: distance, magnification: magnification)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(distance))
        all.append(Double(magnification))
        return all
    }
}

/// The C type `rm_paraxial_cardinal_points_result` as a value.
public struct CardinalPointsResult: Sendable, Equatable {
    public var power: Double
    public var frontFocalPoint: Double
    public var backFocalPoint: Double
    public var frontPrincipalPoint: Double
    public var backPrincipalPoint: Double
    public var frontNodalPoint: Double
    public var backNodalPoint: Double
    public init(power: Double, frontFocalPoint: Double, backFocalPoint: Double, frontPrincipalPoint: Double, backPrincipalPoint: Double, frontNodalPoint: Double, backNodalPoint: Double) {
        self.power = power
        self.frontFocalPoint = frontFocalPoint
        self.backFocalPoint = backFocalPoint
        self.frontPrincipalPoint = frontPrincipalPoint
        self.backPrincipalPoint = backPrincipalPoint
        self.frontNodalPoint = frontNodalPoint
        self.backNodalPoint = backNodalPoint
    }
    init(_ c: rm_paraxial_cardinal_points_result) {
        self.power = c.power
        self.frontFocalPoint = c.front_focal_point
        self.backFocalPoint = c.back_focal_point
        self.frontPrincipalPoint = c.front_principal_point
        self.backPrincipalPoint = c.back_principal_point
        self.frontNodalPoint = c.front_nodal_point
        self.backNodalPoint = c.back_nodal_point
    }
    var cValue: rm_paraxial_cardinal_points_result {
        rm_paraxial_cardinal_points_result(power: power, front_focal_point: frontFocalPoint, back_focal_point: backFocalPoint, front_principal_point: frontPrincipalPoint, back_principal_point: backPrincipalPoint, front_nodal_point: frontNodalPoint, back_nodal_point: backNodalPoint)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(power))
        all.append(Double(frontFocalPoint))
        all.append(Double(backFocalPoint))
        all.append(Double(frontPrincipalPoint))
        all.append(Double(backPrincipalPoint))
        all.append(Double(frontNodalPoint))
        all.append(Double(backNodalPoint))
        return all
    }
}

/// The C type `rm_paraxial_cardinal_points_result_f32` as a value.
public struct CardinalPointsResultF32: Sendable, Equatable {
    public var power: Float
    public var frontFocalPoint: Float
    public var backFocalPoint: Float
    public var frontPrincipalPoint: Float
    public var backPrincipalPoint: Float
    public var frontNodalPoint: Float
    public var backNodalPoint: Float
    public init(power: Float, frontFocalPoint: Float, backFocalPoint: Float, frontPrincipalPoint: Float, backPrincipalPoint: Float, frontNodalPoint: Float, backNodalPoint: Float) {
        self.power = power
        self.frontFocalPoint = frontFocalPoint
        self.backFocalPoint = backFocalPoint
        self.frontPrincipalPoint = frontPrincipalPoint
        self.backPrincipalPoint = backPrincipalPoint
        self.frontNodalPoint = frontNodalPoint
        self.backNodalPoint = backNodalPoint
    }
    init(_ c: rm_paraxial_cardinal_points_result_f32) {
        self.power = c.power
        self.frontFocalPoint = c.front_focal_point
        self.backFocalPoint = c.back_focal_point
        self.frontPrincipalPoint = c.front_principal_point
        self.backPrincipalPoint = c.back_principal_point
        self.frontNodalPoint = c.front_nodal_point
        self.backNodalPoint = c.back_nodal_point
    }
    var cValue: rm_paraxial_cardinal_points_result_f32 {
        rm_paraxial_cardinal_points_result_f32(power: power, front_focal_point: frontFocalPoint, back_focal_point: backFocalPoint, front_principal_point: frontPrincipalPoint, back_principal_point: backPrincipalPoint, front_nodal_point: frontNodalPoint, back_nodal_point: backNodalPoint)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(power))
        all.append(Double(frontFocalPoint))
        all.append(Double(backFocalPoint))
        all.append(Double(frontPrincipalPoint))
        all.append(Double(backPrincipalPoint))
        all.append(Double(frontNodalPoint))
        all.append(Double(backNodalPoint))
        return all
    }
}

/// The C type `rm_paraxial_seidel_sums` as a value.
public struct SeidelSums: Sendable, Equatable {
    public var spherical: Double
    public var coma: Double
    public var astigmatism: Double
    public var petzval: Double
    public var distortion: Double
    public init(spherical: Double, coma: Double, astigmatism: Double, petzval: Double, distortion: Double) {
        self.spherical = spherical
        self.coma = coma
        self.astigmatism = astigmatism
        self.petzval = petzval
        self.distortion = distortion
    }
    init(_ c: rm_paraxial_seidel_sums) {
        self.spherical = c.spherical
        self.coma = c.coma
        self.astigmatism = c.astigmatism
        self.petzval = c.petzval
        self.distortion = c.distortion
    }
    var cValue: rm_paraxial_seidel_sums {
        rm_paraxial_seidel_sums(spherical: spherical, coma: coma, astigmatism: astigmatism, petzval: petzval, distortion: distortion)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(spherical))
        all.append(Double(coma))
        all.append(Double(astigmatism))
        all.append(Double(petzval))
        all.append(Double(distortion))
        return all
    }
}

/// The C type `rm_paraxial_seidel_sums_f32` as a value.
public struct SeidelSumsF32: Sendable, Equatable {
    public var spherical: Float
    public var coma: Float
    public var astigmatism: Float
    public var petzval: Float
    public var distortion: Float
    public init(spherical: Float, coma: Float, astigmatism: Float, petzval: Float, distortion: Float) {
        self.spherical = spherical
        self.coma = coma
        self.astigmatism = astigmatism
        self.petzval = petzval
        self.distortion = distortion
    }
    init(_ c: rm_paraxial_seidel_sums_f32) {
        self.spherical = c.spherical
        self.coma = c.coma
        self.astigmatism = c.astigmatism
        self.petzval = c.petzval
        self.distortion = c.distortion
    }
    var cValue: rm_paraxial_seidel_sums_f32 {
        rm_paraxial_seidel_sums_f32(spherical: spherical, coma: coma, astigmatism: astigmatism, petzval: petzval, distortion: distortion)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(spherical))
        all.append(Double(coma))
        all.append(Double(astigmatism))
        all.append(Double(petzval))
        all.append(Double(distortion))
        return all
    }
}

/// The C type `rm_measured` as a value.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ c: rm_measured) {
        self.value = c.value
        self.stdDev = c.std_dev
    }
    var cValue: rm_measured {
        rm_measured(value: value, std_dev: stdDev)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(value))
        all.append(Double(stdDev))
        return all
    }
}

/// The C type `rm_measured_out` as a value.
public struct MeasuredOut: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public var note: Int32
    public init(value: Double, stdDev: Double, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ c: rm_measured_out) {
        self.value = c.value
        self.stdDev = c.std_dev
        self.note = c.note
    }
    var cValue: rm_measured_out {
        rm_measured_out(value: value, std_dev: stdDev, note: note)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(value))
        all.append(Double(stdDev))
        all.append(Double(note))
        return all
    }
}

/// The C type `rm_measured_f32` as a value.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ c: rm_measured_f32) {
        self.value = c.value
        self.stdDev = c.std_dev
    }
    var cValue: rm_measured_f32 {
        rm_measured_f32(value: value, std_dev: stdDev)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(value))
        all.append(Double(stdDev))
        return all
    }
}

/// The C type `rm_measured_out_f32` as a value.
public struct MeasuredOutF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32
    public init(value: Float, stdDev: Float, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ c: rm_measured_out_f32) {
        self.value = c.value
        self.stdDev = c.std_dev
        self.note = c.note
    }
    var cValue: rm_measured_out_f32 {
        rm_measured_out_f32(value: value, std_dev: stdDev, note: note)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all.append(Double(value))
        all.append(Double(stdDev))
        all.append(Double(note))
        return all
    }
}

/// The C type `rm_paraxial_measured_ray_matrix` as a value.
public struct MeasuredRayMatrix: Sendable, Equatable {
    public var a: Measured
    public var b: Measured
    public var c: Measured
    public var d: Measured
    public init(a: Measured, b: Measured, c: Measured, d: Measured) {
        self.a = a
        self.b = b
        self.c = c
        self.d = d
    }
    init(_ c: rm_paraxial_measured_ray_matrix) {
        self.a = Measured(c.a)
        self.b = Measured(c.b)
        self.c = Measured(c.c)
        self.d = Measured(c.d)
    }
    var cValue: rm_paraxial_measured_ray_matrix {
        rm_paraxial_measured_ray_matrix(a: a.cValue, b: b.cValue, c: c.cValue, d: d.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += a.flat
        all += b.flat
        all += c.flat
        all += d.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_complex` as a value.
public struct MeasuredComplex: Sendable, Equatable {
    public var re: Measured
    public var im: Measured
    public init(re: Measured, im: Measured) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_paraxial_measured_complex) {
        self.re = Measured(c.re)
        self.im = Measured(c.im)
    }
    var cValue: rm_paraxial_measured_complex {
        rm_paraxial_measured_complex(re: re.cValue, im: im.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += re.flat
        all += im.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_ray` as a value.
public struct MeasuredRay: Sendable, Equatable {
    public var height: Measured
    public var slope: Measured
    public init(height: Measured, slope: Measured) {
        self.height = height
        self.slope = slope
    }
    init(_ c: rm_paraxial_measured_ray) {
        self.height = Measured(c.height)
        self.slope = Measured(c.slope)
    }
    var cValue: rm_paraxial_measured_ray {
        rm_paraxial_measured_ray(height: height.cValue, slope: slope.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += height.flat
        all += slope.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_waist` as a value.
public struct MeasuredWaist: Sendable, Equatable {
    public var radius: Measured
    public var position: Measured
    public init(radius: Measured, position: Measured) {
        self.radius = radius
        self.position = position
    }
    init(_ c: rm_paraxial_measured_waist) {
        self.radius = Measured(c.radius)
        self.position = Measured(c.position)
    }
    var cValue: rm_paraxial_measured_waist {
        rm_paraxial_measured_waist(radius: radius.cValue, position: position.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += radius.flat
        all += position.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_seidel_sums` as a value.
public struct MeasuredSeidelSums: Sendable, Equatable {
    public var spherical: Measured
    public var coma: Measured
    public var astigmatism: Measured
    public var petzval: Measured
    public var distortion: Measured
    public init(spherical: Measured, coma: Measured, astigmatism: Measured, petzval: Measured, distortion: Measured) {
        self.spherical = spherical
        self.coma = coma
        self.astigmatism = astigmatism
        self.petzval = petzval
        self.distortion = distortion
    }
    init(_ c: rm_paraxial_measured_seidel_sums) {
        self.spherical = Measured(c.spherical)
        self.coma = Measured(c.coma)
        self.astigmatism = Measured(c.astigmatism)
        self.petzval = Measured(c.petzval)
        self.distortion = Measured(c.distortion)
    }
    var cValue: rm_paraxial_measured_seidel_sums {
        rm_paraxial_measured_seidel_sums(spherical: spherical.cValue, coma: coma.cValue, astigmatism: astigmatism.cValue, petzval: petzval.cValue, distortion: distortion.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += spherical.flat
        all += coma.flat
        all += astigmatism.flat
        all += petzval.flat
        all += distortion.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_ray_matrix` as a value.
public struct MeasuredOutRayMatrix: Sendable, Equatable {
    public var a: MeasuredOut
    public var b: MeasuredOut
    public var c: MeasuredOut
    public var d: MeasuredOut
    public init(a: MeasuredOut, b: MeasuredOut, c: MeasuredOut, d: MeasuredOut) {
        self.a = a
        self.b = b
        self.c = c
        self.d = d
    }
    init(_ c: rm_paraxial_measured_out_ray_matrix) {
        self.a = MeasuredOut(c.a)
        self.b = MeasuredOut(c.b)
        self.c = MeasuredOut(c.c)
        self.d = MeasuredOut(c.d)
    }
    var cValue: rm_paraxial_measured_out_ray_matrix {
        rm_paraxial_measured_out_ray_matrix(a: a.cValue, b: b.cValue, c: c.cValue, d: d.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += a.flat
        all += b.flat
        all += c.flat
        all += d.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_complex` as a value.
public struct MeasuredOutComplex: Sendable, Equatable {
    public var re: MeasuredOut
    public var im: MeasuredOut
    public init(re: MeasuredOut, im: MeasuredOut) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_paraxial_measured_out_complex) {
        self.re = MeasuredOut(c.re)
        self.im = MeasuredOut(c.im)
    }
    var cValue: rm_paraxial_measured_out_complex {
        rm_paraxial_measured_out_complex(re: re.cValue, im: im.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += re.flat
        all += im.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_ray` as a value.
public struct MeasuredOutRay: Sendable, Equatable {
    public var height: MeasuredOut
    public var slope: MeasuredOut
    public init(height: MeasuredOut, slope: MeasuredOut) {
        self.height = height
        self.slope = slope
    }
    init(_ c: rm_paraxial_measured_out_ray) {
        self.height = MeasuredOut(c.height)
        self.slope = MeasuredOut(c.slope)
    }
    var cValue: rm_paraxial_measured_out_ray {
        rm_paraxial_measured_out_ray(height: height.cValue, slope: slope.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += height.flat
        all += slope.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_waist` as a value.
public struct MeasuredOutWaist: Sendable, Equatable {
    public var radius: MeasuredOut
    public var position: MeasuredOut
    public init(radius: MeasuredOut, position: MeasuredOut) {
        self.radius = radius
        self.position = position
    }
    init(_ c: rm_paraxial_measured_out_waist) {
        self.radius = MeasuredOut(c.radius)
        self.position = MeasuredOut(c.position)
    }
    var cValue: rm_paraxial_measured_out_waist {
        rm_paraxial_measured_out_waist(radius: radius.cValue, position: position.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += radius.flat
        all += position.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_image` as a value.
public struct MeasuredOutImage: Sendable, Equatable {
    public var distance: MeasuredOut
    public var magnification: MeasuredOut
    public init(distance: MeasuredOut, magnification: MeasuredOut) {
        self.distance = distance
        self.magnification = magnification
    }
    init(_ c: rm_paraxial_measured_out_image) {
        self.distance = MeasuredOut(c.distance)
        self.magnification = MeasuredOut(c.magnification)
    }
    var cValue: rm_paraxial_measured_out_image {
        rm_paraxial_measured_out_image(distance: distance.cValue, magnification: magnification.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += distance.flat
        all += magnification.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_pair` as a value.
public struct MeasuredOutPair: Sendable, Equatable {
    public var first: MeasuredOut
    public var second: MeasuredOut
    public init(first: MeasuredOut, second: MeasuredOut) {
        self.first = first
        self.second = second
    }
    init(_ c: rm_paraxial_measured_out_pair) {
        self.first = MeasuredOut(c.first)
        self.second = MeasuredOut(c.second)
    }
    var cValue: rm_paraxial_measured_out_pair {
        rm_paraxial_measured_out_pair(first: first.cValue, second: second.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += first.flat
        all += second.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_seidel_sums` as a value.
public struct MeasuredOutSeidelSums: Sendable, Equatable {
    public var spherical: MeasuredOut
    public var coma: MeasuredOut
    public var astigmatism: MeasuredOut
    public var petzval: MeasuredOut
    public var distortion: MeasuredOut
    public init(spherical: MeasuredOut, coma: MeasuredOut, astigmatism: MeasuredOut, petzval: MeasuredOut, distortion: MeasuredOut) {
        self.spherical = spherical
        self.coma = coma
        self.astigmatism = astigmatism
        self.petzval = petzval
        self.distortion = distortion
    }
    init(_ c: rm_paraxial_measured_out_seidel_sums) {
        self.spherical = MeasuredOut(c.spherical)
        self.coma = MeasuredOut(c.coma)
        self.astigmatism = MeasuredOut(c.astigmatism)
        self.petzval = MeasuredOut(c.petzval)
        self.distortion = MeasuredOut(c.distortion)
    }
    var cValue: rm_paraxial_measured_out_seidel_sums {
        rm_paraxial_measured_out_seidel_sums(spherical: spherical.cValue, coma: coma.cValue, astigmatism: astigmatism.cValue, petzval: petzval.cValue, distortion: distortion.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += spherical.flat
        all += coma.flat
        all += astigmatism.flat
        all += petzval.flat
        all += distortion.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_cardinal_points` as a value.
public struct MeasuredOutCardinalPoints: Sendable, Equatable {
    public var power: MeasuredOut
    public var frontFocalPoint: MeasuredOut
    public var backFocalPoint: MeasuredOut
    public var frontPrincipalPoint: MeasuredOut
    public var backPrincipalPoint: MeasuredOut
    public var frontNodalPoint: MeasuredOut
    public var backNodalPoint: MeasuredOut
    public init(power: MeasuredOut, frontFocalPoint: MeasuredOut, backFocalPoint: MeasuredOut, frontPrincipalPoint: MeasuredOut, backPrincipalPoint: MeasuredOut, frontNodalPoint: MeasuredOut, backNodalPoint: MeasuredOut) {
        self.power = power
        self.frontFocalPoint = frontFocalPoint
        self.backFocalPoint = backFocalPoint
        self.frontPrincipalPoint = frontPrincipalPoint
        self.backPrincipalPoint = backPrincipalPoint
        self.frontNodalPoint = frontNodalPoint
        self.backNodalPoint = backNodalPoint
    }
    init(_ c: rm_paraxial_measured_out_cardinal_points) {
        self.power = MeasuredOut(c.power)
        self.frontFocalPoint = MeasuredOut(c.front_focal_point)
        self.backFocalPoint = MeasuredOut(c.back_focal_point)
        self.frontPrincipalPoint = MeasuredOut(c.front_principal_point)
        self.backPrincipalPoint = MeasuredOut(c.back_principal_point)
        self.frontNodalPoint = MeasuredOut(c.front_nodal_point)
        self.backNodalPoint = MeasuredOut(c.back_nodal_point)
    }
    var cValue: rm_paraxial_measured_out_cardinal_points {
        rm_paraxial_measured_out_cardinal_points(power: power.cValue, front_focal_point: frontFocalPoint.cValue, back_focal_point: backFocalPoint.cValue, front_principal_point: frontPrincipalPoint.cValue, back_principal_point: backPrincipalPoint.cValue, front_nodal_point: frontNodalPoint.cValue, back_nodal_point: backNodalPoint.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += power.flat
        all += frontFocalPoint.flat
        all += backFocalPoint.flat
        all += frontPrincipalPoint.flat
        all += backPrincipalPoint.flat
        all += frontNodalPoint.flat
        all += backNodalPoint.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_ray_matrix_f32` as a value.
public struct MeasuredRayMatrixF32: Sendable, Equatable {
    public var a: MeasuredF32
    public var b: MeasuredF32
    public var c: MeasuredF32
    public var d: MeasuredF32
    public init(a: MeasuredF32, b: MeasuredF32, c: MeasuredF32, d: MeasuredF32) {
        self.a = a
        self.b = b
        self.c = c
        self.d = d
    }
    init(_ c: rm_paraxial_measured_ray_matrix_f32) {
        self.a = MeasuredF32(c.a)
        self.b = MeasuredF32(c.b)
        self.c = MeasuredF32(c.c)
        self.d = MeasuredF32(c.d)
    }
    var cValue: rm_paraxial_measured_ray_matrix_f32 {
        rm_paraxial_measured_ray_matrix_f32(a: a.cValue, b: b.cValue, c: c.cValue, d: d.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += a.flat
        all += b.flat
        all += c.flat
        all += d.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_complex_f32` as a value.
public struct MeasuredComplexF32: Sendable, Equatable {
    public var re: MeasuredF32
    public var im: MeasuredF32
    public init(re: MeasuredF32, im: MeasuredF32) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_paraxial_measured_complex_f32) {
        self.re = MeasuredF32(c.re)
        self.im = MeasuredF32(c.im)
    }
    var cValue: rm_paraxial_measured_complex_f32 {
        rm_paraxial_measured_complex_f32(re: re.cValue, im: im.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += re.flat
        all += im.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_ray_f32` as a value.
public struct MeasuredRayF32: Sendable, Equatable {
    public var height: MeasuredF32
    public var slope: MeasuredF32
    public init(height: MeasuredF32, slope: MeasuredF32) {
        self.height = height
        self.slope = slope
    }
    init(_ c: rm_paraxial_measured_ray_f32) {
        self.height = MeasuredF32(c.height)
        self.slope = MeasuredF32(c.slope)
    }
    var cValue: rm_paraxial_measured_ray_f32 {
        rm_paraxial_measured_ray_f32(height: height.cValue, slope: slope.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += height.flat
        all += slope.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_waist_f32` as a value.
public struct MeasuredWaistF32: Sendable, Equatable {
    public var radius: MeasuredF32
    public var position: MeasuredF32
    public init(radius: MeasuredF32, position: MeasuredF32) {
        self.radius = radius
        self.position = position
    }
    init(_ c: rm_paraxial_measured_waist_f32) {
        self.radius = MeasuredF32(c.radius)
        self.position = MeasuredF32(c.position)
    }
    var cValue: rm_paraxial_measured_waist_f32 {
        rm_paraxial_measured_waist_f32(radius: radius.cValue, position: position.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += radius.flat
        all += position.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_seidel_sums_f32` as a value.
public struct MeasuredSeidelSumsF32: Sendable, Equatable {
    public var spherical: MeasuredF32
    public var coma: MeasuredF32
    public var astigmatism: MeasuredF32
    public var petzval: MeasuredF32
    public var distortion: MeasuredF32
    public init(spherical: MeasuredF32, coma: MeasuredF32, astigmatism: MeasuredF32, petzval: MeasuredF32, distortion: MeasuredF32) {
        self.spherical = spherical
        self.coma = coma
        self.astigmatism = astigmatism
        self.petzval = petzval
        self.distortion = distortion
    }
    init(_ c: rm_paraxial_measured_seidel_sums_f32) {
        self.spherical = MeasuredF32(c.spherical)
        self.coma = MeasuredF32(c.coma)
        self.astigmatism = MeasuredF32(c.astigmatism)
        self.petzval = MeasuredF32(c.petzval)
        self.distortion = MeasuredF32(c.distortion)
    }
    var cValue: rm_paraxial_measured_seidel_sums_f32 {
        rm_paraxial_measured_seidel_sums_f32(spherical: spherical.cValue, coma: coma.cValue, astigmatism: astigmatism.cValue, petzval: petzval.cValue, distortion: distortion.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += spherical.flat
        all += coma.flat
        all += astigmatism.flat
        all += petzval.flat
        all += distortion.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_ray_matrix_f32` as a value.
public struct MeasuredOutRayMatrixF32: Sendable, Equatable {
    public var a: MeasuredOutF32
    public var b: MeasuredOutF32
    public var c: MeasuredOutF32
    public var d: MeasuredOutF32
    public init(a: MeasuredOutF32, b: MeasuredOutF32, c: MeasuredOutF32, d: MeasuredOutF32) {
        self.a = a
        self.b = b
        self.c = c
        self.d = d
    }
    init(_ c: rm_paraxial_measured_out_ray_matrix_f32) {
        self.a = MeasuredOutF32(c.a)
        self.b = MeasuredOutF32(c.b)
        self.c = MeasuredOutF32(c.c)
        self.d = MeasuredOutF32(c.d)
    }
    var cValue: rm_paraxial_measured_out_ray_matrix_f32 {
        rm_paraxial_measured_out_ray_matrix_f32(a: a.cValue, b: b.cValue, c: c.cValue, d: d.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += a.flat
        all += b.flat
        all += c.flat
        all += d.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_complex_f32` as a value.
public struct MeasuredOutComplexF32: Sendable, Equatable {
    public var re: MeasuredOutF32
    public var im: MeasuredOutF32
    public init(re: MeasuredOutF32, im: MeasuredOutF32) {
        self.re = re
        self.im = im
    }
    init(_ c: rm_paraxial_measured_out_complex_f32) {
        self.re = MeasuredOutF32(c.re)
        self.im = MeasuredOutF32(c.im)
    }
    var cValue: rm_paraxial_measured_out_complex_f32 {
        rm_paraxial_measured_out_complex_f32(re: re.cValue, im: im.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += re.flat
        all += im.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_ray_f32` as a value.
public struct MeasuredOutRayF32: Sendable, Equatable {
    public var height: MeasuredOutF32
    public var slope: MeasuredOutF32
    public init(height: MeasuredOutF32, slope: MeasuredOutF32) {
        self.height = height
        self.slope = slope
    }
    init(_ c: rm_paraxial_measured_out_ray_f32) {
        self.height = MeasuredOutF32(c.height)
        self.slope = MeasuredOutF32(c.slope)
    }
    var cValue: rm_paraxial_measured_out_ray_f32 {
        rm_paraxial_measured_out_ray_f32(height: height.cValue, slope: slope.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += height.flat
        all += slope.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_waist_f32` as a value.
public struct MeasuredOutWaistF32: Sendable, Equatable {
    public var radius: MeasuredOutF32
    public var position: MeasuredOutF32
    public init(radius: MeasuredOutF32, position: MeasuredOutF32) {
        self.radius = radius
        self.position = position
    }
    init(_ c: rm_paraxial_measured_out_waist_f32) {
        self.radius = MeasuredOutF32(c.radius)
        self.position = MeasuredOutF32(c.position)
    }
    var cValue: rm_paraxial_measured_out_waist_f32 {
        rm_paraxial_measured_out_waist_f32(radius: radius.cValue, position: position.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += radius.flat
        all += position.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_image_f32` as a value.
public struct MeasuredOutImageF32: Sendable, Equatable {
    public var distance: MeasuredOutF32
    public var magnification: MeasuredOutF32
    public init(distance: MeasuredOutF32, magnification: MeasuredOutF32) {
        self.distance = distance
        self.magnification = magnification
    }
    init(_ c: rm_paraxial_measured_out_image_f32) {
        self.distance = MeasuredOutF32(c.distance)
        self.magnification = MeasuredOutF32(c.magnification)
    }
    var cValue: rm_paraxial_measured_out_image_f32 {
        rm_paraxial_measured_out_image_f32(distance: distance.cValue, magnification: magnification.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += distance.flat
        all += magnification.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_pair_f32` as a value.
public struct MeasuredOutPairF32: Sendable, Equatable {
    public var first: MeasuredOutF32
    public var second: MeasuredOutF32
    public init(first: MeasuredOutF32, second: MeasuredOutF32) {
        self.first = first
        self.second = second
    }
    init(_ c: rm_paraxial_measured_out_pair_f32) {
        self.first = MeasuredOutF32(c.first)
        self.second = MeasuredOutF32(c.second)
    }
    var cValue: rm_paraxial_measured_out_pair_f32 {
        rm_paraxial_measured_out_pair_f32(first: first.cValue, second: second.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += first.flat
        all += second.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_seidel_sums_f32` as a value.
public struct MeasuredOutSeidelSumsF32: Sendable, Equatable {
    public var spherical: MeasuredOutF32
    public var coma: MeasuredOutF32
    public var astigmatism: MeasuredOutF32
    public var petzval: MeasuredOutF32
    public var distortion: MeasuredOutF32
    public init(spherical: MeasuredOutF32, coma: MeasuredOutF32, astigmatism: MeasuredOutF32, petzval: MeasuredOutF32, distortion: MeasuredOutF32) {
        self.spherical = spherical
        self.coma = coma
        self.astigmatism = astigmatism
        self.petzval = petzval
        self.distortion = distortion
    }
    init(_ c: rm_paraxial_measured_out_seidel_sums_f32) {
        self.spherical = MeasuredOutF32(c.spherical)
        self.coma = MeasuredOutF32(c.coma)
        self.astigmatism = MeasuredOutF32(c.astigmatism)
        self.petzval = MeasuredOutF32(c.petzval)
        self.distortion = MeasuredOutF32(c.distortion)
    }
    var cValue: rm_paraxial_measured_out_seidel_sums_f32 {
        rm_paraxial_measured_out_seidel_sums_f32(spherical: spherical.cValue, coma: coma.cValue, astigmatism: astigmatism.cValue, petzval: petzval.cValue, distortion: distortion.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += spherical.flat
        all += coma.flat
        all += astigmatism.flat
        all += petzval.flat
        all += distortion.flat
        return all
    }
}

/// The C type `rm_paraxial_measured_out_cardinal_points_f32` as a value.
public struct MeasuredOutCardinalPointsF32: Sendable, Equatable {
    public var power: MeasuredOutF32
    public var frontFocalPoint: MeasuredOutF32
    public var backFocalPoint: MeasuredOutF32
    public var frontPrincipalPoint: MeasuredOutF32
    public var backPrincipalPoint: MeasuredOutF32
    public var frontNodalPoint: MeasuredOutF32
    public var backNodalPoint: MeasuredOutF32
    public init(power: MeasuredOutF32, frontFocalPoint: MeasuredOutF32, backFocalPoint: MeasuredOutF32, frontPrincipalPoint: MeasuredOutF32, backPrincipalPoint: MeasuredOutF32, frontNodalPoint: MeasuredOutF32, backNodalPoint: MeasuredOutF32) {
        self.power = power
        self.frontFocalPoint = frontFocalPoint
        self.backFocalPoint = backFocalPoint
        self.frontPrincipalPoint = frontPrincipalPoint
        self.backPrincipalPoint = backPrincipalPoint
        self.frontNodalPoint = frontNodalPoint
        self.backNodalPoint = backNodalPoint
    }
    init(_ c: rm_paraxial_measured_out_cardinal_points_f32) {
        self.power = MeasuredOutF32(c.power)
        self.frontFocalPoint = MeasuredOutF32(c.front_focal_point)
        self.backFocalPoint = MeasuredOutF32(c.back_focal_point)
        self.frontPrincipalPoint = MeasuredOutF32(c.front_principal_point)
        self.backPrincipalPoint = MeasuredOutF32(c.back_principal_point)
        self.frontNodalPoint = MeasuredOutF32(c.front_nodal_point)
        self.backNodalPoint = MeasuredOutF32(c.back_nodal_point)
    }
    var cValue: rm_paraxial_measured_out_cardinal_points_f32 {
        rm_paraxial_measured_out_cardinal_points_f32(power: power.cValue, front_focal_point: frontFocalPoint.cValue, back_focal_point: backFocalPoint.cValue, front_principal_point: frontPrincipalPoint.cValue, back_principal_point: backPrincipalPoint.cValue, front_nodal_point: frontNodalPoint.cValue, back_nodal_point: backNodalPoint.cValue)
    }
    /// The numbers of the fields in order, for the replay of data files.
    var flat: [Double] {
        var all: [Double] = []
        all += power.flat
        all += frontFocalPoint.flat
        all += backFocalPoint.flat
        all += frontPrincipalPoint.flat
        all += backPrincipalPoint.flat
        all += frontNodalPoint.flat
        all += backNodalPoint.flat
        return all
    }
}
