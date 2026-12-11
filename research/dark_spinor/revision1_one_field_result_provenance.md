# Provenance of the Revision 1 disposition

<!-- CLAIMS: C-001 -->
The owner separately numbered the original one-field condition as Revision 1 in the revised research brief at 5a91869. 

<!-- CLAIMS: C-005 -->
The scope used here is two positive-energy particles in an isotropic, parity-preserving system with one intrinsic parity and one compact adjoint.

<!-- CLAIMS: C-002 -->
The positive-energy Dirac contractions were checked in Python and Wolfram at 751439c and 0f30e45 (DS-G13 and DS-G14). The compact commutant and total-angular-momentum-zero constraint at constituent spin zero were checked by rational Python elimination and a local Wolfram integer solve at bf0647d, with interpretation at e230ea2 (DS-G52 and DS-G53).

<!-- CLAIMS: C-003 -->
From the repository root, run the following to reproduce the algebra checks.

<!-- CLAIMS: C-004 -->
    python3 -B research/dark_spinor/code/python/one_field_parity.py
    python3 -B research/dark_spinor/code/python/model_checks.py
    calc=research/dark_spinor/code/wolfram/one_field_parity.wl
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/$calc\"];Exit[]"
