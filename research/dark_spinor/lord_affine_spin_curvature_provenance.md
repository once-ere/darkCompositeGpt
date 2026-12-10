# Lord covector and spinor curvature provenance

<!-- CLAIMS: C-001 -->
Source examined was the supplied local scan of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The bivector definition is on printed p. 435 and Eqs. (4-43)–(4-48) are on printed p. 437. The source uses first-lower-index field slots. Equations (4-47) and (4-48) visibly print a factor one half multiplying the spin curvature contraction.

<!-- CLAIMS: C-002 -->
L-D29 and L-D30 are on main at 7b446f1. The first checks the torsion terms in metric compatibility. Python uses rational metric derivatives at a point and Wolfram checks a variable metric throughout a coordinate patch. The second differentiates a test covector twice with two lower slots on its first derivative. Both programs check nonzero contributions from curvature and torsion. The first run of each language had a faulty expected value for the chosen nonzero torsion component. The corrected values are minus one in Python and minus three minus the time coordinate in Wolfram. The metric and commutator equations were unchanged.

<!-- CLAIMS: C-003 -->
L-D10 tested the Dirac bivector commutator in 4fa3c07. L-D31 and L-D32 are on main at a449673. The tests use Minkowski signature $(+,-,-,-)$, four-component Dirac matrices, and a metric-compatible connection with affine coefficients linear in the coordinates. The programs compare the spin curvature built from $D_\mu=\partial_\mu-\mathcal A_\mu$ with the affine curvature built from $D_\mu v_\rho=\partial_\mu v_\rho-\Gamma_{\rho\mu}{}^\sigma v_\sigma$. Here $\mathcal A_\mu$ is the spin connection and $\Gamma_{\rho\mu}{}^\sigma$ is the affine connection with the field slot first. The variables $\mu,\rho,\sigma$ run from 0 through 3. With the ordinary bivector $\gamma^{\alpha\beta}=[\gamma^\alpha,\gamma^\beta]/2$ and lower-last curvature $R_{\mu\nu\alpha\beta}$, the tests give $\mathcal F_{\mu\nu}=\tfrac14R_{\mu\nu\alpha\beta}\gamma^{\alpha\beta}$ for the full ordered contraction. The two languages also check the rank-one spinor commutator including its nonzero torsion term.

<!-- CLAIMS: C-004 -->
Run from the repository root on the project Mac. The Python programs use the standard library and the repository’s exact matrix helpers.

<!-- CLAIMS: C-005 -->
~~~sh
cd research/dark_spinor/code/python
python3 -B lord_affine_checks.py
python3 -B lord_spin_curvature.py
cd ../wolfram
for source_file in lord_affine_checks lord_spin_curvature; do
  gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
    -noprompt -run "Get[\"$PWD/$source_file.wl\"];Exit[]"
done
~~~

<!-- CLAIMS: C-006 -->
The calculation tests the covector formula and spinor normalization in a commuting coordinate basis. The transformation law in a varying frame and the Bianchi identities are outside this calculation.
