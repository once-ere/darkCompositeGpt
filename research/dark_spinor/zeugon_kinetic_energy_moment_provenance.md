# Provenance of the annihilation energy moment and relic bound

<!-- CLAIMS: C-001 -->
The baseline history and kinetic integration are from fd89377. The extended equation takes the kinetic-energy moment of the forward Coulomb-enhanced annihilation sink. The relative Maxwell momentum weight and the same charge-symmetric pair event rate are used for number and energy. With a Maxwell distribution the center-of-mass velocity is independent of the relative velocity. In the low-velocity Coulomb limit the enhancement is proportional to the inverse speed, so the weighted relative second moment divided by the zeroth moment tends to one (DS-G38, DS-G78, DS-G85).

<!-- CLAIMS: C-002 -->
The forward energy-moment code and three reports are at f2c55cd. The Rust CVODE binary preserves its baseline mode and adds the energy-moment option. Python integrates both Maxwell moments directly. Wolfram IDA uses the independently checked low-speed limit for the post-tight-coupling energy term and evolves the coupled system at the Rust fitted mass. The relic bound is from the inequality $n_F+n_{\bar F}\ge|n_F-n_{\bar F}|$ for positive densities and the standard yield conversion from the baseline. Python and Wolfram check the bound independently at f6ab985 (DS-G85, DS-G86).

<!-- CLAIMS: C-003 -->
Reproduce the runs from the repository root. The companion figure uses the density difference from the Rust report, and scales the whole-budget fermion bound by its assigned fraction. Its input CSV is generated from the two published reports by the Python command below.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/zeugon_boltzmann/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin kinetic_populations -- --energy-moment
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    for item in kinetic_energy_moment dark_fermion_asymmetry; do
      python3 -B "$rs/code/python/$item.py"
      src="$PWD/$rs/code/wolfram/$item.wl"
      gtimeout -k 5 70 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
    done
    python3 -B "$rs/code/python/kinetic_moment_figure_data.py" \
      > "$rs/figures/kinetic_moment_predictions.csv"
