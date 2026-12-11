# Provenance of dynamical transverse feedback

<!-- CLAIMS: C-001 -->
DS-B75 uses mass $m_f=3$, band chemical potential $\mu=0.7356548841607255$, temperature $T=0.006$, and the form factor $w(k)=[1+(k^2-2m_f\mu)^2/4]^{-1}$. Rust solves the nonlinear anomalous and normal profiles on an symmetric finite set of fermionic Matsubara indices without a periodic endpoint condition. It evaluates the instantaneous reference sum analytically and adds the finite sum of differences, performs radial and angular midpoint integrals, and computes the transverse exchange with the normalized Fermi-surface weight $2(1-y)$ for $y=q^2/(4k_F^2)$. The substitution $y=x^4$ resolves small momentum transfers. Early rows change $N$ with the spatial and transfer meshes held fixed. The finite-radius rows use a separate common grid. The fine row changes both sets of resolutions. The frozen-feedback comparison freezes the entire transverse kernel at the calibrated instantaneous gap $0.025$ while updating the two fermion profiles (DS-B75).

<!-- CLAIMS: C-002 -->
DS-B76 checks the quadratic form for the Maxwell and auxiliary transverse amplitudes using squared number charge $e_d^2=0.15$, photon speed 4, and auxiliary compliance $0.7/[1+(\nu/0.15)^2]$ at imaginary boson frequency $\nu$. Rust compares the coupled solutions at two equal and opposite variations of the pair source and verifies the analytic matrix derivatives. Installed Wolfram independently rebuilds the radial sums, current ring, transfer projection and the anomalous and normal right-hand sides from the archived profile with $N=32$ retained nonnegative fermionic indices and their reflected negative indices. This is an independently evaluated full forward residual on that mesh. The Wolfram checks of the covariance, vertex and derivatives use exact symbolic algebra (DS-B75, DS-B76).

<!-- CLAIMS: C-003 -->
Run from the repository root. The Cargo commands reproduce the cutoff comparisons, profiles and source probe. The Wolfram command reads the already archived fermion profile from the repository.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/continuum_transverse_feedback/Cargo.toml"
    cargo run --release --locked --offline --manifest-path "$pkg"
    cargo run --release --locked --offline --manifest-path "$pkg" -- --fine
    cargo run --release --locked --offline --manifest-path "$pkg" -- --extra-cutoffs
    cargo run --release --locked --offline --manifest-path "$pkg" -- --frequencies
    cargo run --release --locked --offline --manifest-path "$pkg" -- --probe
    cargo run --release --locked --offline --manifest-path "$pkg" -- --bosons
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/continuum_transverse_feedback.wl"

<!-- CLAIMS: C-005 -->
The figure reads the retained 32-index frequency profile. Its left curve gives the ratio $\phi_n/Z_n$ between the two projected fermion profiles. The other curves give the photon propagator and the transverse vertex at $q=0.8$ as the boson frequency is varied (DS-B75, DS-B76).
