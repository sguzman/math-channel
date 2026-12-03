#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export PROOF_FORM_FONT="$(fc-match -f '%{file}' 'EB Garamond:style=Regular')"
family="$(fc-match -f '%{family}' 'EB Garamond:style=Regular')"
[[ ",$family," == *",EB Garamond,"* ]] || { echo "Missing EB Garamond ($family)" >&2; exit 1; }
test -r "$PROOF_FORM_FONT"
cargo run --locked --release --bin proof-form-intro -- "$@"
