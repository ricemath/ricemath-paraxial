package main
import ("fmt"; "errors"; "math"; paraxial "ricemath.com/paraxial")
func main() {
func() {
	m := paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)
	q, err := paraxial.TransformQ(m, paraxial.NewComplex(0.0, 1.0))
	if err != nil {
		panic(err)
	}
	fmt.Printf("transform_q: %.10g %.10g\n", q.Re, q.Im)
}()
fmt.Println("example 0 done")
func() {
	_, err := paraxial.Propagation(math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, paraxial.ErrInvalidInput))
	var detail *paraxial.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}()
fmt.Println("example 1 done")
func() {
m, err := paraxial.Propagation(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 2 done")
func() {
m, err := paraxial.ThinLens(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 3 done")
func() {
m, err := paraxial.CurvedMirror(2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 4 done")
func() {
m, err := paraxial.CurvedInterface(10.0, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 5 done")
func() {
second := paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)
first := paraxial.NewRayMatrix(1.0, 0.5, 0.0, 1.0)
m, err := paraxial.Compose(second, first)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 6 done")
func() {
m, err := paraxial.GrinMedium(0.1, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 7 done")
func() {
m := paraxial.NewRayMatrix(1.0, 0.5, 0.0, 1.0)
p, err := paraxial.MatrixPower(m, 3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", p)
}()
fmt.Println("example 8 done")
func() {
elements := []paraxial.RayMatrix[float64]{
	paraxial.NewRayMatrix(1.0, 0.2, 0.0, 1.0),
	paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0),
}
m, err := paraxial.SystemMatrix(elements)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 9 done")
func() {
m := paraxial.NewRayMatrix(1.0, 0.2, -10.0, -1.0)
r, err := paraxial.TraceRay(m, paraxial.NewRay(0.001, 0.01))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
}()
fmt.Println("example 10 done")
func() {
r, err := paraxial.RealRefract(2.0, 1.0, 1.5, paraxial.NewRay(0.01, 0.0))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
}()
fmt.Println("example 11 done")
func() {
r, err := paraxial.RealTransfer(0.1, paraxial.NewRay(0.01, 0.05))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
}()
fmt.Println("example 12 done")
func() {
m := paraxial.NewRayMatrix(2.0, 1.0, 1.0, 1.0)
d, err := paraxial.Determinant(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", d)
}()
fmt.Println("example 13 done")
func() {
r, err := paraxial.RayleighRange(0.001, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
}()
fmt.Println("example 14 done")
func() {
w, err := paraxial.BeamRadius(0.001, 2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
}()
fmt.Println("example 15 done")
func() {
c, err := paraxial.WavefrontCurvature(2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
}()
fmt.Println("example 16 done")
func() {
g, err := paraxial.GouyPhase(2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
}()
fmt.Println("example 17 done")
func() {
t, err := paraxial.DivergenceHalfAngle(0.001, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", t)
}()
fmt.Println("example 18 done")
func() {
w, err := paraxial.WaistFromBeam(0.0012, 0.4, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
}()
fmt.Println("example 19 done")
func() {
r, err := paraxial.RayleighRangeM2(0.001, 1.064e-6, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
}()
fmt.Println("example 20 done")
func() {
t, err := paraxial.DivergenceHalfAngleM2(0.001, 1.064e-6, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", t)
}()
fmt.Println("example 21 done")
func() {
g, err := paraxial.GouyPhaseHermiteGauss(2.95, 3.0, 1, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
}()
fmt.Println("example 22 done")
func() {
g, err := paraxial.GouyPhaseLaguerreGauss(2.95, 3.0, 1, -2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
}()
fmt.Println("example 23 done")
func() {
a, err := paraxial.HermiteGaussAmplitude(1, 0, 0.0005, 0.0, 0.0, 1e-3, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", a.Re, a.Im)
}()
fmt.Println("example 24 done")
func() {
i, err := paraxial.HermiteGaussIntensity(0, 0, 0.0, 0.0, 0.0, 1e-3, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", i)
}()
fmt.Println("example 25 done")
func() {
b, err := paraxial.LaguerreGaussAmplitude(1, 2, 0.0005, 0.3, 0.2, 1e-3, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", b.Re, b.Im)
}()
fmt.Println("example 26 done")
func() {
j, err := paraxial.LaguerreGaussIntensity(1, 2, 0.0005, 0.3, 0.2, 1e-3, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", j)
}()
fmt.Println("example 27 done")
func() {
c, err := paraxial.EllipticalGaussAmplitude(0.0005, 0.0, 0.2, 1e-3, 2e-3, 0.0, 0.0, 1e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", c.Re, c.Im)
}()
fmt.Println("example 28 done")
func() {
r, err := paraxial.RayleighRangeU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 29 done")
func() {
r, err := paraxial.RayleighRangePropagate([]float64{0.001, 1.064e-06, 1.0}, []float64{1e-05, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 30 done")
func() {
r, err := paraxial.BeamRadiusU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 2.0, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 31 done")
func() {
r, err := paraxial.BeamRadiusPropagate([]float64{0.001, 2.0, 1.5}, []float64{1e-05, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 32 done")
func() {
r, err := paraxial.WavefrontCurvatureU(paraxial.Measured[float64]{Value: 2.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 33 done")
func() {
r, err := paraxial.WavefrontCurvaturePropagate([]float64{2.0, 1.5}, []float64{0.1, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 34 done")
func() {
r, err := paraxial.GouyPhaseU(paraxial.Measured[float64]{Value: 2.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 35 done")
func() {
r, err := paraxial.GouyPhasePropagate([]float64{2.0, 1.5}, []float64{0.1, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 36 done")
func() {
r, err := paraxial.DivergenceHalfAngleU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 37 done")
func() {
r, err := paraxial.DivergenceHalfAnglePropagate([]float64{0.001, 1.064e-06, 1.0}, []float64{1e-05, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 38 done")
func() {
r, err := paraxial.RayleighRangeM2U(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 39 done")
func() {
r, err := paraxial.RayleighRangeM2Propagate([]float64{0.001, 1.064e-06, 1.0, 1.5}, []float64{1e-05, 0.0, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 40 done")
func() {
r, err := paraxial.DivergenceHalfAngleM2U(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 41 done")
func() {
r, err := paraxial.DivergenceHalfAngleM2Propagate([]float64{0.001, 1.064e-06, 1.0, 1.5}, []float64{1e-05, 0.0, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 42 done")
func() {
r, err := paraxial.GouyPhaseHermiteGaussU(paraxial.Measured[float64]{Value: 2.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0}, 1, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 43 done")
func() {
r, err := paraxial.GouyPhaseHermiteGaussPropagate([]float64{2.0, 1.5}, []float64{0.1, 0.0}, nil, 1, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 44 done")
func() {
r, err := paraxial.GouyPhaseLaguerreGaussU(paraxial.Measured[float64]{Value: 2.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0}, 1, -2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 45 done")
func() {
r, err := paraxial.GouyPhaseLaguerreGaussPropagate([]float64{2.0, 1.5}, []float64{0.1, 0.0}, nil, 1, -2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 46 done")
func() {
r, err := paraxial.WaistFromBeamU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g %.6g %.6g\n", r.Radius.Value, r.Radius.StdDev, r.Position.Value, r.Position.StdDev)
}()
fmt.Println("example 47 done")
func() {
r, err := paraxial.WaistFromBeamPropagate([]float64{0.001, 0.5, 1.064e-06, 1.0}, []float64{1e-05, 0.0, 0.0, 0.0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g %.6g %.6g\n", r.Radius.Value, r.Radius.StdDev, r.Position.Value, r.Position.StdDev)
}()
fmt.Println("example 48 done")
func() {
m := paraxial.NewRayMatrix(1.0, 0.2, 0.0, 1.0)
q, err := paraxial.TransformQ(m, paraxial.NewComplex(0.0, 1.0))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", q)
}()
fmt.Println("example 49 done")
func() {
m := paraxial.NewRayMatrix(1.0, 0.2, -5.0, 0.0)
w, err := paraxial.WaistAfterSystem(m, paraxial.NewWaist(0.001, 0.0), 1.064e-6, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
}()
fmt.Println("example 50 done")
func() {
o, err := paraxial.ModeOverlap(paraxial.NewComplex(0.0, 0.3), paraxial.NewComplex(0.05, 0.4))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", o)
}()
fmt.Println("example 51 done")
func() {
d1, d2, err := paraxial.ModeMatchingDistances(0.0005, 0.001, 2.0, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", d1, d2)
}()
fmt.Println("example 52 done")
func() {
g, err := paraxial.GParameter(0.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
}()
fmt.Println("example 53 done")
func() {
w, err := paraxial.CavityWaist(0.5, 1.0, 1.0, 1.064e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
}()
fmt.Println("example 54 done")
func() {
x, y, err := paraxial.MirrorSpotRadii(0.5, 1.0, 1.0, 1.064e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", x, y)
}()
fmt.Println("example 55 done")
func() {
g, err := paraxial.GouyPhaseOnePass(0.5, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
}()
fmt.Println("example 56 done")
func() {
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
s, err := paraxial.RoundTripStability(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
}()
fmt.Println("example 57 done")
func() {
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
q, err := paraxial.RoundTripQ(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", q)
}()
fmt.Println("example 58 done")
func() {
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
g, err := paraxial.RoundTripGouy(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
}()
fmt.Println("example 59 done")
func() {
m, err := paraxial.ThickLensMatrix(10.0, -10.0, 0.01, 1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 60 done")
func() {
f, err := paraxial.ThickLensFocalLength(10.0, -10.0, 0.01, 1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", f)
}()
fmt.Println("example 61 done")
func() {
img, err := paraxial.ThinLensImage(0.1, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", img)
}()
fmt.Println("example 62 done")
func() {
v, err := paraxial.AbbeNumber(1.5168, 1.5224, 1.5143)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", v)
}()
fmt.Println("example 63 done")
func() {
p, err := paraxial.PartialDispersion(1.5228, 1.5168, 1.5224, 1.5143)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", p)
}()
fmt.Println("example 64 done")
func() {
s, err := paraxial.AxialColour(0.1, 64.17)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
}()
fmt.Println("example 65 done")
func() {
p1, p2, err := paraxial.AchromatPowers(10.0, 64.17, 36.37)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", p1, p2)
}()
fmt.Println("example 66 done")
func() {
s, err := paraxial.SecondarySpectrum(0.1, 0.5349, 64.17, 0.5600, 36.37)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
}()
fmt.Println("example 67 done")
func() {
m := paraxial.NewRayMatrix(1.0, 0.01, -10.0, 0.9)
c, err := paraxial.NewCardinalPoints(m, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
}()
fmt.Println("example 68 done")
func() {
m := paraxial.NewRayMatrix(1.0, 0.01, -10.0, 0.9)
img, err := paraxial.SystemImage(m, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", img)
}()
fmt.Println("example 69 done")
func() {
m, err := paraxial.MatrixFromCardinal(10.0, 0.003, -0.003, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 70 done")
func() {
s, err := paraxial.SurfaceSeidel(10.0, 1.0, 1.5, paraxial.NewRay(0.01, 0.0), paraxial.NewRay(0.0, 0.1))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
}()
fmt.Println("example 71 done")
func() {
marginal := paraxial.NewRay(0.01, 0.0)
chief := paraxial.NewRay(0.0, 0.1)
s, err := paraxial.SystemSeidel([]float64{10.0, -5.0}, []float64{1.0, 1.5, 1.0}, []float64{0.01}, marginal, chief)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
}()
fmt.Println("example 72 done")
func() {
sums := paraxial.SeidelSums[float64]{Spherical: 0.1, Coma: 0.02, Astigmatism: 0.01, Petzval: 0.005, Distortion: 0.0}
s, err := paraxial.StopShiftSeidel(sums, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
}()
fmt.Println("example 73 done")
func() {
s, err := paraxial.ThinLensSeidel(10.0, 1.5, 0.0, 0.0, 0.01, 0.001)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
}()
fmt.Println("example 74 done")
func() {
x, err := paraxial.BestFormShape(1.5, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", x)
}()
fmt.Println("example 75 done")
func() {
m := paraxial.NewRayMatrix(1.0, 0.1, 0.0, 1.0)
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 76 done")
func() {
m := paraxial.RayMatrixIdentity[float64]()
fmt.Printf("%.6g\n", m)
}()
fmt.Println("example 77 done")
func() {
r := paraxial.NewRay(0.002, 0.01)
fmt.Printf("%.6g\n", r)
}()
fmt.Println("example 78 done")
func() {
q := paraxial.NewComplex(0.1, 0.5)
fmt.Printf("%.6g\n", q)
}()
fmt.Println("example 79 done")
func() {
w := paraxial.NewWaist(0.001, -0.2)
fmt.Printf("%.6g\n", w)
}()
fmt.Println("example 80 done")
func() {
m, err := paraxial.NewMeasured(1.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Println(m.Value, m.StdDev)
}()
fmt.Println("example 81 done")
func() {
m := paraxial.Exact(2.0)
fmt.Println(m.Value, m.StdDev)
}()
fmt.Println("example 82 done")
func() {
in := []paraxial.Input[float64]{
	{Name: "a", Measured: paraxial.Measured[float64]{Value: 5, StdDev: 0.5}},
	{Name: "b", Measured: paraxial.Exact(6.0)},
}
r, err := paraxial.Propagate(1.0, []float64{2, -3}, in, nil)
if err != nil {
	panic(err)
}
fmt.Println(r)
}()
fmt.Println("example 83 done")
func() {
seams := []paraxial.Seam[float64]{{Name: "s", Decider: 1, StdDev: 1, Step: 0.005}}
in := []paraxial.Input[float64]{{Name: "a", Measured: paraxial.Measured[float64]{Value: 1, StdDev: 1}}}
o := paraxial.SeamOutput[float64]{Seams: []int{0}, Branches: []paraxial.Branch[float64]{
	{Value: 1, Gradient: []float64{1}}, {Value: 2, Gradient: []float64{2}},
}}
r, err := paraxial.PropagateSeams(in, nil, seams, []paraxial.SeamOutput[float64]{o})
if err != nil {
	panic(err)
}
fmt.Println(r[0])
}()
fmt.Println("example 84 done")
func() {
r, err := paraxial.AbbeNumberU(paraxial.Measured[float64]{Value: 1.5168, StdDev: 0.0001}, paraxial.Measured[float64]{Value: 1.5224, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5143, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 85 done")
func() {
r, err := paraxial.AbbeNumberPropagate([]float64{1.5168, 1.5224, 1.5143}, []float64{0.0001, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 86 done")
func() {
r, err := paraxial.AchromatPowersU(paraxial.Measured[float64]{Value: 10.0, StdDev: 0.1}, paraxial.Measured[float64]{Value: 64.0, StdDev: 0}, paraxial.Measured[float64]{Value: 36.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("Power1 %.6g %.6g\n", r.Power1.Value, r.Power1.StdDev)
fmt.Printf("Power2 %.6g %.6g\n", r.Power2.Value, r.Power2.StdDev)
}()
fmt.Println("example 87 done")
func() {
r, err := paraxial.AchromatPowersPropagate([]float64{10.0, 64.0, 36.0}, []float64{0.1, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("Power1 %.6g %.6g\n", r.Power1.Value, r.Power1.StdDev)
fmt.Printf("Power2 %.6g %.6g\n", r.Power2.Value, r.Power2.StdDev)
}()
fmt.Println("example 88 done")
func() {
r, err := paraxial.AxialColourU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001}, paraxial.Measured[float64]{Value: 64.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 89 done")
func() {
r, err := paraxial.AxialColourPropagate([]float64{0.1, 64.0}, []float64{0.001, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 90 done")
func() {
r, err := paraxial.BestFormShapeU(paraxial.Measured[float64]{Value: 1.5, StdDev: 0.01}, paraxial.Measured[float64]{Value: 0.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 91 done")
func() {
r, err := paraxial.BestFormShapePropagate([]float64{1.5, 0.0}, []float64{0.01, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 92 done")
func() {
r, err := paraxial.CavityWaistU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("Radius %.6g %.6g\n", r.Radius.Value, r.Radius.StdDev)
fmt.Printf("Position %.6g %.6g\n", r.Position.Value, r.Position.StdDev)
}()
fmt.Println("example 93 done")
func() {
r, err := paraxial.CavityWaistPropagate([]float64{0.5, 1.0, 1.0, 1.064e-06}, []float64{0.001, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("Radius %.6g %.6g\n", r.Radius.Value, r.Radius.StdDev)
fmt.Printf("Position %.6g %.6g\n", r.Position.Value, r.Position.StdDev)
}()
fmt.Println("example 94 done")
func() {
r, err := paraxial.CurvedInterfaceU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
}()
fmt.Println("example 95 done")
func() {
r, err := paraxial.CurvedInterfacePropagate([]float64{0.1, 1.0, 1.5}, []float64{0.001, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
}()
fmt.Println("example 96 done")
func() {
r, err := paraxial.CurvedMirrorU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
}()
fmt.Println("example 97 done")
func() {
r, err := paraxial.CurvedMirrorPropagate([]float64{0.5}, []float64{0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
}()
fmt.Println("example 98 done")
func() {
r, err := paraxial.GParameterU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 99 done")
func() {
r, err := paraxial.GParameterPropagate([]float64{0.5, 1.0}, []float64{0.001, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 100 done")
func() {
r, err := paraxial.GouyPhaseOnePassU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 101 done")
func() {
r, err := paraxial.GouyPhaseOnePassPropagate([]float64{0.5, 1.0, 1.0}, []float64{0.001, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 102 done")
func() {
r, err := paraxial.GrinMediumU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001}, paraxial.Measured[float64]{Value: 10.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
}()
fmt.Println("example 103 done")
func() {
r, err := paraxial.GrinMediumPropagate([]float64{0.1, 10.0}, []float64{0.001, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
}()
fmt.Println("example 104 done")
func() {
r, err := paraxial.ComposeU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}}, paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}})
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
}()
fmt.Println("example 105 done")
func() {
r, err := paraxial.ComposePropagate([]float64{1.0, 0.5, -0.2, 1.1, 1.0, 0.5, -0.2, 1.1}, []float64{0.01, 0, 0, 0, 0.01, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("A %.6g %.6g\n", r.A.Value, r.A.StdDev)
fmt.Printf("B %.6g %.6g\n", r.B.Value, r.B.StdDev)
fmt.Printf("C %.6g %.6g\n", r.C.Value, r.C.StdDev)
fmt.Printf("D %.6g %.6g\n", r.D.Value, r.D.StdDev)
}()
fmt.Println("example 106 done")
func() {
r, err := paraxial.DeterminantU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 107 done")
func() {
r, err := paraxial.DeterminantPropagate([]float64{1.0, 0.5, -0.2, 1.1}, []float64{0.01, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 108 done")
func() {
r, err := paraxial.PropagationU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.B.Value, r.B.StdDev)
}()
fmt.Println("example 109 done")
func() {
r, err := paraxial.PropagationPropagate([]float64{0.1}, []float64{0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.B.Value, r.B.StdDev)
}()
fmt.Println("example 110 done")
func() {
r, err := paraxial.ThinLensU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
}()
fmt.Println("example 111 done")
func() {
r, err := paraxial.ThinLensPropagate([]float64{0.1}, []float64{0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
}()
fmt.Println("example 112 done")
func() {
r, err := paraxial.RealTransferU(paraxial.Measured[float64]{Value: 0.2, StdDev: 0.01}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, Slope: paraxial.Measured[float64]{Value: 0.1, StdDev: 0.02}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Height.Value, r.Height.StdDev)
}()
fmt.Println("example 113 done")
func() {
r, err := paraxial.RealTransferPropagate([]float64{0.2, 0.5, 0.1}, []float64{0.01, 0, 0.02}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Height.Value, r.Height.StdDev)
}()
fmt.Println("example 114 done")
func() {
r, err := paraxial.TraceRayU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 0.003, StdDev: 0.0}, Slope: paraxial.Measured[float64]{Value: -0.01, StdDev: 0.0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Height.Value, r.Height.StdDev)
}()
fmt.Println("example 115 done")
func() {
r, err := paraxial.TraceRayPropagate([]float64{1.0, 0.5, -0.2, 1.1, 0.003, -0.01}, []float64{0.01, 0, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Height.Value, r.Height.StdDev)
}()
fmt.Println("example 116 done")
func() {
r, err := paraxial.MatrixPowerU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1.0, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.0}, C: paraxial.Measured[float64]{Value: -0.2, StdDev: 0.0}, D: paraxial.Measured[float64]{Value: 1.1, StdDev: 0.0}}, 3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.A.Value, r.A.StdDev)
}()
fmt.Println("example 117 done")
func() {
r, err := paraxial.MatrixPowerPropagate([]float64{1.0, 0.5, -0.2, 1.1}, []float64{0.01, 0, 0, 0}, nil, 3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.A.Value, r.A.StdDev)
}()
fmt.Println("example 118 done")
func() {
r, err := paraxial.ThickLensMatrixU(paraxial.Measured[float64]{Value: 0.05, StdDev: 0.001}, paraxial.Measured[float64]{Value: -0.04, StdDev: 0.0}, paraxial.Measured[float64]{Value: 0.01, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
}()
fmt.Println("example 119 done")
func() {
r, err := paraxial.ThickLensMatrixPropagate([]float64{0.05, -0.04, 0.01, 1.5, 1.0}, []float64{0.001, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
}()
fmt.Println("example 120 done")
func() {
r, err := paraxial.ThickLensFocalLengthU(paraxial.Measured[float64]{Value: 0.05, StdDev: 0.001}, paraxial.Measured[float64]{Value: -0.04, StdDev: 0.0}, paraxial.Measured[float64]{Value: 0.01, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0.0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 121 done")
func() {
r, err := paraxial.ThickLensFocalLengthPropagate([]float64{0.05, -0.04, 0.01, 1.5, 1.0}, []float64{0.001, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 122 done")
func() {
r, err := paraxial.ThinLensImageU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.001}, paraxial.Measured[float64]{Value: 0.3, StdDev: 0.0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distance.Value, r.Distance.StdDev)
}()
fmt.Println("example 123 done")
func() {
r, err := paraxial.ThinLensImagePropagate([]float64{0.1, 0.3}, []float64{0.001, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distance.Value, r.Distance.StdDev)
}()
fmt.Println("example 124 done")
func() {
r, err := paraxial.SecondarySpectrumU(paraxial.Measured[float64]{Value: 0.1, StdDev: 0.0}, paraxial.Measured[float64]{Value: 0.01, StdDev: 0.0}, paraxial.Measured[float64]{Value: 60.0, StdDev: 0.0}, paraxial.Measured[float64]{Value: 0.02, StdDev: 0.0}, paraxial.Measured[float64]{Value: 30.0, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 125 done")
func() {
r, err := paraxial.SecondarySpectrumPropagate([]float64{0.1, 0.01, 60.0, 0.02, 30.0}, []float64{0, 0, 0, 0, 0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 126 done")
func() {
r, err := paraxial.MirrorSpotRadiiU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("Spot1 %.6g %.6g\n", r.Spot1.Value, r.Spot1.StdDev)
fmt.Printf("Spot2 %.6g %.6g\n", r.Spot2.Value, r.Spot2.StdDev)
}()
fmt.Println("example 127 done")
func() {
r, err := paraxial.MirrorSpotRadiiPropagate([]float64{0.5, 1.0, 1.0, 1.064e-06}, []float64{0.001, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("Spot1 %.6g %.6g\n", r.Spot1.Value, r.Spot1.StdDev)
fmt.Printf("Spot2 %.6g %.6g\n", r.Spot2.Value, r.Spot2.StdDev)
}()
fmt.Println("example 128 done")
func() {
r, err := paraxial.ModeMatchingDistancesU(paraxial.Measured[float64]{Value: 0.001, StdDev: 1e-05}, paraxial.Measured[float64]{Value: 0.002, StdDev: 0}, paraxial.Measured[float64]{Value: 10.0, StdDev: 0}, paraxial.Measured[float64]{Value: 1.064e-06, StdDev: 0}, paraxial.Measured[float64]{Value: 1.0, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("DistanceIn %.6g %.6g\n", r.DistanceIn.Value, r.DistanceIn.StdDev)
fmt.Printf("DistanceOut %.6g %.6g\n", r.DistanceOut.Value, r.DistanceOut.StdDev)
}()
fmt.Println("example 129 done")
func() {
r, err := paraxial.ModeMatchingDistancesPropagate([]float64{0.001, 0.002, 10.0, 1.064e-06, 1.0}, []float64{1e-05, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("DistanceIn %.6g %.6g\n", r.DistanceIn.Value, r.DistanceIn.StdDev)
fmt.Printf("DistanceOut %.6g %.6g\n", r.DistanceOut.Value, r.DistanceOut.StdDev)
}()
fmt.Println("example 130 done")
func() {
r, err := paraxial.PartialDispersionU(paraxial.Measured[float64]{Value: 1.5224, StdDev: 0.0001}, paraxial.Measured[float64]{Value: 1.5168, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5224, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5143, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 131 done")
func() {
r, err := paraxial.PartialDispersionPropagate([]float64{1.5224, 1.5168, 1.5224, 1.5143}, []float64{0.0001, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 132 done")
func() {
r, err := paraxial.SystemImageU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1, StdDev: 0}, B: paraxial.Measured[float64]{Value: 0, StdDev: 0}, C: paraxial.Measured[float64]{Value: -2, StdDev: 0}, D: paraxial.Measured[float64]{Value: 1, StdDev: 0}}, paraxial.Measured[float64]{Value: 1, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distance.Value, r.Distance.StdDev)
}()
fmt.Println("example 133 done")
func() {
r, err := paraxial.SystemImagePropagate([]float64{1, 0, -2, 1, 1}, []float64{0, 0, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distance.Value, r.Distance.StdDev)
}()
fmt.Println("example 134 done")
func() {
r, err := paraxial.CardinalPointsU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1, StdDev: 0}, B: paraxial.Measured[float64]{Value: 0, StdDev: 0}, C: paraxial.Measured[float64]{Value: -2, StdDev: 0.02}, D: paraxial.Measured[float64]{Value: 1, StdDev: 0}}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Power.Value, r.Power.StdDev)
}()
fmt.Println("example 135 done")
func() {
r, err := paraxial.CardinalPointsPropagate([]float64{1, 0, -2, 1, 1, 1}, []float64{0, 0, 0.02, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Power.Value, r.Power.StdDev)
}()
fmt.Println("example 136 done")
func() {
r, err := paraxial.MatrixFromCardinalU(paraxial.Measured[float64]{Value: 2, StdDev: 0.02}, paraxial.Measured[float64]{Value: 0, StdDev: 0}, paraxial.Measured[float64]{Value: 0, StdDev: 0}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
}()
fmt.Println("example 137 done")
func() {
r, err := paraxial.MatrixFromCardinalPropagate([]float64{2, 0, 0, 1, 1}, []float64{0.02, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.C.Value, r.C.StdDev)
}()
fmt.Println("example 138 done")
func() {
r, err := paraxial.TransformQU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1, StdDev: 0}, B: paraxial.Measured[float64]{Value: 0, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.5, StdDev: 0}, D: paraxial.Measured[float64]{Value: 1, StdDev: 0}}, paraxial.MeasuredComplex[float64]{Re: paraxial.Measured[float64]{Value: 0, StdDev: 0.01}, Im: paraxial.Measured[float64]{Value: 1, StdDev: 0.01}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Re.Value, r.Re.StdDev)
}()
fmt.Println("example 139 done")
func() {
r, err := paraxial.TransformQPropagate([]float64{1, 0, -0.5, 1, 0, 1}, []float64{0, 0, 0, 0, 0.01, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Re.Value, r.Re.StdDev)
}()
fmt.Println("example 140 done")
func() {
r, err := paraxial.ModeOverlapU(paraxial.MeasuredComplex[float64]{Re: paraxial.Measured[float64]{Value: 0, StdDev: 0.01}, Im: paraxial.Measured[float64]{Value: 1, StdDev: 0.01}}, paraxial.MeasuredComplex[float64]{Re: paraxial.Measured[float64]{Value: 0.5, StdDev: 0}, Im: paraxial.Measured[float64]{Value: 1.5, StdDev: 0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 141 done")
func() {
r, err := paraxial.ModeOverlapPropagate([]float64{0, 1, 0.5, 1.5}, []float64{0.01, 0.01, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 142 done")
func() {
r, err := paraxial.RoundTripQU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 0.6, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.4, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.8, StdDev: 0}, D: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Im.Value, r.Im.StdDev)
}()
fmt.Println("example 143 done")
func() {
r, err := paraxial.RoundTripQPropagate([]float64{0.6, 0.4, -0.8, 0.5}, []float64{0.01, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Im.Value, r.Im.StdDev)
}()
fmt.Println("example 144 done")
func() {
r, err := paraxial.RoundTripGouyU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 0.6, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.4, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.8, StdDev: 0}, D: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 145 done")
func() {
r, err := paraxial.RoundTripGouyPropagate([]float64{0.6, 0.4, -0.8, 0.5}, []float64{0.01, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 146 done")
func() {
r, err := paraxial.RoundTripStabilityU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 0.6, StdDev: 0.01}, B: paraxial.Measured[float64]{Value: 0.4, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.8, StdDev: 0}, D: paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 147 done")
func() {
r, err := paraxial.RoundTripStabilityPropagate([]float64{0.6, 0.4, -0.8, 0.5}, []float64{0.01, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Value, r.StdDev)
}()
fmt.Println("example 148 done")
func() {
r, err := paraxial.SurfaceSeidelU(paraxial.Measured[float64]{Value: 0.01, StdDev: 0.001}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 10, StdDev: 0}, Slope: paraxial.Measured[float64]{Value: 0.02, StdDev: 0}}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 3, StdDev: 0}, Slope: paraxial.Measured[float64]{Value: -0.1, StdDev: 0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Spherical.Value, r.Spherical.StdDev)
}()
fmt.Println("example 149 done")
func() {
r, err := paraxial.SurfaceSeidelPropagate([]float64{0.01, 1, 1.5, 10, 0.02, 3, -0.1}, []float64{0.001, 0, 0, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Spherical.Value, r.Spherical.StdDev)
}()
fmt.Println("example 150 done")
func() {
r, err := paraxial.StopShiftSeidelU(paraxial.MeasuredSeidelSums[float64]{Spherical: paraxial.Measured[float64]{Value: 0.3, StdDev: 0}, Coma: paraxial.Measured[float64]{Value: -0.4, StdDev: 0}, Astigmatism: paraxial.Measured[float64]{Value: 0.5, StdDev: 0}, Petzval: paraxial.Measured[float64]{Value: 0.6, StdDev: 0}, Distortion: paraxial.Measured[float64]{Value: -0.7, StdDev: 0}}, paraxial.Measured[float64]{Value: 0.2, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distortion.Value, r.Distortion.StdDev)
}()
fmt.Println("example 151 done")
func() {
r, err := paraxial.StopShiftSeidelPropagate([]float64{0.3, -0.4, 0.5, 0.6, -0.7, 0.2}, []float64{0, 0, 0, 0, 0, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Distortion.Value, r.Distortion.StdDev)
}()
fmt.Println("example 152 done")
func() {
r, err := paraxial.ThinLensSeidelU(paraxial.Measured[float64]{Value: 0.8, StdDev: 0}, paraxial.Measured[float64]{Value: 1.6, StdDev: 0.02}, paraxial.Measured[float64]{Value: 0.3, StdDev: 0}, paraxial.Measured[float64]{Value: -0.2, StdDev: 0}, paraxial.Measured[float64]{Value: 0.7, StdDev: 0}, paraxial.Measured[float64]{Value: 0.4, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Spherical.Value, r.Spherical.StdDev)
}()
fmt.Println("example 153 done")
func() {
r, err := paraxial.ThinLensSeidelPropagate([]float64{0.8, 1.6, 0.3, -0.2, 0.7, 0.4}, []float64{0, 0.02, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Spherical.Value, r.Spherical.StdDev)
}()
fmt.Println("example 154 done")
func() {
r, err := paraxial.WaistAfterSystemU(paraxial.MeasuredMatrix[float64]{A: paraxial.Measured[float64]{Value: 1, StdDev: 0}, B: paraxial.Measured[float64]{Value: 0.3, StdDev: 0}, C: paraxial.Measured[float64]{Value: -0.5, StdDev: 0}, D: paraxial.Measured[float64]{Value: 0.9, StdDev: 0}}, paraxial.Measured[float64]{Value: 1, StdDev: 0.01}, paraxial.Measured[float64]{Value: 0.2, StdDev: 0}, paraxial.Measured[float64]{Value: 0.6, StdDev: 0}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1.2, StdDev: 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Radius.Value, r.Radius.StdDev)
}()
fmt.Println("example 155 done")
func() {
r, err := paraxial.WaistAfterSystemPropagate([]float64{1, 0.3, -0.5, 0.9, 1, 0.2, 0.6, 1, 1.2}, []float64{0, 0, 0, 0, 0.01, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Radius.Value, r.Radius.StdDev)
}()
fmt.Println("example 156 done")
func() {
r, err := paraxial.RealRefractU(paraxial.Measured[float64]{Value: 0.5, StdDev: 0.01}, paraxial.Measured[float64]{Value: 1, StdDev: 0}, paraxial.Measured[float64]{Value: 1.5, StdDev: 0}, paraxial.MeasuredRay[float64]{Height: paraxial.Measured[float64]{Value: 0.3, StdDev: 0}, Slope: paraxial.Measured[float64]{Value: 0.1, StdDev: 0}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Slope.Value, r.Slope.StdDev)
}()
fmt.Println("example 157 done")
func() {
r, err := paraxial.RealRefractPropagate([]float64{0.5, 1, 1.5, 0.3, 0.1}, []float64{0.01, 0, 0, 0, 0}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", r.Slope.Value, r.Slope.StdDev)
}()
fmt.Println("example 158 done")
}
