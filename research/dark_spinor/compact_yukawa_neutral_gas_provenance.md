# Provenance of the compact Yukawa neutral gas

<!-- CLAIMS: P-001 -->
The masses and coupling ratios come from the distinct common-coupling Yukawa model at f6ab985. The free gas minimizes energy at prescribed total number and zero bulk gauge charge. Rust bisects the density constraint and Python and Wolfram independently solve it and evaluate the test dispersion (DS-G83, DS-G84, DS-B46, DS-B47).

<!-- CLAIMS: P-002 -->
The code and results are at 6de1b6f. Reproduce from the repository root. The Cargo package contains a locked manifest and build instructions.

<!-- CLAIMS: P-003 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/compact_gauge_uv/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_split_gas
    python3 -B "$rs/code/python/neutral_split_gas.py"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/neutral_split_gas.wl"

<!-- CLAIMS: P-004 -->
The figure source reads the Rust splitting sweep stored with it. Running the Rust binary with the additional arguments supplied in the package instructions regenerates that CSV (DS-B46).
