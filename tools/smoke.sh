#!/bin/sh
# CLI smoke test, the same checks as blood-test-data's CI. Usage: tools/smoke.sh [path/to/testdata]
set -eu
t=${1:-target/release/testdata}
$t --help | grep -q "Usage: testdata"
$t person --seed 42 | grep -q "@example"
test "$($t people --seed 42 --count 5 --format csv | wc -l)" -eq 6
test "$($t email --seed demo)" = "$($t email --seed demo)"
$t email --seed demo --json | grep -q '^{"email": '
$t date --seed 7 --from 2020-01-01 --to 2026-12-31 | grep -Eq '^20(2[0-6])-[0-9]{2}-[0-9]{2}$'
set +e
$t people --count nope 2>/dev/null; code=$?
set -e
test "$code" -eq 2
echo "smoke test passed"
