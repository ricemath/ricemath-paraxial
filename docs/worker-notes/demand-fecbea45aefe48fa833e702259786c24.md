I will inspect the retained lint implementation and its focused tests.
I will correct the reported Ada style failure without changing arithmetic.
I will run the all-language lint and affected gate checks; the full gate is reserved for the factory by the session budget.
I will record concrete evidence for each acceptance criterion.
The retained tests cover selection, findings and missing tools. Reproducing the Ada build exposed the two reported long conditions; wrapped them without changing evaluation order.
The Ada warning-as-error build now passes. All four lint-script tests pass in 0.10 s with /usr/bin first on PATH; the initial run found a Python-dependent launcher git shim incompatible with the test's isolated PATH. All-language lint and the remaining Ada checks are running.
Ada formatting and gnatcheck pass, and SPARK proves all 8 checks. The AUnit executables are building; all-language lint has completed C, WebAssembly and Go successfully.
