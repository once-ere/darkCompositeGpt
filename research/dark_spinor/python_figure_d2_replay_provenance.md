# Provenance of the additional Python and figure replay

<!-- CLAIMS: C-001 -->
On 11 December 2026, Codex added student-oriented source comments and run instructions to 17 Python scripts and expanded the comments in both shell figure builders. The Git diff introducing this ledger records those additions. The Python comparisons used `ast.parse` and `ast.dump` with default omission of positions. The baseline and edited source had identical syntax trees for all 17 files. The per-script digests are retained in the replay CSV.

<!-- CLAIMS: C-002 -->
Python 3.15.2 executed the standalone and input-dependent checks from the local checkout. The Rust lattice state came from the locked offline release build with the `--state` argument. The two figure builds ran in a temporary copy with the calculation sources available. The rendered PDFs matched at 100 dots per inch and the CSV, PNG and text files matched byte for byte. The replay evidence table lists the 31 comparisons and digests. The associated toolchain record lists the tools and commands (DS-F01, DS-F02, DS-B58, DS-B59, DS-B11, DS-B12, DS-G51).

<!-- CLAIMS: C-003 -->
One reproducible numerical comparison uses the existing BCS CSV tables. Run it from the research directory to compare the independent figure-check output (DS-F01, DS-F02).

<!-- CLAIMS: C-004 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
work=$(mktemp -d) || exit
(
  set -e
  python3 -B code/python/check_figure_data.py figures > "$work/tables.txt"
  cmp results/figures_python.txt "$work/tables.txt"
)
```
