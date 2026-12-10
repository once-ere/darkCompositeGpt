# Provenance of the zeugon Boltzmann integration

<!-- CLAIMS: C-001 -->
The tree collision term and analytic matching approximation were archived at 0846427 and 2ec31df. This calculation retains the same charge counting, masses, constant visible counts, temperature ratio, and conversion to present density when integrating through departure from equilibrium. [Planck 2018 reference density](https://arxiv.org/abs/1807.06209).

<!-- CLAIMS: C-002 -->
The two runs use the installed Wolfram application with the IDA residual method and the designated Rust SolveIt implementation of CVODE in BDF mode. The Rust package locks the solver revision to 5360157f4f6160978f66400566c31b2ae25dd44d. IDA solves for the mass with FindRoot and CVODE uses a bracketed bisection around repeated integrations. The checked code and outputs are on main at 6e560f7. The archived outputs begin with zeugon_boltzmann under research/dark_spinor/results (DS-G41). [Wolfram IDA documentation](https://reference.wolfram.com/language/tutorial/NDSolveIDAMethod.html).

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac

<!-- CLAIMS: C-004 -->
    cargo fetch --locked \
      --manifest-path research/dark_spinor/code/rust/zeugon_boltzmann/Cargo.toml
    cargo build --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/zeugon_boltzmann/Cargo.toml
    cargo run --offline --locked --release \
      --manifest-path research/dark_spinor/code/rust/zeugon_boltzmann/Cargo.toml
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/research/dark_spinor/code/wolfram/zeugon_boltzmann.wl\"];Exit[]"
