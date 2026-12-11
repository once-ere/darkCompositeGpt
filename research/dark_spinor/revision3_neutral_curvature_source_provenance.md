# Provenance of the neutral condensate curvature source

<!-- CLAIMS: C-001 -->
The flat benchmark is the proper-time neutral contact saddle at 6eb608d. In the curved calculation the parity-even squared Dirac determinant uses the same subtraction and cutoff. For the spinor Laplace-type operator the first curvature coefficient per spin component is $-R_E/12$, since its endomorphism in heat-kernel convention is $-R_E/4$. The four-sphere spectral sum checks this sign with the positive-sphere scalar curvature convention (DS-G68, DS-G80, DS-G81). [Vassilevich, Eq. 4.27](https://arxiv.org/pdf/hep-th/0306138#page=40) · [Camporesi and Higuchi, Eqs. 4.12–4.14](https://arxiv.org/pdf/gr-qc/9505009#page=16).

<!-- CLAIMS: C-002 -->
The source and reports for the curvature coefficient and saddle shift are at 19d7a28. Rust sums the spinor spectrum, bisects the stationary equation and uses central differences on the two curvature signs. Python uses the exponential-integral series and an independent sum of spinor multiplicities, and the installed Wolfram kernel uses generalized exponential integrals and differentiates the stationary equation. The FLRW test at fd89377 independently evaluates the metric expression in Wolfram and numerically verifies its continuity identity in Python. The calculation fixes the relative stress within the indicated bare nonminimal-coupling prescription (DS-G80, DS-G81, DS-G82).

<!-- CLAIMS: C-003 -->
From the repository root, run the following commands. The figure uses the stationary-source curve produced by Rust (DS-G81).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_vacuum/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_curvature_source
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_curvature_source
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    for item in neutral_curvature_source neutral_curvature_flrw; do
      python3 -B "$rs/code/python/$item.py"
      src="$PWD/$rs/code/wolfram/$item.wl"
      gtimeout -k 5 45 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
    done
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_curvature_source -- --curve > "$out/neutral_curvature_source_curve.csv"
    fig="$PWD/$rs/code/figures/neutral_curvature_source_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
