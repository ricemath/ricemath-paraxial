package paraxial

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-paraxial-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "version = ") {
			if strings.TrimPrefix(line, "version = ") != fmt.Sprintf("%q", Version) {
				t.Fatal("version differs from Cargo.toml")
			}
			return
		}
	}
	t.Fatal("Cargo.toml has no version")
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "radius", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "no finite result"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input radius: must be finite"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: no finite result"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("unrelated")) {
			t.Fatalf("sentinel mismatch: %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %v", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("context: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("no value fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Fields("function variant args error o o_dec scale k x")
	for _, tc := range []struct {
		name string
		rows int
	}{{"values.tsv", 1335}, {"values_f32.tsv", 1324}} {
		table, err := fixture.Read("../tests/fixtures/" + tc.name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("unexpected table: %s", tc.name)
		}
		for i, name := range columns {
			if table.Col(name) != i {
				t.Fatalf("column %s", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
}

func TestFixtureReaderErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, data := range []string{"a\tb\nvalue\n", "a\tb\n1\t2\t3\n", "# no header\n", "a\n" + strings.Repeat("x", 70000)} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted invalid table")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("accepted missing file")
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n# comment\n1\t\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][1] != "" {
		t.Fatalf("empty field or comment: %v", err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25", "-", "bad"} {
		value, ok, err := fixture.Float(field)
		if field == "bad" {
			if err == nil {
				t.Fatal("accepted bad float")
			}
			continue
		}
		if err != nil || ok != (field != "-") {
			t.Fatalf("parse %s: %v", field, err)
		}
		switch field {
		case "nan":
			if !math.IsNaN(value) {
				t.Fatal("not NaN")
			}
		case "inf":
			if !math.IsInf(value, 1) {
				t.Fatal("not positive infinity")
			}
		case "-inf":
			if !math.IsInf(value, -1) {
				t.Fatal("not negative infinity")
			}
		case "1.25":
			if math.Float64bits(value) != math.Float64bits(1.25) {
				t.Fatal("wrong finite value")
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	for _, sep := range []string{";", ","} {
		values, err := fixture.Floats("1"+sep+"2", sep)
		if err != nil || !reflect.DeepEqual(values, []float64{1, 2}) {
			t.Fatalf("list: %v, %v", values, err)
		}
	}
	if values, err := fixture.Floats("-", ";"); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1;-", "1;"} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("accepted list %q", field)
		}
	}
}
