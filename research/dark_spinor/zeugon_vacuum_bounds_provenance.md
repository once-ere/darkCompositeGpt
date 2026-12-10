# Provenance of the static vacuum bounds

<!-- CLAIMS: C-001 -->
The neutral exchange matrices are DS-G12 at 6662d00. The comparison finite-density massive exchange benchmark is DS-B05 at 58a053e. The vacuum exclusion uses the radial potential moment and an elementary quadratic-form estimate. Bargmann is cited for the general class of related central-field bounds. [Bargmann, 1952](https://doi.org/10.1073/pnas.38.11.961).

<!-- CLAIMS: C-002 -->
DS-B26 and DS-B27 are archived at 379c2ac. Python uses exact rational moments, Wolfram verifies the positive-mediator integral and the symbolically minimized trial, and Rust independently evaluates and validates the benchmark. The expressions are vacuum bounds in the stated leading static model. The trial energy is an upper bound and leaves the actual spectrum open.

<!-- CLAIMS: C-003 -->
The Rust calculation is a standalone Cargo package with its own manifest, lockfile and build instructions. It specifies a local Cargo workspace boundary so that Cargo can build it without reading the parent directory’s unrelated manifest. Run from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/zeugon_vacuum_bounds.py
cargo build --offline --locked --release \
  --manifest-path research/dark_spinor/code/rust/zeugon_vacuum_bounds/Cargo.toml
cargo run --offline --locked --release \
  --manifest-path research/dark_spinor/code/rust/zeugon_vacuum_bounds/Cargo.toml
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/zeugon_vacuum_bounds.wl\"];Exit[]"
~~~
