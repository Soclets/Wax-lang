#!/bin/sh
# Builds bin/commit_check, on 3 cores (Building rule 13).
set -e
cd "$(dirname "$0")"
. ./env.sh
gprbuild -q -j3 -P commit_check.gpr
