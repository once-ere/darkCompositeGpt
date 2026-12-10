# Static zeugon trial calculation provenance

<!-- CLAIMS: C-001 -->
The calculation was performed on 10 December 2026. Its inputs are the symmetric neutral two-adjoint space and the leading static massive-vector exchange kernel. The internal matrix is checked by DS-G12. DS-B02 and DS-B03 correspond to orbital angular momentum zero and one in a normalized radial trial state. The reduced mass, mediator mass, and gauge strength enter only through the dimensionless strength and the energy scale.

<!-- CLAIMS: C-002 -->
Commit d4047ae contains the three implementations and all retained output. The Python program checks rational energies and thresholds. The Wolfram program checks the radial moment cancellations and threshold derivative exactly, then evaluates both rational examples. The Rust Cargo program independently evaluates the same radial integrals numerically and compares with the analytic expression. All three report passing DS-B02 and DS-B03. No integration of a differential equation was used.

<!-- CLAIMS: C-003 -->
From the repository root on the project Mac, reproduce the Python and Cargo runs as follows.

<!-- CLAIMS: C-004 -->
```sh
python3 -B research/dark_spinor/code/python/zeugon_trial.py
cd research/dark_spinor/code/rust/zeugon_trial
cargo build --locked --release
cargo run --locked --release
```

<!-- CLAIMS: C-005 -->
From the repository root, run the following for the local Wolfram calculation.

<!-- CLAIMS: C-006 -->
```sh
cd research/dark_spinor/code/wolfram
gtimeout -k 5 50 \
  /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/zeugon_trial.wl\"];Exit[]"
```

<!-- CLAIMS: C-007 -->
The thresholds are sufficient within the static trial model and depend on the assumed nonrelativistic kernel. The calculation does not supply an exact spectrum or account for many-body or relativistic effects.
