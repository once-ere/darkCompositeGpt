# Dark gravitational source provenance

<!-- CLAIMS: C-001 -->
The calculation uses the torsion-free tetrad formalism, the positive-signature Clifford convention, and a classical metric. The stress tensor convention is positive twice the variation with respect to the inverse metric. The effective condensate has a canonical complex scalar kinetic term by assumption.

<!-- CLAIMS: C-002 -->
Commit c084b85 contains the FLRW and Schwarzschild Einstein tensor checks L-D24 and L-D25 and the scalar continuity check L-D26. Wolfram used symbolic metric functions and Python used independent rational witnesses. A first Wolfram attempt shadowed the radial coordinate with the tensor summation index. The bounded process stopped, the index name was changed, and the second run passed all three checks. Only the passing run is retained with the corrected source.

<!-- CLAIMS: C-003 -->
Commit ec304e6 contains L-D27, which checks zero spin-connection insertion in a symmetric coframe variation in Python and Wolfram, and L-D28, which checks the complex scalar Hilbert tensor variation in Wolfram. The microscopic spinor field equation and tensor in the derivation also use integration by parts and the symmetric inverse-tetrad variation of the displayed action.

<!-- CLAIMS: C-004 -->
From the repository root, reproduce the checks with the following commands on the project Mac.

<!-- CLAIMS: C-005 -->
```sh
python3 -B research/dark_spinor/code/python/gravity_sources.py
python3 -B research/dark_spinor/code/python/spinor_stress_checks.py
cd research/dark_spinor/code/wolfram
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
for source in gravity_sources spinor_stress_checks; do
  gtimeout -k 5 100 "$kernel" \
    -noprompt -run "Get[\"$PWD/$source.wl\"];Exit[]"
done
```

<!-- CLAIMS: C-006 -->
The Schwarzschild result is a vacuum check. The FLRW result relates a homogeneous source to the geometry. Quantum stress renormalization, a microscopic derivation of the condensate kinetic term, and dark matter or dark energy inference were outside these calculations.
