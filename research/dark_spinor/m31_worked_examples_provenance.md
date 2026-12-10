# Provenance of the worked M31 examples

<!-- CLAIMS: C-001 -->
The supplied context_M31.md gives the cyclic octonion multiplication in Theorem 4.2, the smooth super-loop construction in Section 6, the Weyl coordinate in Definition 6.13, the Dirac block order in Definition 8.3, and the Grassmann pair selection rule in Theorem 9.8. The source notes identify the classical loop directions separately from the conjectured quantum field.

<!-- CLAIMS: C-002 -->
DS-G22, DS-G23 and DS-G24 at 3cbe069 check the basis multiplication and a Moufang identity, the eight independent real directions and sample Lorentz and internal rotations, and the explicit pair coefficient and spin-singlet condition. Python and Wolfram implement independent exact tables and matrix operations. L-S03 and L-S09 verify the Lorentz image and Weyl coordinate action at 4c020fe and f578029. DS-G11 and DS-G12 are the adjoint checks at 6662d00.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac. The archived output filenames begin with m31_worked_examples in research/dark_spinor/results.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/m31_worked_examples.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/m31_worked_examples.wl\"];Exit[]"
~~~
