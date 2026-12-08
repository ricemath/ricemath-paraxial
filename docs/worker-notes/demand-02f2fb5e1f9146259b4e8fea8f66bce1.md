# Worker notes: PARAXIAL-PYPI-PUBLISH-JOB

- Plan: read wheels.yml and gate.sh, pin uses: lines, retrigger on py-v* tags, add publish job.
- Add docs/python-release.md with release steps and trusted publisher fields.
- Add a gate check in tools/gate.sh that parses wheels.yml (triggers, publish job, id-token, pins).
- Verify by running tools/gate.sh; last line must be GATE GREEN.
