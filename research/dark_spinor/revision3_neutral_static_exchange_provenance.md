# Provenance of the Revision 3 static exchange bounds

<!-- CLAIMS: C-001 -->
The starting neutral matrix and massive-only exclusion precede this stage. The new comparison uses the same $\alpha_d=0.1$ and $m_d/m_Z=5$ benchmark and keeps both static propagators over finite transfer. The Coulomb term remains a separate matrix entry. The upper energy bound comes from a two-dimensional variational space. For the lower bound, only the kinetic energy required to control the off-diagonal Yukawa form is removed from the charged channel (DS-G12, DS-B26, DS-B27, DS-B36, DS-B37).

<!-- CLAIMS: C-002 -->
New source and outputs are at a70567b. Rust evaluates the angular logarithm and searches the two range parameters for a low trial energy. Python integrates the angle and radial matrix elements directly, and the installed Wolfram kernel evaluates the angle integral and independently solves the two trial stationarity equations. All codes agree on the displayed angular values to the shown precision, and their trial upper bounds agree within $10^{-12}$ in units of $m_Z$. The trial evaluated at the displayed rounded ranges suffices for the weaker rounded upper bound stated in the main note (DS-B36, DS-B37).

<!-- CLAIMS: C-003 -->
From the repository root, use the existing Cargo project with its new binary target. The published transcripts are in `research/dark_spinor/results` under the prefix `zeugon_vacuum_kernel`.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/zeugon_vacuum_bounds/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin vacuum_kernel
    python3 -B "$rs/code/python/zeugon_vacuum_kernel.py"
    src="$PWD/$rs/code/wolfram/zeugon_vacuum_kernel.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 4 40 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
