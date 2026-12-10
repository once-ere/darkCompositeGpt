# Dark-pair parity analysis provenance

<!-- CLAIMS: C-001 -->
The starting assumptions were the single-adjoint Dirac field of the model and the parity convention in which the field transforms by the time-like Dirac matrix under spatial inversion. The alternative construction assigns opposite intrinsic parities to two distinct adjoint fields. The equal masses used in the positive-energy projection are a declared simplifying assumption.

<!-- CLAIMS: C-002 -->
The extended model checks and their retained outputs are on main at 751439c. DS-G13 checks the positive-energy spin matrix for the original pair and its zero at zero momentum. DS-G14 checks the antisymmetric spin matrix for the pair using the chirality matrix and distinguishes same and opposite intrinsic parities. Python uses the rest point and all three independent momentum axes. Wolfram checks the symbolic three-component coefficient. DS-G04 and L-S07 supply the compact singlet and Weyl skew-form algebra.

<!-- CLAIMS: C-003 -->
Run the following commands from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
```sh
python3 -B research/dark_spinor/code/python/model_checks.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 60 \
  /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/model_checks.wl\"];Exit[]"
```

<!-- CLAIMS: C-005 -->
The calculation addresses constituent spin and intrinsic parity for projected states. It does not determine a full bound-state spectrum or a condensate.
