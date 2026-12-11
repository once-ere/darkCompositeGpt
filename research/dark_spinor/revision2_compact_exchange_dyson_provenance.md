# Provenance of the compact exchange and induced vertex calculation

<!-- CLAIMS: C-001 -->
The finite exchange functional uses $\Sigma(x,y)=-[V_M(x,y)+D(x,y)]G(x,y)$ and an internal bubble proportional to $-\operatorname{tr}[G(x,y)G(y,x)]$. Under the residual phase, $G(x,y)$ acquires the phase at $x$ and its inverse at $y$. The bubble is invariant and the exchange self-energy transforms covariantly. Differentiating the same equations produces the external vertex, including the derivative of the screened interaction. This derivative construction follows the conserving-response logic of Baym and Kadanoff. The internal polarization remains the ring approximation (DS-B58, DS-B59, DS-B60). [Baym and Kadanoff, 1961](https://doi.org/10.1103/PhysRev.124.287).

<!-- CLAIMS: C-002 -->
The 12- and 16-frequency solves, independent Python row replay, and installed Wolfram covariance check are at d3afc6c. Python reconstructs selected anomalous Dyson, screened interaction and polarization entries using independently evaluated finite-grid and exact-free reference bubbles. It checks the telescoping Ward displacement. Rust solves the induced vertex itself. The higher frequency cutoff comparison is at a3a268d. The massless nonuniform Coulomb test is at ddfac10. The zero-mode projector is separately checked by exactly inverting the spatial box Laplacian on its zero-mean subspace (DS-B58, DS-B59, DS-B60, DS-B61, DS-B62).

<!-- CLAIMS: C-003 -->
Reproduce from the repository root. Append -- --curve for the frequency plot, -- --fine and -- --higher-cutoff for the frequency checks, and -- --neutral-coulomb for the projected spatial Coulomb inversion (DS-B58, DS-B61, DS-B62).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin compact_exchange_dyson
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin compact_exchange_dyson -- --state > "$out/state.csv"
    python3 -B "$rs/code/python/compact_exchange_dyson.py" "$out/state.csv"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/compact_exchange_dyson.wl"
