# Provenance of the Cartan damping and transverse-response replay

<!-- CLAIMS: C-001 -->
On 11 December 2026, Codex added student-oriented comments to four Rust entry points, five Wolfram scripts, and three LaTeX figure sources. The checks concern the mixed auxiliary quadratic matrix, positive damping and its finite part, and a normal-state transverse-response example in the earlier project revision. Every Rust package retains its own build instructions, and each Wolfram script now gives its invocation and expected output file (DS-G99v, DS-G99w, DS-G99x, DS-G97a, DS-B77).

<!-- CLAIMS: C-002 -->
Five Rust modes and five Wolfram scripts ran from the local checkout. Rust used `cargo build` and `cargo run` with `--release --locked --offline` and the package manifest. The second finite-part run passes `-- --double-soft`. The Wolfram runs used `/Applications/Wolfram.app/Contents/MacOS/WolframKernel` with `-noprompt -script`. The output verification used serial Wolfram invocations for the rank, determinant-only, and two-direction finite-part scripts. All ten outputs matched the archived bytes on successful execution. The archive and reproduced SHA-256 digests are preserved in `results/cartan_d2_replay_evidence.csv` (DS-G99v, DS-G99w, DS-G99x, DS-G97a, DS-B77).

<!-- CLAIMS: C-003 -->
For the figures, pdfTeX compiled the commented sources using the retained comma-separated inputs. Running `pdftoppm -r 100 -singlefile` on the rebuilt and archived PDFs produced identical raster bytes for all three plots. The digests in the same verification record apply to those rendered PPM files (DS-G99v, DS-G99w, DS-G99x, DS-G97a, DS-B77).

## Repeat one representative comparison

<!-- CLAIMS: C-004 -->
This example reproduces the retained determinant-only result. Start in the checkout and retain standard output from each run (DS-G97a).

<!-- CLAIMS: C-005 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
work=$(mktemp -d) || exit
(
  set -e
  stem=cartan_determinant_corner
  pkg="code/rust/$stem/Cargo.toml"
  cargo build --manifest-path "$pkg" --release --locked --offline
  cargo run --manifest-path "$pkg" --release --locked --offline \
    > "$work/rust.csv"
  "$kernel" -noprompt -script "code/wolfram/$stem.wl" > "$work/wolfram.txt"
  cmp "results/${stem}_rust.csv" "$work/rust.csv"
  cmp "results/${stem}_wolfram.txt" "$work/wolfram.txt"
)
```
