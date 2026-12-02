Implement the Go module foundations and shared fixture reader.
Write tests first, including typed errors and existing fixture tables.
Add the specified lint configuration and gate steps without changing existing steps.
Run focused Go tests and the full gate; record timings for the launcher.
Read project rules and named source files; empty CodeGraph index returned no code. Added tests first; checking expected failure next. Session forbids reading home configuration, so local skill files were not opened.
Confirmed tests fail before module exists. Implemented module, errors, strict reader, lint configuration, and additive gate steps; focused race tests running.
