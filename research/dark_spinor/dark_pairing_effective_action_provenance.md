# Static pairing and time-response provenance

<!-- CLAIMS: C-001 -->
The calculation assumes a finite-density shell containing two opposite-intrinsic-parity species of equal mass $m_d$. It projects massive zeugon exchange onto a single internal channel. The strength is $G_s=4\pi\alpha_d\log(1+4k_F^2/m_Z^2)/(3k_F^2)$, where $\alpha_d$ is the dark fine-structure constant, $k_F$ is the Fermi momentum and $m_Z$ is the vector mass (DS-B04). The benchmark uses $\alpha_d=0.1$, $k_F=m_Z$, $m_d=5m_Z$, and shell half-width $\omega_c=0.02m_Z$ (DS-B05).

<!-- CLAIMS: C-002 -->
DS-B04 and DS-B05 establish the projected shell input in the Python, Rust, and Wolfram implementations in commit 58a053e. The static constructions reuse that input. DS-B06 and DS-B07 in 1ce6c62 test the equal-time functional identity, benchmark saddle, radial curvature, and linear response to a projected static pair source.

<!-- CLAIMS: C-003 -->
DS-B08, DS-B09, and DS-B10 in aef5716 cover the exact Nambu weights and the static and frequency-squared integrals. The Python and Wolfram implementations check the projector weights using exact arithmetic. Python, Cargo Rust, and Wolfram check the benchmark integrals. Wolfram also differentiates the closed-form primitives. The two spectral denominators in the note follow from the assumed quadratic reference; the programs check the resulting small-frequency coefficients.

<!-- CLAIMS: C-004 -->
Run these commands from the project root. Use the installed Wolfram application and the Cargo manifests for both Rust calculations.

<!-- CLAIMS: C-005 -->
~~~sh
python3 -B research/dark_spinor/code/python/reduced_pairing.py
python3 -B research/dark_spinor/code/python/pair_temporal.py
(cd research/dark_spinor/code/rust/reduced_pairing && cargo run --locked)
(cd research/dark_spinor/code/rust/pair_temporal && cargo run --locked)
cd research/dark_spinor/code/wolfram
for stage_script in reduced_pairing pair_temporal; do
  gtimeout -k 5 60 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
    -noprompt -run "Get[\"$PWD/$stage_script.wl\"];Exit[]"
done
~~~

<!-- CLAIMS: C-006 -->
The conclusions depend on a selected one-channel, symmetric shell at zero temperature. Testing the same reduced functional in different languages verifies the implementation and identities. It leaves microscopic matching of the anomalous functional, bilocal dynamics, and observational predictions open.
