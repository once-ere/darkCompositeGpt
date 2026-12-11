# Provenance of the Python calculation replay

<!-- CLAIMS: C-001 -->
On 11 December 2026, Codex added explanatory source comments and Terminal commands to the 39 archived Python files that had no source comment lines before this pass. The Git diff introducing this note records the exact edits. The replay evidence table records script modes, archive paths, baseline source revisions, and SHA-256 digests of archived and reproduced bytes. The verification record stores the common Python syntax-tree digest for each source. The comparison used Python’s `ast.parse` and `ast.dump` on the working file and the baseline Git blob, with location attributes omitted.

<!-- CLAIMS: C-002 -->
The checks ran in the local project with Python 3.15.2. The standing-wave driver uses the existing Cargo binary with locked offline release settings. The two standing-wave outputs, the retarded response quadrature, the independent neutral and spinor checks, and the retained figure data were compared with their archived bytes. The build gate ran against the SL2 replay TeX and its claim ledger. The replay evidence table contains both output digests. The toolchain record gives the versions and points to the retained successful claim-gate output (L-D48, L-D49, DS-B35, DS-B38, DS-B39, DS-B51, DS-B65, DS-G56, DS-G57, DS-G85, DS-G86).

## Repeat one calculation and comparison

<!-- CLAIMS: C-003 -->
Run from the project research directory. This example verifies the retarded response with the archived gap as a function of band energy as input (DS-B51).

<!-- CLAIMS: C-004 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
work=$(mktemp -d) || exit
(
  set -e
  python3 -B code/python/mixed_pair_retarded_ward.py \
    figures/mixed_pair_off_shell_curve.csv > "$work/retarded.txt"
  cmp results/mixed_pair_retarded_ward_python.txt "$work/retarded.txt"
)
```
