#!/bin/sh
# Proves package Commit_Check: every check gnatprove can raise, and every contract. The summary is in
# obj/gnatprove/gnatprove.out.
set -e
cd "$(dirname "$0")"
. ./env.sh
gnatprove -P commit_check.gpr --mode=all -u commit_check.adb "$@"
