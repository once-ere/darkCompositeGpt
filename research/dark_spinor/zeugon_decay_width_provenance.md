# Provenance of the zeugon decay calculation

<!-- CLAIMS: C-001 -->
The compact charge assignment and adjoint generator signs are checked by DS-G07 and DS-G11 in the model foundation. The width calculation uses the ordinary two-body phase space in the vector rest frame. [Particle Data Group, two-body kinematics](https://pdg.lbl.gov/2024/reviews/rpp2024-rev-kinematics.pdf#page=3).

<!-- CLAIMS: C-002 -->
DS-G29 and DS-G30 at a6ffdc7 check the two ladder couplings, current trace and the open- and closed-channel benchmarks. Python verifies Gaussian-integer matrix products and exact rational masses and momenta. Wolfram evaluates the trace with symbolic energy and momentum and imposes the on-shell relation. The standalone Rust package checks the numerical width and its vanishing at and below threshold, and was run with Cargo in its final repository folder.

<!-- CLAIMS: C-003 -->
Reproduce the calculations from the repository root on the project Mac. The outputs begin with zeugon_decay_width under research/dark_spinor/results.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/zeugon_decay_width.py
cargo build --offline --locked --release \
  --manifest-path research/dark_spinor/code/rust/zeugon_decay_width/Cargo.toml
cargo run --offline --locked --release \
  --manifest-path research/dark_spinor/code/rust/zeugon_decay_width/Cargo.toml
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/zeugon_decay_width.wl\"];Exit[]"
~~~
