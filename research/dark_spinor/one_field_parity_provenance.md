# Provenance of the one-field spin and parity constraint

<!-- CLAIMS: C-001 -->
The earlier same-species, mixed-species, and neutral bilinear tests are DS-G13, DS-G14, DS-G25, and DS-G26. This check isolates the two-particle angular momentum argument from any particular gap or potential. Ordinary parity with $P^2=1$ on the elementary particle and rotations in the pair rest frame are assumed.

<!-- CLAIMS: C-002 -->
The Wolfram kernel builds the compact adjoint commutator system and solves the integer angular-momentum triangle constraint. Python builds the infinitesimal rotation matrices independently, row-reduces their commutator equations over rationals, and checks both intrinsic sign choices for the unique $J=S=0$ orbital value (DS-G52, DS-G53). The checked code and outputs were published at bf0647d. The archived outputs begin with one_field_parity in research/dark_spinor/results.

<!-- CLAIMS: C-003 -->
From the repository root on the project Mac, run

<!-- CLAIMS: C-004 -->
    python3 -B research/dark_spinor/code/python/one_field_parity.py
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/research/dark_spinor/code/wolfram/one_field_parity.wl\"];Exit[]"
