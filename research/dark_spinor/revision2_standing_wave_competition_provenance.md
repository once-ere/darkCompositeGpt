# Provenance of the Revision 2 standing-wave competition scan

<!-- CLAIMS: C-001 -->
The calculation compares equal-amplitude opposite harmonics with the uniform, normal, and bounded single-plane-wave references in the same constant-density-of-states shell. The variables are $b=h/\Delta_0$, $d$ equal to each Fourier amplitude divided by $\Delta_0$, and $u=v_F|Q|/(2\Delta_0)$. Here $Q$ is the pairing momentum, $h$ is half the chemical-potential difference, and $v_F$ is the Fermi speed. The energy is in units of $N_0\Delta_0^2$, with $N_0$ the paired-branch density of states. The fixed standing-wave spectral checks are at 3712e73 and the reference plane-wave energies at 8d90042 (DS-B33, DS-B34, DS-B35).

<!-- CLAIMS: C-002 -->
The new runner, selection data and finer check are at 6fa5ac1. The runner scans the trial grid with only the interference cutoff reduced and keeps the two independent plane-wave energies at the physical cutoff. The selected candidates are then reevaluated at Gauss–Legendre orders 28/16/12 for angle, Bloch momentum and each frequency segment. Three points are reevaluated at the same physical cutoff and orders 42/22/14. Both evaluations use the same Rust functional. Independent dense spectral and determinant checks of the underlying subtraction apply at the earlier finite-chain benchmark (DS-B34, DS-B35, DS-B38, DS-B39).

<!-- CLAIMS: C-003 -->
The five-row table is archived as figures/mixed_pair_standing_scan.csv and the three fine-grid checks as results/mixed_pair_standing_scan_fine.txt (DS-B38, DS-B39). Reproduce them from the repository root.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    out=$(mktemp -d)
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    CARGO_TARGET_DIR="$out" cargo build --offline --locked --release \
      --manifest-path "$manifest" --bin nonlinear_standing_wave
    calc="$rs/code/python/mixed_pair_standing_scan.py"
    bin="$out/release/nonlinear_standing_wave"
    ff="$rs/figures/mixed_pair_nonlinear_curve.csv"
    python3 -B "$calc" "$bin" "$ff" > "$out/standing.csv"
    python3 -B "$calc" "$bin" "$ff" --fine-csv "$out/standing.csv" > "$out/fine.txt"
    cmp "$out/standing.csv" "$rs/figures/mixed_pair_standing_scan.csv"
    cmp "$out/fine.txt" "$rs/results/mixed_pair_standing_scan_fine.txt"
