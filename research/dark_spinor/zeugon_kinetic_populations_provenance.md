# Provenance of the kinetic and chemical population calculation

<!-- CLAIMS: C-001 -->
The annihilation inputs are the opposite-charge tree coefficient from the checked threshold amplitude and the vacuum Coulomb thermal average. The benchmark extends the previous one-channel integrations by evolving the kinetic temperature with massless-vector drag. The Thomson approximation assumes a heavy point charge for the leading low-energy transport coefficient and uses $\gamma=4\rho_{A^3}\sigma_T/(3M)$ in an isotropic radiation bath. No late transfer to the visible bath is included (DS-G32, DS-G38, DS-G50, DS-G78). [Bjerrum-Bohr et al., low-energy spin-independent limit](https://arxiv.org/abs/1410.4148) · [Feng, Kaplinghat and Yu, kinetic decoupling discussion](https://arxiv.org/abs/1005.4678).

<!-- CLAIMS: C-002 -->
The smooth entropy history is a benchmark input. Each step turns on from zero to one as $z$ runs from zero to one, using $z^2(3-2z)$ with $z=(1+\log(T_d/T_*)/w_*)/2$ clipped to that interval. The common increments in the energy and entropy counts are $20.5$, $24.5$, $44.5$ and $6.5$ at $T_*=40$, $0.8$, $0.055$ and $0.027$ GeV, with half-widths $w_*=0.65$, $0.65$, $0.65$ and $0.55$. The final step at $0.00015$ GeV with half-width $0.65$ adds $6.84$ to entropy and $7.39$ to energy. The low-temperature floors are $g_s=3.91$ and $g_\rho=3.36$. The fit uses the combined yield of both charge states and a prescribed cosmological background (DS-G78, DS-G79).

<!-- CLAIMS: C-003 -->
The source and reports are at aa9db4c. Rust uses the prescribed pure-Rust CVODE BDF implementation with locked dependency, and the independent installed Wolfram IDA solve reproduces the fitted-mass abundance to better than $2\times10^{-9}$ in $\Omega_Zh^2$. Python independently verifies the temperature ratio from entropy conservation, the drag crossing and the yield-to-density conversion. The fit is performed by Rust. The plotted history uses its fitted benchmark (DS-G78, DS-G79).

<!-- CLAIMS: C-004 -->
From the repository root, use the project Rust solver and installed Wolfram kernel.

<!-- CLAIMS: C-005 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/zeugon_boltzmann/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin kinetic_populations
    python3 -B "$rs/code/python/kinetic_populations.py"
    src="$PWD/$rs/code/wolfram/kinetic_populations.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 75 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin kinetic_populations -- --curve > "$out/kinetic_populations_curve.csv"
    fig="$PWD/$rs/code/figures/kinetic_populations_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
