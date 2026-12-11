# Provenance of the SL2 calculation replay

## Change and verification

<!-- CLAIMS: C-001 -->
On 11 December 2026, Codex revised comments in the eight Rust entry points, nine Wolfram scripts, and six existing LaTeX plot sources under `research/dark_spinor/SL2`. Comments now explain input conventions, reductions of the equations, quadrature and convergence decisions, printed quantities, and comparisons. The verification was executed in the local checkout. Rust used `rustc 1.100.1` with locked offline release builds. Wolfram used `/Applications/Wolfram.app/Contents/MacOS/WolframKernel` in script mode.

<!-- CLAIMS: C-002 -->
The eight standard Rust and eight standard Wolfram runs reproduced their retained stdout byte for byte. The Rust and Wolfram Gaussian runs and the standalone Wolfram contraction calculation also matched byte for byte. The comparison used `cmp` against the corresponding text file in `results` after checking the program exit status. The per-result SHA-256 digests in `results/sl2_d2_replay_evidence.csv` record the archived and replayed bytes. The original main-branch source commits and their retained stdout identify the scientific checks (DS-G97b, DS-G97c, DS-G97d, DS-G97e, DS-G97f, DS-G97g, DS-G97h, DS-B78, DS-B79, DS-B80, DS-B81, DS-B82, DS-B83, DS-B84).

<!-- CLAIMS: C-003 -->
The six plot sources were rebuilt with their archived CSV data using pdfTeX from TeX Live 2026. Each new PDF and its archived counterpart were rendered at 100 dots per inch with `pdftoppm`. The corresponding raster files matched byte for byte (DS-G97d, DS-G97f, DS-G97g, DS-B79, DS-B80, DS-B82).

## How to repeat the provenance checks

<!-- CLAIMS: C-004 -->
For a single Rust and Wolfram result pair, open Terminal in the SL2 directory and replace `stem` below with the package directory name. The environment variable selects the standard Wolfram contorsion output. The Gaussian mode uses `-- --gaussian` after the Rust run command and `DARK_SL2_CONTORSION_GAUSSIAN=1` for the corresponding Wolfram script. Compare that mode's files with the archive names beginning `sl2_contorsion_gaussian`.

<!-- CLAIMS: C-005 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
stem=sl2_normal_response
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
scratch=$(mktemp -d) || exit
(
  set -e
  manifest="code/rust/$stem/Cargo.toml"
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$scratch/rust.txt"
  DARK_SL2_CONTORSION_GAUSSIAN=0 "$kernel" -noprompt -script \
    "code/wolfram/$stem.wl" > "$scratch/wolfram.txt"
  cmp "results/${stem}_rust.txt" "$scratch/rust.txt"
  cmp "results/${stem}_wolfram.txt" "$scratch/wolfram.txt"
)
```

<!-- CLAIMS: C-006 -->
To replay the standalone contraction, use the same kernel command with the transverse contraction script and compare stdout with its namesake Wolfram result. For the figure comparison, rasterize the archived and rebuilt PDFs at 100 dots per inch and compare the two PPM files with `cmp`.

<!-- CLAIMS: C-007 -->
The archived byte comparisons identify the edition of the output that was executed. For other toolchain versions, compare the labeled values and the program assertions as well. The fixed-coframe, normal-state, and projected equations retain their original assumptions.
