#!/bin/sh
# Runs two testdata binaries on the same arguments and reports any difference in stdout,
# stderr or exit status. Use it to check this crate against a Blood build of
# blood-test-data: tools/compare-blood.sh path/to/blood/testdata target/release/testdata
set -u
a=$1
b=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail=0
n=0

check() {
    n=$((n + 1))
    "$a" "$@" >"$work/a.out" 2>"$work/a.err"
    echo $? >"$work/a.code"
    "$b" "$@" >"$work/b.out" 2>"$work/b.err"
    echo $? >"$work/b.code"
    for part in out err code; do
        if ! cmp -s "$work/a.$part" "$work/b.$part"; then
            echo "DIFF ($part): $*"
            fail=1
        fi
    done
}

# README and smoke test cases.
check person --seed 42
check people --seed 42 --count 5 --format csv
check email --seed demo
check email --seed "demo"
check date --seed 7 --from 2020-01-01 --to 2026-12-31
check person --seed 42 --json
check email --seed demo --json
check company --seed 2 --count 4 --format csv
check people --count nope
check --help
check -h
check help
check --version

# Every kind, every format, several seeds.
for kind in person people first-name last-name name email phone street city state \
    postal-code address company date; do
    for seed in 0 1 42 demo 18446744073709551615 99999999999999999999 -1 "a b" "é✓"; do
        for fmt in text json csv; do
            check "$kind" --seed "$seed" --format "$fmt"
            check "$kind" --seed "$seed" --count 25 --format "$fmt"
        done
    done
    check "$kind" --count 0
    check "$kind" --count 0 --json
    check "$kind" --count 0 --format csv
    check "$kind" --count=3 --json
done
check people --seed 1 --count 100000 --format csv
check date --seed 9 --count 1000 --from 0001-01-01 --to 9999-12-31
check date --seed 9 --count 50 --from 2024-02-29 --to 2024-02-29
check people --seed 5 --count 20 --from 1999-01-01 --to 1999-01-31
check person --from 2006-01-01
check person --to 1949-12-31

# Bad input and parsing edge cases.
check
check robot
check email extra
check email --colour
check email --seed
check email --seed=
check email --seed=a=b
check people --count -3
check people --count ten
check people --count 100001
check people --count +5
check people --count 007
check people --count ""
check people --count " 5"
check people --count=
check email --format xml
check email --format JSON
check date --from 2020-02-30
check date --to 12/31/2026
check date --from 0000-01-01
check date --from 2020-13-01
check date --from 2020-00-10
check date --from 20a0-01-01
check date --from 2026-01-02 --to 2026-01-01
check date --from 2027-01-01
check person --from 2010-01-01 --to 2000-01-01
check email --from 2020-01-01
check email --to 2020-01-01
check email --json=yes
check email --json=
check email --json --format text
check --seed 1
check name -x
check name -
check name --
check name --=x
check name --seed -h
check name --seed 1 --seed 2
check "" name
check name ""
check --seed 3 name --json

if [ "$fail" -ne 0 ]; then
    echo "compared $n cases: differences found"
    exit 1
fi
echo "compared $n cases: stdout, stderr and exit status identical"
