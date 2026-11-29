#!/bin/sh
# Builds the checker and runs it on every message in tests/accept (each must be accepted) and tests/refuse (each
# must be refused), with tests/session-names as the names file, then compares it with git on 1,000 random messages
# (tests/compare-with-git.py). Prints each failure, then a count.
cd "$(dirname "$0")"
./build.sh || exit 1
passed=0
failed=0
for kind in accept refuse; do
  for message in tests/$kind/*.msg; do
    if ./bin/commit_check "$message" tests/session-names 2> /dev/null; then got=accept; else got=refuse; fi
    if [ "$got" = "$kind" ]; then
      passed=$((passed + 1))
    else
      failed=$((failed + 1))
      echo "FAIL $message: expected $kind, got $got"
    fi
  done
done
# A missing names file refuses every message.
if ./bin/commit_check tests/accept/no-trailers.msg tests/no-such-names-file 2> /dev/null; then
  failed=$((failed + 1))
  echo "FAIL a missing names file let a message through"
else
  passed=$((passed + 1))
fi
if python3 -I tests/compare-with-git.py bin/commit_check tests/session-names 1000 1; then
  passed=$((passed + 1))
else
  failed=$((failed + 1))
fi
echo "commit checker tests: $passed passed, $failed failed"
[ "$failed" -eq 0 ]
