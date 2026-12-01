# Notes demand-7c68f5f17cad4b5cafb86df9c0e4a73a
- Plan: split gate.sh lint && line into two lines; run check_lints; fix faults in named files; prove noqa fails gate.
- Why: under set -e, failed first cmd of && list does not stop script.
- Step1 done: gate.sh lint line split. Next: run check_lints.
- Step4: noqa run exit 1 at lint standard v1; comment removed; gate GREEN. Committing.
