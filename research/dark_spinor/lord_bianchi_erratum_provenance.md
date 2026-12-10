# Lord Bianchi identities provenance

<!-- CLAIMS: C-001 -->
The supplied scan is E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The affine connection, torsion, and covector curvature in Eqs. (4-43)–(4-46) are on printed p. 437. The paper prints the Jacobi and Bianchi equations (4-49)–(4-51) on p. 438. The cyclic parentheses in those equations denote cyclic operations. The check uses unnormalized cyclic sums on both sides, so an averaging factor would cancel.

<!-- CLAIMS: C-002 -->
L-D30 in 7b446f1 verified the covector curvature in (4-46). L-D35 and L-D36 in b77e59b checked the Bianchi identities with nonzero torsion. Use $\Gamma_{\rho\mu}{}^\sigma$ with the field label $\rho$ first, $T_{\mu\nu}{}^\sigma=\Gamma_{\mu\nu}{}^\sigma-\Gamma_{\nu\mu}{}^\sigma$, and $R_{\mu\nu\rho}{}^\sigma$ equal to the matrix commutator coefficient of $\partial_\mu+A_\mu$ and $\partial_\nu+A_\nu$, where $A_\mu$ has entries $-\Gamma_{\rho\mu}{}^\sigma$. All repeated slot labels range over four coordinates. L-D35 checks the cancellation in the operator Jacobi and the sign in the differential identity. L-D36 distinguishes the algebraic identity from the overall sign printed in (4-51).

<!-- CLAIMS: C-003 -->
For L-D35 and L-D36, the retained Python calculation uses a reproducible integer connection and derivative array at a point. Wolfram uses a separate position-dependent polynomial connection. The latter also tests the nested operator commutator on a nonconstant covector. Both final outputs are retained at b77e59b.

<!-- CLAIMS: C-004 -->
Run from the repository root on the project Mac.

<!-- CLAIMS: C-005 -->
~~~sh
python3 -B research/dark_spinor/code/python/lord_bianchi.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 70 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/lord_bianchi.wl\"];Exit[]"
~~~
