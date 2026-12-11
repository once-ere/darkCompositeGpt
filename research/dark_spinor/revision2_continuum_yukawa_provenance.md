# Provenance of the continuum Yukawa saddle and gauge insertion

<!-- CLAIMS: C-001 -->
DS-B71 fixes mass $m_f=3$, chemical potential $\mu_R=0.7356548841607255$, and the two attraction parameters $(g_j^2,M_j)=(4.2,1),(0.15,0.5)$. It integrates the isotropic two-Yukawa pairing gap over the full radial domain, split at $k_F=\sqrt{2m_f\mu_R}$. Rust uses midpoint integration on two intervals, including the rational transformation of the upper half-line. The linearized onset comes from iteration on the positive pairing matrix with zero gap, followed by a temperature bracket. Installed Wolfram uses Gauss–Legendre nodes on the two transformed intervals, a separate eigenvalue calculation, and the same physical inputs. The finite-cutoff rows use Rust. The independent discretizations produce the full-domain gap and onset comparisons (DS-B71).

<!-- CLAIMS: C-002 -->
DS-B72 uses the two line integrals from the pair center to the endpoints for a same-unit-charge number probe. For the finite transfer along $z$, Rust differentiates the Yukawa integral for the solved gap and uses composite Simpson integration along straight Wilson paths. The bent paths give an endpoint transverse derivative. Installed Wolfram independently differentiates the exchange expression and evaluates the two path coefficients by direct quadrature. It separately checks the reflection-zero and longitudinal contraction. DS-B73 computes the density and uniform transverse limit at the same saddle, with probe charge squared $e_d^2=0.15$. The paired identity-vertex overlap and the cancelling opposite half-link phases are checked in the two implementations (DS-B72, DS-B73).

<!-- CLAIMS: C-003 -->
Run from the repository root. The commands print the momentum cutoff sequence, Wilson-path vertex, uniform screening and independent quadratures.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/continuum_yukawa_gap/Cargo.toml"
    cargo run --release --locked --offline --manifest-path "$pkg"
    cargo run --release --locked --offline --manifest-path "$pkg" -- --vertex
    cargo run --release --locked --offline --manifest-path "$pkg" -- --screen-uniform
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/continuum_yukawa_gap.wl"

<!-- CLAIMS: C-005 -->
The gap figure uses the 192-panel finite-cutoff rows and the finest mapped row, assigning inverse cutoff zero to the latter. The vertex figure uses the rows with positive $k_z$, where $k_z$ is the momentum component parallel to the transfer. These filters reproduce their input tables from the retained CSVs (DS-B71, DS-B72).

<!-- CLAIMS: C-006 -->
    rs=research/dark_spinor
    awk -F, 'BEGIN {print "inverse_cutoff,gap_kf"}
      $1!="infinite" && $2==192 {print 1/$1","$4}
      $1=="infinite" && $2==384 {print 0","$4}
    ' "$rs/results/continuum_yukawa_gap_rust.csv"
    awk -F, 'NR==1 || $2>0' "$rs/results/continuum_yukawa_vertex_rust.csv"
