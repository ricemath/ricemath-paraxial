Plan: port Java generator to C#: tools/csharp/gen_uncertain.py makes csharp/src/ParaxialUncertain.cs + Paraxial overloads (Measured), Measured/Propagated types, function-pointer Propagator; tests in Program.cs; README + guide page.
turn ~15: wrote Measured.cs Propagated.cs, new kinds. next: generator + Propagator
tests drafted csharp/tests/UncertainTests.cs (needs cleanup: reflection w/ spans fails)
README, guide, changelog, gate check done; running gate
