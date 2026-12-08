# Worker notes: PARAXIAL-PYPI-PUBLISH-JOB

- Plan: read wheels.yml and gate.sh, pin uses: lines, retrigger on py-v* tags, add publish job.
- Add docs/python-release.md with release steps and trusted publisher fields.
- Add a gate check in tools/gate.sh that parses wheels.yml (triggers, publish job, id-token, pins).
- Verify by running tools/gate.sh; last line must be GATE GREEN.
- 2026-12-08T17:09:54Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-02f2fb5e1f9146259b4e8fea8f66bce1.md, tools/gate.sh.
- 2026-12-08T17:10:54Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-02f2fb5e1f9146259b4e8fea8f66bce1.md, tools/gate.sh.
- 2026-12-08T17:11:54Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-02f2fb5e1f9146259b4e8fea8f66bce1.md, tools/gate.sh.
- 2026-12-08T17:12:54Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-02f2fb5e1f9146259b4e8fea8f66bce1.md, tools/gate.sh.
