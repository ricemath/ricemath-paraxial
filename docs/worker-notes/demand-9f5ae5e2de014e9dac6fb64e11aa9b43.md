I will document the current C API and add its executable example within the assigned paths.
I will extend the gate to compare static and shared example output with the documentation.
I will check a deliberate expected-output mismatch, restore the output, and run the full gate.
No API, fixture, dependency, or existing gate step will be changed.
Read the current API and gate; added the example and comparison step. README has Citations and licence, so the new section precedes that existing heading without changing it. The focused new step fails before documentation is supplied, as expected.
Wrote the C API guide with all 25 functions, pointer rules, and the current error-detail layout. Next I will capture example output and run positive, mismatch, and no-cc checks of the new step.
New example step passed static/shared comparisons in 0.612 seconds added. A deliberately changed expected number failed with diff (exit 1); restored the captured output and passed again. Simulated unavailable cc selected the requested skip message and reached GATE GREEN. These results are recorded here for the launcher commit message.
The full gate caught clang-tidy readability issues in the example (combined declaration and unbraced returns). Split the declaration and added braces, keeping the example below 50 lines; rerunning the gate.
C lint now passes. The documentation table matches all 25 C function names, the example is 47 lines, and whitespace checks pass. The full gate is running Rust tests and the remaining build checks.
