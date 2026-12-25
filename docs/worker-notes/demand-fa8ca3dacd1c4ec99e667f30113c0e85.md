Plan: port Java generator to C#: tools/csharp/gen_uncertain.py makes csharp/src/ParaxialUncertain.cs + Paraxial overloads (Measured), Measured/Propagated types, function-pointer Propagator; tests in Program.cs; README + guide page.
turn ~15: wrote Measured.cs Propagated.cs, new kinds. next: generator + Propagator
tests drafted csharp/tests/UncertainTests.cs (needs cleanup: reflection w/ spans fails)
README, guide, changelog, gate check done; running gate
- 2026-12-25T04:06:42Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: CHANGELOG.md, csharp/README.md, csharp/package-tests/RiceMath.Paraxial.PackageTests.csproj, csharp/src/Measured.cs, csharp/src/Native.cs, csharp/src/Paraxial.Uncertain.cs, csharp/src/ParaxialException.cs, csharp/src/ParaxialUncertain.cs, csharp/src/Propagated.cs, csharp/src/Propagator.cs, csharp/tests/Program.cs, csharp/tests/UncertainCalls.cs.
