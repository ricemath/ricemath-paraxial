I will document the current C API and add its executable example within the assigned paths.
I will extend the gate to compare static and shared example output with the documentation.
I will check a deliberate expected-output mismatch, restore the output, and run the full gate.
No API, fixture, dependency, or existing gate step will be changed.
Read the current API and gate; added the example and comparison step. README has Citations and licence, so the new section precedes that existing heading without changing it. The focused new step fails before documentation is supplied, as expected.
Wrote the C API guide with all 25 functions, pointer rules, and the current error-detail layout. Next I will capture example output and run positive, mismatch, and no-cc checks of the new step.
