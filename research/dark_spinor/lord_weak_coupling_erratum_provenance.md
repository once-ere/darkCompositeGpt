# Lord weak-coupling normalization provenance

<!-- CLAIMS: C-001 -->
The evidence for the printed formulas is the supplied local scan of E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. Equations (5-2)–(5-5) are on printed p. 438 and (5-6)–(5-7) on p. 439. The frame expansion (5-3) has unit coefficient for the fixed profile. The next line prints one half in the frame variation. This audit preserves the expansion as printed.

<!-- CLAIMS: C-002 -->
L-D11 in commit 4fa3c07 tests the Clifford normalization $\gamma^{ab}=[\gamma^a,\gamma^b]/2$ and the coefficient from the full ordered sum in the spin connection. Here $\gamma^a$ are $4\times4$ Dirac matrices and $a,b$ run from 0 through 3. L-D33 and L-D34 in commit 4254118 test the weak-coupling formulas. Use $q$ for Lord’s coupling, $h=I+q b$ for the frame with fixed profile matrix $b$, and $e=h^{-1}$. The metric is $e\eta e^{\mathsf T}$ with $\eta=\operatorname{diag}(1,-1,-1,-1)$. Python tests a diagonal frame with exact rational differences. Wolfram differentiates a nondiagonal frame symbolically and compares the corrected mixed connection with the printed factors in a varying frame. The first Wolfram run left sums of rational expressions uncombined in the equality check. Combining denominators before cancellation gave the recorded exact pass without changes to the tested identities.

<!-- CLAIMS: C-003 -->
Run from the project root. The checks use no integration.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/lord_weak_coupling.py
cd research/dark_spinor/code/wolfram
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/lord_weak_coupling.wl\"];Exit[]"
~~~

<!-- CLAIMS: C-005 -->
These checks constrain the normalizations used when taking the stipulated weak-coupling limit. The spin-two curvature identification and sourced nonlinear equations require subsequent checks.
