#!/usr/bin/env bash
# The upstream fixes this template works around, and whether each has been
# released, so its workaround can go (docs/decisions.md, each "Way back").
# Reads GitHub's public API; no login needed.
#
#   1. leptos #5024: a lazy island whose chunk fails to load hangs the
#      islands script. Workaround: `leptos` and `leptos_macro` patched from
#      vendor/ (Cargo.toml, [patch.crates-io]), until a release has the fix.
#
# Gone with Leptos 0.9 and cargo-leptos 0.3.12 (2026-11-10): cargo-leptos
# #691 and wasm-split #79 (released in 0.3.12), leptos #4953 and #4978 (in
# 0.9.0-rc1). Gone with htmx 4.0.2 (2026-12-01): htmx #4182. The
# parseHTMLUnsafe line in public/js/htmx-islands.js waits on Chrome 156
# leaving the low bar, no upstream fix.
#
# Exit 0: nothing to act on. Exit 2: something looks released or closed,
# see "act:" lines. Exit 1: an API could not be read.
set -euo pipefail

get() { curl -sfL -A "loco-leptos-htmx-alpine-starter upstream check" "$1" || { echo "cannot read $1" >&2; exit 1; }; }
field() { tr ',' '\n' | sed -n "s/.*\"$1\": *\"\{0,1\}\([^\",}]*\)\"\{0,1\}.*/\1/p" | head -1; }

# 1. leptos #5024: closed is the signal; the release with its fix is read
# by hand.
l_state="$(get https://api.github.com/repos/leptos-rs/leptos/issues/5024 | field state)"
l_tag="$(get https://api.github.com/repos/leptos-rs/leptos/releases/latest | field tag_name)"
echo "1. leptos #5024           issue $l_state, latest release $l_tag"
echo

act=0
if [ "$l_state" = "closed" ]; then
  echo "act: leptos #5024 is closed: once a release has the fix, drop vendor/ and Cargo.toml's [patch.crates-io] (docs/decisions.md, 2026-11-25)."
  act=1
fi
if [ "$act" = 1 ]; then
  exit 2
fi
echo "Nothing released yet: every workaround stays."
exit 0
