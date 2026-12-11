# Provenance of the Coulomb-enhanced Boltzmann calculation

<!-- CLAIMS: C-001 -->
The input Coulomb wave-function factor and thermal average are documented at 5e4e527. The unenhanced Boltzmann solver and normalization are documented at 4610d72. The specified Rust SolveIt revision remains 5360157f4f6160978f66400566c31b2ae25dd44d. [Wolfram IDA documentation](https://reference.wolfram.com/language/tutorial/NDSolveIDAMethod.html).

<!-- CLAIMS: C-002 -->
The Rust CVODE calculation reuses the Coulomb Simpson quadratures. Wolfram independently integrates the speed and tail measures and interpolates the thermal coefficient for the installed IDA residual method. Both runs include the inverse reaction during the numerical interval and change the endpoints and tolerances as a check. The checked code and outputs were published at 8c0339e. Their outputs begin with zeugon_coulomb_boltzmann in research/dark_spinor/results (DS-G50). Both previously published Rust commands were rerun with the shared quadrature code and reproduced their archived text exactly.

<!-- CLAIMS: C-003 -->
From the repository root on the project's Mac, run

<!-- CLAIMS: C-004 -->
    cargo fetch --locked \
      --manifest-path research/dark_spinor/code/rust/zeugon_boltzmann/Cargo.toml
    cargo build --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/zeugon_boltzmann/Cargo.toml
    cargo run --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/zeugon_boltzmann/Cargo.toml -- --coulomb
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run \
      "Get[\"$PWD/research/dark_spinor/code/wolfram/zeugon_coulomb_boltzmann.wl\"];Exit[]"
