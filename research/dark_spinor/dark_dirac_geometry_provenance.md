# Dark Dirac geometry provenance

<!-- CLAIMS: C-001 -->
The derivation uses Lorentz signature (+---), gamma anticommutation with the positive Clifford sign, the stated order of the vector curvature commutator, and zero torsion. The two backgrounds are spatially flat FLRW and the exterior of Schwarzschild. The explicit background operators set the internal gauge connection to zero. The general operator square retains the internal gauge curvature.

<!-- CLAIMS: C-002 -->
Commit 2c7a7b6 contains the background checks. L-D20 and L-D21 construct the vector connection from diagonal coframes, form its spin representation, and test the contracted connections on the two backgrounds. Wolfram uses the analytic backgrounds and Python uses independent rational points.

<!-- CLAIMS: C-003 -->
Commit 562b46e contains the square checks. L-D22 tests the Riemann contraction on projected basis tensors that obey the algebraic curvature symmetries. L-D23 uses two noncommuting compact generators to check the gauge-curvature sign and antisymmetric contraction. Both calculations ran in Python and in the kernel inside the local Wolfram app.

<!-- CLAIMS: C-004 -->
From the repository root, reproduce the runs on this Mac with the following commands.

<!-- CLAIMS: C-005 -->
```sh
python3 -B research/dark_spinor/code/python/dirac_backgrounds.py
python3 -B research/dark_spinor/code/python/dirac_square.py
cd research/dark_spinor/code/wolfram
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
for check in dirac_backgrounds dirac_square; do
  gtimeout -k 5 90 "$kernel" \
    -noprompt -run "Get[\"$PWD/$check.wl\"];Exit[]"
done
```

<!-- CLAIMS: C-006 -->
The programs check the spin terms and matrix factors under the chosen conventions. The covariant arguments supply the general formulas. The inputs keep the metric classical and prescribed, with no solved mode spectrum and no computed condensate source.
