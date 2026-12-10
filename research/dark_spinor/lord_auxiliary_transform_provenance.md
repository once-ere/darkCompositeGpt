# Lord auxiliary-field audit provenance

<!-- CLAIMS: C-001 -->
The audit used the supplied local scan of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The auxiliary definition, derivative trace, and volume-form insertions are printed on p. 435. The frame-fixed change and auxiliary shift are on p. 436.

<!-- CLAIMS: C-002 -->
The two implementations and saved outputs are on main at 77737a8. L-D17 reconstructs the local spin rate from its auxiliary coefficients and tests the factor and sign of the printed frame-fixed shift. L-D18 checks cancellation of the two inhomogeneous matrix contributions for each of the six ordinary Clifford bivectors. L-D19 checks the sum of connection insertions on four antisymmetric slots for arbitrary connection entries, or equivalently on each single-entry matrix, and the sign of the lower-index rule.

<!-- CLAIMS: C-003 -->
To run the checks from the repository root, use these commands on the project Mac.

<!-- CLAIMS: C-004 -->
```sh
python3 -B research/dark_spinor/code/python/lord_auxiliary_checks.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 55 \
  /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/lord_auxiliary_checks.wl\"];Exit[]"
```

<!-- CLAIMS: C-005 -->
The exact frame-fixed witnesses are distinct from the printed scan evidence. The volume-form witness with nonzero trace distinguishes opposite signs algebraically even though both signs give zero in the metric-compatible case. A separate nonidentity Lorentz frame witness was outside this calculation.
