# Provenance of the compact gauge ultraviolet test

<!-- CLAIMS: C-001 -->
The underlying compact field content is the vectorlike adjoint matter and real adjoint Higgs of the dark-spinor foundation. The calculation retains its dimension-four gauge and quartic interactions with no Yukawa term. For the scalar beta function, use the dimension-three real multiplet result with quadratic Casimir two. The source coupling multiplying $(\varphi^a\varphi^a)^2$ is $\lambda_\varphi/4$ in the normalization used here. The gauge beta function follows from $b=11C_A/3-4n_D T_{\rm adj}/3-T_{\rm adj}/6$, where the adjoint Casimir $C_A$ and index $T_{\rm adj}$ equal two (DS-G76). [General scalar equations B.1–B.3](https://scoap3-prod-backend.s3.cern.ch/media/files/20897/10.1007/JHEP07%282017%29113_a.pdf#page=35) · [Einhorn and Jones, Eq. 3.3](https://arxiv.org/pdf/1705.00751#page=5).

<!-- CLAIMS: C-002 -->
The Rust, Python and installed Wolfram Language checks are published at f848575. Rust uses the completed-square solution of the ratio equation and evaluates the graph data from that solution. Python independently integrates the inverse polynomial with an infinite-endpoint change of variable. Wolfram computes the polynomial minimum and integrated times at exact coefficient values. All three agree on the formal scales to the displayed precision. The formal pole is a property of the one-loop equation and supplies no measurable ultraviolet scale by itself (DS-G76, DS-G77).

<!-- CLAIMS: C-003 -->
Reproduce from the repository root with the locked Cargo package and the installed Wolfram kernel.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/compact_gauge_uv/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest"
    cargo run --offline --locked --release --manifest-path "$manifest"
    python3 -B "$rs/code/python/compact_gauge_uv.py"
    src="$PWD/$rs/code/wolfram/compact_gauge_uv.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 45 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      -- --curve > "$out/compact_gauge_uv_curve.csv"
    fig="$PWD/$rs/code/figures/compact_gauge_uv_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
