# Projected zeugon shell provenance

<!-- CLAIMS: C-001 -->
The model inputs are two dark species of opposite intrinsic parity, one compact adjoint singlet trial pair, a finite Fermi sphere, and a constant-gap shell. The pair property is checked by DS-G14. The static input uses only the massive exchange and the broken-generator expectation checked by DS-G03. The interaction, mass, and cutoff used in the numerical illustration are not fitted parameters.

<!-- CLAIMS: C-002 -->
Commit 58a053e contains source and outputs of DS-B04 and DS-B05. Wolfram integrates the angular kernel symbolically and evaluates the contact limit. Python verifies the endpoints of the logarithmic antiderivative and tests the shell stationarity. Rust evaluates the projection with a stable small-momentum formula and checks the shell gap and energy. The three runs agree at the precision shown.

<!-- CLAIMS: C-003 -->
From the repository root on the project Mac, reproduce the runs with these commands.

<!-- CLAIMS: C-004 -->
```sh
python3 -B research/dark_spinor/code/python/zeugon_matching.py
cd research/dark_spinor/code/rust/zeugon_matching
cargo build --locked --release
cargo run --locked --release
```

<!-- CLAIMS: C-005 -->
From the repository root, the Wolfram command is

<!-- CLAIMS: C-006 -->
```sh
cd research/dark_spinor/code/wolfram
gtimeout -k 5 80 \
  /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/zeugon_matching.wl\"];Exit[]"
```

<!-- CLAIMS: C-007 -->
The outputs are a conditional schematic matching of a massive exchange strength to a preselected shell. The computation did not solve independent microscopic condensate equations or compute the full residual gauge interaction.
