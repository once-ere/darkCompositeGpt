# Provenance of the zeugon annihilation calculation

<!-- CLAIMS: C-001 -->
The compact vector masses and remnant charge are covered by DS-G07 in the model foundation. The threshold rate is compared with the massless limit in the literature for a related charged-vector theory. No portal or additional matter interaction from that model enters this calculation. [Vector self-interacting dark matter, Eq. (5.8)](https://arxiv.org/pdf/1907.10217#page=12).

<!-- CLAIMS: C-002 -->
DS-G31, DS-G32 and DS-G33 at 94ad745 check the threshold tensor, both Ward contractions, the polarization sum and its spin projection. Python uses exact rational entries. Wolfram constructs the independent component table and tests the same tensor and spin sums. The Rust package checks the numerical benchmark from the spin-averaged expression and was built and run in its final repository folder through Cargo.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac. The archived outputs begin with zeugon_annihilation in research/dark_spinor/results.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/zeugon_annihilation.py
cargo build --offline --locked --release \
  --manifest-path research/dark_spinor/code/rust/zeugon_annihilation/Cargo.toml
cargo run --offline --locked --release \
  --manifest-path research/dark_spinor/code/rust/zeugon_annihilation/Cargo.toml
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/zeugon_annihilation.wl\"];Exit[]"
~~~
