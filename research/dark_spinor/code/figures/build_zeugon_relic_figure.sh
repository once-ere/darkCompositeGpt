#!/bin/bash
# Produce and validate all files in a temporary directory before publishing them locally.
set -euo pipefail
script_dir="$(cd "$(dirname "$0")" && pwd)"
research_dir="$(cd "$script_dir/../.." && pwd)"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

cargo run --offline --locked --release \
  --manifest-path "$research_dir/code/rust/zeugon_boltzmann/Cargo.toml" \
  -- --mass-grid > "$stage/zeugon_relic_curve.csv"
export ZEUGON_RELIC_FIGURE_DIR="$stage"
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "If[Check[Get[\"$research_dir/code/wolfram/zeugon_relic_curve.wl\"], \$Failed] === \$Failed, Exit[1], Exit[0]]" \
  > "$stage/zeugon_relic_curve_wolfram.txt"
(
  cd "$stage"
  gtimeout -k 5 45 pdflatex -interaction=nonstopmode -halt-on-error \
    "$script_dir/zeugon_relic_curve.tex" > plot-build.log
  pdftoppm -r 150 -png -singlefile zeugon_relic_curve.pdf zeugon_relic_curve
)
cp "$stage/zeugon_relic_curve.csv" "$stage/zeugon_relic_curve.pdf" \
  "$stage/zeugon_relic_curve.png" "$research_dir/figures/"
cp "$stage/zeugon_relic_curve_wolfram.txt" "$research_dir/results/"
