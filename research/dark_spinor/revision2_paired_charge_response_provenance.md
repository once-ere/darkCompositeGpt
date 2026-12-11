# Provenance of the Revision 2 gapped charge response

<!-- CLAIMS: C-001 -->
The model isolates a fully gapped, opposite-charge pair block with equal populations. The external vertex is the identity in its two-dimensional particle-hole basis. The phase charge of a neutral pair is separate from this Abelian density vertex. The response uses fixed central energy cutoff $\omega_c$, the band energies at $\xi\pm v_F|\mathbf q|y/2$, and the normal two-branch susceptibility $2N_0$ as its reference (DS-B10, DS-B40, DS-B41).

<!-- CLAIMS: C-002 -->
The source, curve data and three reports are at 0391c2b. Rust uses two-dimensional quadrature after stretching the radial coordinate. The installed Wolfram kernel independently traces the projectors, checks their orthogonality at coincident momentum, and integrates the finite-cutoff expression. At the four tested momenta their normalized responses agree within $10^{-9}$. Python checks the same momenta against the analytic infinite-shell radial integral, agreeing within $10^{-8}$ at the tested cutoff. The two implementations with the finite cutoff both evaluate its small-momentum coefficient (DS-B40, DS-B41).

<!-- CLAIMS: C-003 -->
From the repository root, reproduce the numerical reports and the figure.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin paired_charge_response
    python3 -B "$rs/code/python/mixed_pair_charge_response.py"
    src="$PWD/$rs/code/wolfram/mixed_pair_charge_response.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 65 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin paired_charge_response -- --curve > "$out/mixed_pair_charge_response_curve.csv"
    fig="$PWD/$rs/code/figures/mixed_pair_charge_response_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
