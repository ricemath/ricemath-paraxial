I will inspect the gate prerequisite test and its pyright setup, then fix the retained regression failure.
I will keep the change within the assigned Python/gate scope and preserve the public type check.
I will run the prerequisite regression test and focused Python typing checks, not the long full gate.
The prerequisite regression initially failed because its skip-guard matcher rejected the new step label's word “have”. I changed only the label, preserving the pyright command. The focused Node regression now passes 116/116 and pyright reports 100% (279/279); I am reviewing the final diff and will stop without running the long full gate.
