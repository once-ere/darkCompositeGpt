# Provenance of the compact adjoint Yukawa trajectory

<!-- CLAIMS: C-001 -->
The unextended compact one-loop flow is at f848575 with its audited report at 160174e. The real Yukawa term is a gauge-invariant interaction added to the existing matter representations. For an adjoint generator $T_d^a$ the Weyl matrix can be taken as $Y^a=yJ\otimes T_d^a$ for $J=\left(\begin{smallmatrix}0&1\\-1&0\end{smallmatrix}\right)$ per Dirac species. The contractions use the two-component convention of Luo, Wang and Xiao, including its scalar anomalous-dimension term. The scalar quartic convention is $V_4=\lambda_\varphi(\varphi^a\varphi^a)^2/4$. The tree mass displacement comes from the residual eigenvalues of $T_d^3$ (DS-G07, DS-G76, DS-G83, DS-G84). [Luo, Wang and Xiao, Eqs. 30–43](https://arxiv.org/pdf/hep-ph/0211440#page=4).

<!-- CLAIMS: C-002 -->
The code and outputs are at 62ce1f0. Rust evaluates the positive fixed ratios and their ultraviolet flow slopes and supplies the plotted flow data. Python explicitly contracts the Weyl matrices and independently bisects the positive quartic root. Wolfram computes the traces and eigenvalues with exact matrices. The normalization $g_d^2/(4\pi)=0.1$ at the reference scale serves only to plot an example on the tuned rays (DS-G83, DS-G84).

<!-- CLAIMS: C-003 -->
Reproduce from the repository root.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/compact_gauge_uv/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin compact_yukawa_ray
    python3 -B "$rs/code/python/compact_yukawa_ray.py"
    src="$PWD/$rs/code/wolfram/compact_yukawa_ray.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 45 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin compact_yukawa_ray -- --curve > "$out/compact_yukawa_ray_curve.csv"
    fig="$PWD/$rs/code/figures/compact_yukawa_ray_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$fig")
