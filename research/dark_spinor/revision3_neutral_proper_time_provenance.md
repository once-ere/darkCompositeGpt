# Provenance of the Revision 3 proper-time contact vacuum

<!-- CLAIMS: C-001 -->
The previous sharp spatial cutoff benchmark used a constant pseudoscalar and a fermion determinant at 82f8ef1. This stage uses a lower cutoff on Euclidean proper time and normalizes $V(0)$ to zero in the difference. It computes the constant part of the vacuum stress with respect to the inverse metric. Both the bare coupling $g=G_P\Lambda^2$ and the energy density in units of $\Lambda^4$ use the proper-time scale $\Lambda$ (DS-G56, DS-G57, DS-G68, DS-G69).

<!-- CLAIMS: C-002 -->
The source, Rust curve data and three printed reports are at 1b2cc56. Rust uses composite Simpson quadrature after mapping the proper-time domain to the unit interval, then bisects the stationary equation and checks the curvature by finite differences. Python uses a series for the exponential integral and checks stress by finite differences of the metric volume. The installed Wolfram kernel uses generalized exponential integrals and differentiates the inverse-metric volume exactly. The three implementations reproduce the reported critical coupling, location of the minima, curvature and relative stress to the displayed precision (DS-G68, DS-G69).

<!-- CLAIMS: C-003 -->
Run these commands from the repository root to reproduce the checks and plot.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_vacuum/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_proper_time
    python3 -B "$rs/code/python/neutral_proper_time.py"
    src="$PWD/$rs/code/wolfram/neutral_proper_time.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 45 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_proper_time -- --curve > "$out/neutral_proper_time_curve.csv"
    fig="$PWD/$rs/code/figures/neutral_proper_time_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
