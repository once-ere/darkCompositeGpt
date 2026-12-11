# Provenance of the Revision 2 off-shell gap and static feedback

<!-- CLAIMS: C-001 -->
The calculation uses the compact singlet weights of the prior exchange projections, the normal static Abelian Lindhard response, the balanced gapped charge bubble, and the integrable radial forward limit. The static closure multiplies the normal Lindhard shape by the normalized wide-shell paired response at the Fermi-surface gap. The charged population and the density of states are held fixed. The interpolation is an assumption about a static scalar polarization, with no vertex or frequency feedback imposed (DS-G12, DS-B04, DS-B15, DS-B40, DS-B41, DS-B42, DS-B43, DS-B44).

<!-- CLAIMS: C-002 -->
The source, data and outputs are at d8e75a9. Rust integrates transfer momentum on a logarithmic grid, averages the singular radial diagonal over its cell and iterates the balanced gap. Python reintegrates three archived profile rows with independent transfer and radial quadrature. The relative discrepancy on those rows is below $1.1\times10^{-5}$. The installed Wolfram kernel performs independent wide-shell response quadrature and verifies the stationary grand-potential identity. The two radial grid levels use 48 and 96 points. The reported rescaling response agrees on two perturbation sizes (DS-B44, DS-B45).

<!-- CLAIMS: C-003 -->
Run from the repository root. The Python row verifier reads the generated CSV by its optional file argument.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bin off_shell_gap
    cargo run --offline --locked --release --manifest-path "$manifest" --bin off_shell_gap
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin off_shell_gap -- --curve > "$out/mixed_pair_off_shell_curve.csv"
    python3 -B "$rs/code/python/mixed_pair_off_shell.py" "$out/mixed_pair_off_shell_curve.csv"
    src="$PWD/$rs/code/wolfram/mixed_pair_off_shell.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 40 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
    fig="$PWD/$rs/code/figures/mixed_pair_off_shell_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
