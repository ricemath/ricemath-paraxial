# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits/tables.
"""Check Rust decimal literals without changing existing arithmetic."""


def self_test() -> None:
    """Reject a rounded third before implementing the scanner."""
    errors = check_text("fn f() { let x = 0.3333333333333333; }", "case.rs")
    if errors != ["case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        raise RuntimeError("rounded third was not rejected")


if __name__ == "__main__":
    self_test()
