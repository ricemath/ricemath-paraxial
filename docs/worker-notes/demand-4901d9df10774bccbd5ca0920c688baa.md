Implement the seven requested C export pairs using existing export macros.
Write unit coverage first, then update generated declarations, replay, smoke tests and documentation.
Preserve core APIs and caller-owned error details; run focused tests and the project gate.
The current base already contains all seven export pairs and their replay/smoke coverage; checking completeness and gate failures before making narrow fixes.
Existing tests cover core bits, field codes and null outputs for both precisions. Next check full gate and add boundary tests for the slice wrapper.
