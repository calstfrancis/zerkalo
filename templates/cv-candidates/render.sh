#!/usr/bin/env bash
# Renders every CV candidate to PDF and page PNGs in ./out (or $1).
# Uses the sample data unless SKRIZHAL_CV points at your own cv-elements.yaml.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$here/out}"
mkdir -p "$out"
inputs=()
if [[ -n "${SKRIZHAL_CV:-}" ]]; then
  inputs=(--input "skrizhal-cv-data=$(cat "$SKRIZHAL_CV")")
fi
for f in "$here"/[0-9][0-9]-*.typ; do
  name="$(basename "$f" .typ)"
  typst compile --root "$here" "${inputs[@]}" "$f" "$out/$name.pdf"
  typst compile --root "$here" "${inputs[@]}" --format png --ppi 110 "$f" "$out/$name-{p}.png"
  echo "rendered $name"
done
