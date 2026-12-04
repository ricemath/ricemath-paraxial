Implement the seven beam, cardinal and cavity C exports and their f32 twins.
Start with failing unit tests; preserve core result bits and caller-owned error details.
Extend fixture replay and C smoke coverage; regenerate the header and run the project gate.
CodeGraph has an empty index; direct reads confirm all seven signatures are unchanged and lack exports.
Existing scalar/struct export macros suffice; the tuple needs ordered, atomic caller-owned outputs.
