#!/bin/sh
# Builds the Wax extension's installable package, a .vsix, for this Mac: Wax's language server and `wax` command,
# built here on 3 cores (Building rule 13), go in its bin/ folder, and vsce packages the rest.
set -e
cd "$(dirname "$0")"
cargo build -q -j 3 --release -p wax-language-server -p wax-command
mkdir -p bin
cp ../../target/release/wax-language-server ../../target/release/wax bin/
npm ci --no-audit --no-fund
case "$(uname -m)" in
  arm64) target=darwin-arm64 ;;
  *) target=darwin-x64 ;;
esac
npx vsce package --target "$target" --out "wax-$target.vsix"
