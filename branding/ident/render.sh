#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export PROOF_FORM_FONT="$(fc-match -f '%{file}' 'EB Garamond:style=Regular')"
test "$(fc-match -f '%{family}' 'EB Garamond:style=Regular')" = 'EB Garamond'
test -r "$PROOF_FORM_FONT"
cargo run --locked --release --bin proof-form-ident -- "$@"
