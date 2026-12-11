# Provenance of the Revision 3 spatial response

<!-- CLAIMS: C-001 -->
The homogeneous saddle is at 82f8ef1 and the zero-momentum pole is at 2c1d2e4. The small-momentum response uses the same fixed spatial cutoff on central loop momentum. Routing the momenta symmetrically and using the interband particle–antiparticle projectors gives an angular-average derivative at fixed integration region.

<!-- CLAIMS: C-002 -->
The archived Wolfram check expands the integrand, the Rust binary integrates the angle-expanded formula, and Python checks it by finite-differencing the direct angle and radial integrations. The three computations agree for the static and pole slopes shown in the note. The checked code and outputs are at 2bc6d5d. The figure plots first-order lines using these slopes in inverse-kernel units (DS-G64, DS-G65).

<!-- CLAIMS: C-003 -->
From the repository root, reproduce the gradient check and derivative plot.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_vacuum/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_gradient
    python3 -B "$rs/code/python/neutral_vacuum_gradient.py"
    calc="$PWD/$rs/code/wolfram/neutral_vacuum_gradient.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 55 "$wl" -noprompt -run "Get[\"$calc\"];Exit[]"
    out=$(mktemp -d)
    fig="$PWD/$rs/code/figures/neutral_vacuum_spatial_slopes.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
    pdftoppm -r 145 -png -singlefile "$out/neutral_vacuum_spatial_slopes.pdf" \
      "$out/neutral_vacuum_spatial_slopes"
