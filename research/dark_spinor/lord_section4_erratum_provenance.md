# Provenance of Lord’s corrected conventions

<!-- CLAIMS: C-001 -->
The source is E. A. Lord, “General relativity from gauge invariance,” *Proceedings of the Cambridge Philosophical Society* 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The audit transcribed the relevant formulas from printed pp. 433–441. Source and project normalization are identified separately because the coefficient comparisons depend on the summation convention.

<!-- CLAIMS: C-002 -->
~~~text
SHA-256 of the supplied Lord scan
c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275
~~~

<!-- CLAIMS: C-003 -->
For $4\times4$ Dirac matrices $\gamma^a$ use signature $(+---)$ and the ordered bivector contraction with $\gamma^{ab}=[\gamma^a,\gamma^b]/2$. Here $a,b$ run from 0 through 3. L-D01 and L-D02 check the Clifford and trace normalization in Wolfram. The audit source is retained as lord_audit.wl. Python and Wolfram results for the frame-fixed covariance and bivector checks L-D06, L-D07, L-D10, L-D11 and L-D12 are retained in 4fa3c07. L-S01 in 4c020fe checks the Dirac lift of the determinant-one two-spinor action.

<!-- CLAIMS: C-004 -->
L-D14 and L-D15 in 879e382 are two varying-frame checks of the free labels in (4-37) and (4-38). L-D17, L-D18 and L-D19 in 77737a8 check the frame-fixed auxiliary shift and the derivative trace and lower-volume-slot signs. The auxiliary test uses the full ordered contraction and a nonzero local spin rate.

<!-- CLAIMS: C-005 -->
The companion Section 4 equation ledger at 3f65cfd records scoped evidence for all 52 tags. L-D44 and L-D45 in 759326d check the combined spin and derivative-frame transformation. L-D47 in 1a90167 checks the auxiliary law and trace shifts with a nonidentity constant frame rotation and a nonzero spin rate. L-D42 in 13ec884 checks the anticommutator in (4-24).

<!-- CLAIMS: C-006 -->
L-D29 and L-D30 in 7b446f1 verify the affine torsion and covector conventions. L-D31 and L-D32 in a449673 test the spin curvature in a metric-compatible torsionful connection and reproduce the factor of two from using a half on the full ordered sum. L-D35 and L-D36 in b77e59b test the operator Jacobi and the torsionful differential and algebraic Bianchi identities. The algebraic witness has nonzero cyclic curvature, so the overall sign can be checked.

<!-- CLAIMS: C-007 -->
L-D33 and L-D34 in 4254118 keep Lord’s profile fixed in the expansion $h=I+q b$, where $h$ is the frame, $q$ is Lord’s coupling and $b$ is the fixed profile. From the inverse frame $e=h^{-1}$ the metric is $g=e\eta e^{\mathsf T}$ with $\eta=\operatorname{diag}(1,-1,-1,-1)$. These tests compare direct differentiation with the half factors printed at (5-4) and (5-5), and check the mixed connection (5-7). The resulting corrections concern the weak-coupling path and do not derive the sourced field equations.

<!-- CLAIMS: C-008 -->
L-D52, L-D53, L-D54 and L-D55 in d93de51 audit (5-21) through (5-29) with exact contractions and first curvature jets. The reviewed source note is at 72d63f7. L-D56 in 853a993 checks the contracted Weyl commutator for (5-30) with exact second metric jets. Each implementation verifies that using the Weyl part from a different curvature can produce a nonzero contraction.

<!-- CLAIMS: C-009 -->
Use these commands from the repository root on the project Mac. Every program is local and each Wolfram call is bounded independently.

<!-- CLAIMS: C-010 -->
~~~sh
(
set -e
for name in lord_audit lord_frame_checks lord_auxiliary_checks \
  lord_affine_checks lord_spin_curvature lord_bianchi lord_weak_coupling \
  lord_sourced_curvature lord_weyl_current; do
  python3 -B "research/dark_spinor/code/python/$name.py"
done
cd research/dark_spinor/code/wolfram
for name in lord_audit lord_frame_checks lord_auxiliary_checks \
  lord_affine_checks lord_spin_curvature lord_bianchi lord_weak_coupling \
  lord_sourced_curvature lord_weyl_current; do
  gtimeout -k 5 70 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
    -noprompt -run "Get[\"$PWD/$name.wl\"];Exit[]"
done
)
~~~

<!-- CLAIMS: C-011 -->
The consolidated erratum records the checked normalization and sign decisions for later task instructions. An exact witness in a special frame applies within the scope stated for that witness. The remaining nonlinear Section 5 derivation and the quantum expectation of the project stress tensor are **NOT COMPUTED**.
