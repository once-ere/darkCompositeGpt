#!/bin/bash
# Rebuild the two dimensionless benchmark figures and retain their checks.
set -euo pipefail
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
research_dir="$(cd "$script_dir/../.." && pwd)"
stage="$(mktemp -d "${TMPDIR:-/tmp}/dark-bcs-figures.XXXXXX")"
trap 'rm -rf "$stage"' EXIT
export DARK_SPINOR_FIGURE_DIR="$stage"

# Generate the CSV tables with the installed Wolfram kernel. Check the
# independent Python formulas against the staged tables before plotting.
gtimeout -k 5 100 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$research_dir/code/wolfram/figures.wl\"];Exit[]" \
  | tee "$stage/figures_wolfram.txt"
python3 -B "$research_dir/code/python/check_figure_data.py" "$stage" \
  | tee "$stage/figures_python.txt"

# Compile the LaTeX plots from the staged data and create PNG copies.
cd "$stage"
for figure in bcs_gap_curve bcs_potential; do
  gtimeout -k 5 45 pdflatex -interaction=nonstopmode -halt-on-error \
    "$script_dir/$figure.tex" > "$figure.build.log"
  pdftoppm -png -r 180 -singlefile "$figure.pdf" "$figure"
done

# Copy the verified tables, renders, and execution logs into the project.
mkdir -p "$research_dir/figures" "$research_dir/results"
cp bcs_*.csv bcs_*.pdf bcs_*.png "$research_dir/figures/"
cp figures_python.txt figures_wolfram.txt "$research_dir/results/"
