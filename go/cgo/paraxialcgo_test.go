//go:build cgo

package paraxialcgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	p "github.com/ricemath/ricemath-paraxial-rust/go"
	"github.com/ricemath/ricemath-paraxial-rust/go/internal/fixture"
)

type agreementCase struct {
	name                     string
	pure64, c64, pure32, c32 any
}

var agreementCases = []agreementCase{
	{"propagation", p.Propagation[float64], Propagation, p.Propagation[float32], PropagationF32},
	{"thin_lens", p.ThinLens[float64], ThinLens, p.ThinLens[float32], ThinLensF32},
	{"curved_mirror", p.CurvedMirror[float64], CurvedMirror, p.CurvedMirror[float32], CurvedMirrorF32},
	{"curved_interface", p.CurvedInterface[float64], CurvedInterface, p.CurvedInterface[float32], CurvedInterfaceF32},
	{"compose", p.Compose[float64], Compose, p.Compose[float32], ComposeF32},
	{"trace_ray", p.TraceRay[float64], TraceRay, p.TraceRay[float32], TraceRayF32},
	{"determinant", p.Determinant[float64], Determinant, p.Determinant[float32], DeterminantF32},
	{"rayleigh_range", p.RayleighRange[float64], RayleighRange, p.RayleighRange[float32], RayleighRangeF32},
	{"beam_radius", p.BeamRadius[float64], BeamRadius, p.BeamRadius[float32], BeamRadiusF32},
	{"wavefront_curvature", p.WavefrontCurvature[float64], WavefrontCurvature, p.WavefrontCurvature[float32], WavefrontCurvatureF32},
	{"gouy_phase", p.GouyPhase[float64], GouyPhase, p.GouyPhase[float32], GouyPhaseF32},
	{"divergence_half_angle", p.DivergenceHalfAngle[float64], DivergenceHalfAngle, p.DivergenceHalfAngle[float32], DivergenceHalfAngleF32},
	{"waist_from_beam", p.WaistFromBeam[float64], WaistFromBeam, p.WaistFromBeam[float32], WaistFromBeamF32},
	{"transform_q", p.TransformQ[float64], TransformQ, p.TransformQ[float32], TransformQF32},
	{"waist_after_system", p.WaistAfterSystem[float64], WaistAfterSystem, p.WaistAfterSystem[float32], WaistAfterSystemF32},
	{"g_parameter", p.GParameter[float64], GParameter, p.GParameter[float32], GParameterF32},
	{"cavity_waist", p.CavityWaist[float64], CavityWaist, p.CavityWaist[float32], CavityWaistF32},
	{"gouy_phase_one_pass", p.GouyPhaseOnePass[float64], GouyPhaseOnePass, p.GouyPhaseOnePass[float32], GouyPhaseOnePassF32},
	{"thick_lens_matrix", p.ThickLensMatrix[float64], ThickLensMatrix, p.ThickLensMatrix[float32], ThickLensMatrixF32},
	{"thick_lens_focal_length", p.ThickLensFocalLength[float64], ThickLensFocalLength, p.ThickLensFocalLength[float32], ThickLensFocalLengthF32},
	{"thin_lens_image", p.ThinLensImage[float64], ThinLensImage, p.ThinLensImage[float32], ThinLensImageF32},
	{"cardinal_points", p.NewCardinalPoints[float64], NewCardinalPoints, p.NewCardinalPoints[float32], NewCardinalPointsF32},
	{"surface_seidel", p.SurfaceSeidel[float64], SurfaceSeidel, p.SurfaceSeidel[float32], SurfaceSeidelF32},
	{"mirror_spot_radii", p.MirrorSpotRadii[float64], MirrorSpotRadii, p.MirrorSpotRadii[float32], MirrorSpotRadiiF32},
	{"system_matrix", p.SystemMatrix[float64], SystemMatrix, p.SystemMatrix[float32], SystemMatrixF32},
}

func numbers(t testing.TB, text string) []float64 {
	t.Helper()
	v, err := fixture.Floats(text, ";")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Reflection is confined to tests so every signature shares the same fixture checks.
func inputs(fn any, a []float64) []reflect.Value {
	typ := reflect.TypeOf(fn)
	var take func(reflect.Type) reflect.Value
	take = func(typ reflect.Type) reflect.Value {
		v := reflect.New(typ).Elem()
		switch {
		case typ.Kind() == reflect.Struct:
			for i := 0; i < v.NumField(); i++ {
				v.Field(i).Set(take(typ.Field(i).Type))
			}
		case typ.Kind() == reflect.Slice:
			v = reflect.MakeSlice(typ, len(a)/typ.Elem().NumField(), len(a)/typ.Elem().NumField())
			for i := 0; i < v.Len(); i++ {
				v.Index(i).Set(take(typ.Elem()))
			}
		default:
			v.SetFloat(a[0])
			a = a[1:]
		}
		return v
	}
	in := make([]reflect.Value, typ.NumIn())
	for i := range in {
		in[i] = take(typ.In(i))
	}
	if len(a) != 0 {
		panic("unused fixture arguments")
	}
	return in
}

func evaluate(fn any, a []float64, variant string) (float64, error) {
	out := reflect.ValueOf(fn).Call(inputs(fn, a))
	if last := out[len(out)-1]; !last.IsNil() {
		err, ok := last.Interface().(error)
		if !ok {
			panic("last result is not an error")
		}
		return 0, err
	}
	v := out[0]
	if v.Kind() == reflect.Struct {
		for i := 0; i < v.NumField(); i++ {
			field := strings.ReplaceAll(v.Type().Field(i).Name, "_", "")
			if strings.EqualFold(field, strings.ReplaceAll(variant, "_", "")) {
				return v.Field(i).Float(), nil
			}
		}
		panic("unknown fixture variant " + variant)
	}
	if variant == "mirror_2" {
		v = out[1]
	}
	return v.Float(), nil
}

func sameError(a, b error) bool {
	if a == nil || b == nil {
		return a == nil && b == nil
	}
	var x, y *p.InvalidInputError
	if errors.As(a, &x) {
		return errors.As(b, &y) && x.Name == y.Name && x.Reason == y.Reason
	}
	var u, v *p.NoValueError
	return errors.As(a, &u) && errors.As(b, &v) && v.Reason != ""
}

// Given every generated row, when both implementations run, then oracle bounds and error fields agree.
func TestFixtureAgreement(t *testing.T) {
	for _, width := range []int{64, 32} {
		checkWidth(t, width)
	}
}

func checkWidth(t *testing.T, width int) {
	file, epsilon := "values.tsv", 0x1p-52
	if width == 32 {
		file, epsilon = "values_f32.tsv", 0x1p-23
	}
	table, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	total, equal := 0, 0
	for _, tc := range agreementCases {
		pure, foreign := tc.pure64, tc.c64
		if width == 32 {
			pure, foreign = tc.pure32, tc.c32
		}
		rows := 0
		for _, row := range table.Rows {
			if row[0] != tc.name {
				continue
			}
			rows++
			a := numbers(t, row[2])
			x, xe := evaluate(pure, a, row[1])
			y, ye := evaluate(foreign, a, row[1])
			if !sameError(xe, ye) {
				t.Errorf("%s %v errors: %v / %v", tc.name, a, xe, ye)
			}
			if row[3] != "-" {
				var input *p.InvalidInputError
				if row[3] == "NoValue" {
					if !errors.Is(ye, p.ErrNoValue) {
						t.Errorf("%s expected NoValue, got %v", tc.name, ye)
					}
				} else if !errors.As(ye, &input) || input.Name != strings.TrimPrefix(row[3], "InvalidInput:") {
					t.Errorf("%s expected %s, got %v", tc.name, row[3], ye)
				}
				continue
			}
			if xe != nil {
				t.Errorf("%s unexpected error %v", tc.name, xe)
				continue
			}
			oracle, scale, k := numbers(t, row[4])[0], numbers(t, row[6])[0], numbers(t, row[7])[0]
			bound := k * (epsilon * scale)
			if !(math.Abs(x-oracle) <= bound && math.Abs(y-oracle) <= bound && math.Abs(x-y) <= 2*bound) {
				t.Errorf("%s/%s f%d args=%v Go=%g C=%g oracle=%g bound=%g", tc.name, row[1], width, a, x, y, oracle, bound)
			}
			total++
			if math.Float64bits(x) == math.Float64bits(y) {
				equal++
			}
		}
		if rows == 0 {
			t.Errorf("no rows for %s", tc.name)
		}
	}
	t.Logf("f%d: %d/%d value rows have equal bits", width, equal, total)
}

// Given eight concurrent callers, when valid and invalid calls interleave, then details stay local.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for worker := 0; worker < 8; worker++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := 0; i < 100; i++ {
				distance := float64(worker + 1)
				if worker%2 != 0 {
					distance = math.NaN()
				}
				x, xe := p.Propagation(distance)
				y, ye := Propagation(distance)
				if !sameError(xe, ye) || (xe == nil && math.Float64bits(x.B) != math.Float64bits(y.B)) {
					t.Errorf("worker %d propagation: %v / %v", worker, xe, ye)
				}
				index := float32(worker + 1)
				if worker%2 == 0 {
					index = -index
				}
				a, ae := p.CurvedInterface(float32(1), float32(1), index)
				b, be := CurvedInterfaceF32(1, 1, index)
				if !sameError(ae, be) || (ae == nil && math.Float32bits(a.D) != math.Float32bits(b.D)) {
					t.Errorf("worker %d interface: %v / %v", worker, ae, be)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) []float64 {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[0] == name && row[3] == "-" {
			return numbers(b, row[2])
		}
	}
	b.Fatal("no good row for " + name)
	return nil
}

func benchmarkSeidel(b *testing.B, fn func(float64, float64, float64, p.Ray[float64], p.Ray[float64]) (p.SeidelSums[float64], error)) {
	a := benchmarkArgs(b, "surface_seidel")
	marginal, chief := p.NewRay(a[3], a[4]), p.NewRay(a[5], a[6])
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := fn(a[0], a[1], a[2], marginal, chief); err != nil {
			b.Fatal(err)
		}
	}
}

func benchmarkQ(b *testing.B, fn func(p.RayMatrix[float64], p.Complex[float64]) (p.Complex[float64], error)) {
	a := benchmarkArgs(b, "transform_q")
	m, q := p.NewRayMatrix(a[0], a[1], a[2], a[3]), p.NewComplex(a[4], a[5])
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := fn(m, q); err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkSurfaceSeidelGo(b *testing.B)  { benchmarkSeidel(b, p.SurfaceSeidel[float64]) }
func BenchmarkSurfaceSeidelCgo(b *testing.B) { benchmarkSeidel(b, SurfaceSeidel) }
func BenchmarkTransformQGo(b *testing.B)     { benchmarkQ(b, p.TransformQ[float64]) }
func BenchmarkTransformQCgo(b *testing.B)    { benchmarkQ(b, TransformQ) }

// Given C slice limits and metadata, when checked, then empty slices work and oversized slices name the length.
func TestCContract(t *testing.T) {
	if Version() != p.Version || ErrorKind(3+256*2) != 3 || ErrorKindName(3) != "null_pointer" || ErrorKindName(4) != "panic" || ErrorKindName(5) != "unknown_error" {
		t.Fatal("C metadata mismatch")
	}
	for _, fn := range []any{SystemMatrix, SystemMatrixF32} {
		m, err := evaluate(fn, nil, "a")
		if err != nil || math.Float64bits(m) != math.Float64bits(1) {
			t.Fatalf("empty slice: %g %v", m, err)
		}
		_, err = evaluate(fn, make([]float64, 65*4), "a")
		var input *p.InvalidInputError
		if !errors.As(err, &input) || input.Name != "elements_len" || input.Reason == "" {
			t.Fatalf("oversized slice: %v", err)
		}
	}
}
