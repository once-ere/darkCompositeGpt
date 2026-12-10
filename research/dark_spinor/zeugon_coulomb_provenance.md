# Provenance of the zeugon Coulomb calculation

<!-- CLAIMS: C-001 -->
The short-distance rate is DS-G32, with independent polarization checks published at 94ad745 and analysis at 0846427. The unenhanced benchmark and numerical inputs are recorded at 2ec31df, with code and outputs at ed52570. The scattering formula is the standard pure Coulomb $s$-wave factor. [Iengo, JHEP 05 (2009) 024](https://arxiv.org/abs/0902.0688).

<!-- CLAIMS: C-002 -->
The local Wolfram kernel integrates the thermal and tail measures over the full speed domain and evaluates the Maxwell inverse-speed moment (DS-G38, DS-G39, DS-G40). The standard-library Rust package subtracts the analytic low-speed contribution before quadrature. It compares two Simpson grids on $0\le w\le10$ and computes the mass by an independent quadratic root. The three reported benchmark values agree between the two programs. The checked source and outputs are on main at commit 38aaab8. Outputs are in research/dark_spinor/results and begin with zeugon_coulomb. These integrations are quadratures.

<!-- CLAIMS: C-003 -->
From the repository root on the project Mac, run

<!-- CLAIMS: C-004 -->
    cargo build --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/zeugon_coulomb/Cargo.toml
    cargo run --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/zeugon_coulomb/Cargo.toml
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/research/dark_spinor/code/wolfram/zeugon_coulomb.wl\"];Exit[]"
