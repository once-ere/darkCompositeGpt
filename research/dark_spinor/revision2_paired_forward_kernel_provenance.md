# Provenance of the Revision 2 forward-kernel limit

<!-- CLAIMS: C-001 -->
The fully gapped static response has normalized small-momentum coefficient $C=(s-s^3/3)/12$ for $s=\omega_c/\sqrt{\omega_c^2+\Delta^2}$, cutoff $\omega_c$, and imposed gap $\Delta$. This stage retains that term alone in the forward propagator for $q\leq 0.1\Delta/v_F$, where $v_F$ is the common Fermi speed. The auxiliary mass $\eta$ measures the integrability of the infrared limit. The two radial legs share their Fermi wave number in the angular prefactor. For the internal line the radial energy still determines the minimum transfer through $|\xi|/v_F$ (DS-B40, DS-B42, DS-B43).

<!-- CLAIMS: C-002 -->
The source and three transcripts are at e21ddc2. Rust integrates the radial logarithm after the change $z=t^2$. Python integrates each term of the binomial expansion of $(1+a^2z^2)^{-1/2}$ against $-2\log z$, with $a=v_F q_*/\Delta=0.1$. The installed Wolfram kernel independently integrates the regulated and unregulated logarithms. The unregulated dimensionless integrals agree within $6\times10^{-10}$. The on-shell logarithm is evaluated separately, where it increases without bound as $\eta\to0$ (DS-B42, DS-B43).

<!-- CLAIMS: C-003 -->
Reproduce the calculation from the repository root. The archived text reports use the prefix mixed_pair_forward_kernel in the results folder.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin paired_forward_kernel
    python3 -B "$rs/code/python/mixed_pair_forward_kernel.py"
    src="$PWD/$rs/code/wolfram/mixed_pair_forward_kernel.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 45 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
