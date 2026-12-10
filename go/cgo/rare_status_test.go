//go:build cgo && ricemath_capi

package paraxialcgo

import (
	"errors"
	"fmt"
	"os"
	"regexp"
	"strconv"
	"testing"

	p "ricemath.com/paraxial"
)

// decode calls the status decoder with a zeroed detail struct. The type
// parameters stand for the cgo types, which a test file cannot name.
func decode[Code ~int32, Detail any](f func(Code, *Detail, string) error, code int32, names string) error {
	return f(Code(code), new(Detail), names)
}

// headerStatus reads the value of one #define of the C header.
func headerStatus(t *testing.T, name string) int32 {
	t.Helper()
	text, err := repoFileOf(t, "capi/include/ricemath_paraxial.h"), error(nil)
	if err != nil {
		t.Fatal(err)
	}
	match := regexp.MustCompile(`(?m)^#define RM_PARAXIAL_` + name + ` (\d+)$`).FindSubmatch(text)
	if match == nil {
		t.Fatalf("header has no RM_PARAXIAL_%s", name)
	}
	value, err := strconv.ParseInt(string(match[1]), 10, 32)
	if err != nil {
		t.Fatal(err)
	}
	return int32(value)
}

func TestRareStatusDecode(t *testing.T) {
	for _, tc := range []struct{ header, kindName string }{
		{"NULL_POINTER", "null_pointer"},
		{"PANIC", "panic"},
		{"UNKNOWN_ERROR", "unknown_error"},
	} {
		kind := headerStatus(t, tc.header)
		for _, position := range []int32{0, 1, 2, 7} {
			code := kind + position*256
			if ErrorKind(code) != kind || ErrorKindName(code) != tc.kindName {
				t.Fatalf("%s position %d: kind %d name %q", tc.header, position, ErrorKind(code), ErrorKindName(code))
			}
			err := decode(result, code, "a b c")
			if err == nil {
				t.Fatalf("%s position %d: no error", tc.header, position)
			}
			var input *p.InvalidInputError
			var noValue *p.NoValueError
			if errors.As(err, &input) || errors.As(err, &noValue) {
				t.Fatalf("%s position %d: decoded as a core error: %v", tc.header, position, err)
			}
			want := fmt.Sprintf("paraxial cgo: %s (status %d): ", tc.kindName, code)
			if err.Error() != want {
				t.Fatalf("%s position %d: got %q, want %q", tc.header, position, err.Error(), want)
			}
		}
	}
	if ok := headerStatus(t, "OK"); decode(result, ok, "") != nil {
		t.Fatal("OK status decoded as an error")
	}
}
