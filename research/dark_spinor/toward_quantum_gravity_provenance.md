# Provenance of the Toward Quantum Gravity research draft

<!-- CLAIMS: C-001 -->
This first assembled manuscript uses the author and affiliation placeholder specified in the supplied brief. The author confirmed inclusion of the 1984 paper “Identities satisfied by the generators of the Dirac algebra” for bibliography credit. The Clifford algebra identities used in the text are derived in the manuscript. [Nash, 1984](https://doi.org/10.1063/1.526141).

<!-- CLAIMS: C-002 -->
The compact-model foundation is at 9d61bac, the Lord supplement and its equation ledger are at 21d7a2c, and the revised master notation is at cf7edb1. The worked M31 examples are at adbaf2b and the fixed-number illustration at 49bc1ac. The Cartan construction is at 194a7c8, the neutral particle–antiparticle test at 7d19f21, and the static vacuum bounds at 6e673da.

<!-- CLAIMS: C-003 -->
The static separable bilocal pairing calculation is at 99b79bd. The phase-gradient note and retarded-kernel note are at 976de67 and f8d5100. The tested rotating scalar model is at 6a20a6e. The manuscript draws its displayed figures from the corresponding computed figure data. Predictive microscopic stress matching across regulators, a microscopic paired spectrum and observational viability remain open.

<!-- CLAIMS: C-008 -->
The initial draft was published at 57913b2. This revision adds the residual anomaly analysis at 9c9702c, the physical Goldstone count at 5d74541, the Einstein–Cartan contact at b46eeff, and the Coulomb-enhanced Boltzmann benchmark at 83a7bc5. The compact and cosmological conclusions remain conditional on the displayed field content and thermal assumptions.

<!-- CLAIMS: C-009 -->
This revision incorporates the three numbered scopes from 5a91869 into the research draft. The updated abstract is supported by manuscript ledger entries PRD-012, PRD-048, PRD-049, PRD-050 and PRD-051. The added results use the one-field parity record at 62d96b9, the finite-momentum record at 1d6511e, the plane-wave note at 85b4c13, and the standing-wave and static exchange notes at 01988c4. The neutral contact saddle and response use 82f8ef1 and 2c1d2e4, with massive matching at 26d96ee and the common truncation at 2bc6d5d (DS-G53, DS-B31, DS-B32, DS-B35, DS-B37, DS-G56, DS-G58, DS-G61, DS-G63).

<!-- CLAIMS: C-020 -->
The charge definition uses the adjoint Higgs vacuum, the Hermitian generator convention and the residual charge spectrum established in the compact-model foundation at 9d61bac (DS-G07, DS-G11). The elementary ladder channels and threshold are checked in the prior decay calculation (DS-G29, DS-G30), the neutral two-vector annihilation in the threshold calculation (DS-G31, DS-G32), and the long-range Coulomb sign in the vacuum exchange and enhancement calculations (DS-G12, DS-G38). The residual fermion weights are also listed in the anomaly calculation (DS-G46). The fundamental weight comparison is the embedded subgroup $U=\exp(i\theta\sigma_3/2)$ with $\sigma_3=\operatorname{diag}(1,-1)$. In the convention that measures charge in fundamental units, the adjoint ladder has twice the fundamental weight. [Tong, monopole lectures, §2.1, p. 42](https://www.damtp.cam.ac.uk/user/tong/tasi/tasi.pdf#page=43).

<!-- CLAIMS: C-021 -->
Independent Python and installed Wolfram Language checks are archived at 9aff72a. DS-G72 tests the Higgs mass directions, the charged phases and the sign of the local connection shift. DS-G73 tests the fundamental and adjoint periods. DS-G74 checks the coupling normalization and sign products in the Coulomb coefficient. DS-G75 checks charge addition, the mass bilinear and the elementary threshold. The compact-model foundation inventories a dark sector without a visible portal (DS-G10). The charge definition assumes that the global fermion-number phase acts on the Dirac fields alone. The project calls this residual gauged subgroup $\mathrm U(1)_{\rm custodial}$. The notation $q_d$ refers to its weight (DS-G72, DS-G73, DS-G74, DS-G75).

<!-- CLAIMS: C-022 -->
~~~sh
rs=research/dark_spinor
python3 -B "$rs/code/python/zeugon_charge.py"
src="$PWD/$rs/code/wolfram/zeugon_charge.wl"
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
gtimeout -k 5 50 "$kernel" -noprompt -run "Get[\"$src\"];Exit[]"
~~~

<!-- CLAIMS: C-023 -->
The ultraviolet, finite-density, curved-space and cosmological results use distinct benchmark assumptions. The compact gauge flow is at 160174e. The tuned common-Yukawa extension is at f6ab985 and its neutral split Fermi sea at 6de1b6f. The static feedback gap is at 7486a59, its linear response is at 5a246e8, and the curved contact-model source with its conservation check at 67cf752. The kinetic population, energy moment and capture calculations are at fd89377, f2c55cd and 8e51bc3 (DS-G76, DS-G77, DS-G78, DS-G79, DS-G80, DS-G81, DS-G82, DS-G83, DS-G84, DS-G85, DS-G86, DS-G87, DS-G88, DS-B44, DS-B45, DS-B46, DS-B47, DS-B48, DS-B49).

<!-- CLAIMS: C-024 -->
The auxiliary Cartan action and nonlinear branches are studied at 9a776cb, 644079a, 205f89e and a3f4ee4. The residual dark-charge tensor and common-number phase calculations are distinct and were checked at a7962ba and 5bad329. The neutral thermal onset and homogeneous growth use prescribed backgrounds, friction and seeds, with independent Wolfram IDA integrations at dbb1a7c and a3f4ee4 (DS-G89, DS-G90, DS-G91, DS-G92, DS-G93, DS-G94, DS-G95, DS-G96, DS-B50, DS-B51, DS-B52, DS-B53).

<!-- CLAIMS: C-025 -->
The torsion-free Cartan selection and the auxiliary Gaussian are tested at 5475b7d, and the real Euclidean quartic obstruction is documented at ec549ef. The causal projected gap, screening and vertex solution and its retarded continuation are at 75b82b9 and 16f8550. The conditional absolute massive-population bound is independently reproduced at 28ece35 using the proper-time pole and two-dark-photon matching at ec549ef. The gravitating vacuum density and the particle yield are distinct quantities (DS-G97, DS-G98, DS-G99a, DS-G99b, DS-G99c, DS-B54, DS-B55, DS-B56, DS-B57).

<!-- CLAIMS: C-026 -->
The quadratic Cartan measure and reduced graviton residue were checked at 864a5b7. The compact temporal-exchange Dyson and differentiated vertex tests are at d3afc6c, with cutoff variation at a3a268d and massless Coulomb mode projection at ddfac10. The finite vacuum matching condition and scale partition are at 8189061. The geometry used there is an input; the numerical regression preserves the matched density through the cancellation (DS-G99d, DS-G99e, DS-G99f, DS-G99g, DS-G99h, DS-B58, DS-B59, DS-B60, DS-B61, DS-B62).

<!-- CLAIMS: C-027 -->
The reduced metric ultraviolet flow uses a two-coupling Einstein–Hilbert truncation. Rust and local Wolfram use 725490f and 668d1cc, with the reviewed text at 78d631f. The local flat spin-two pole and scalar-curvature checks are evaluated independently at 8143e38 and documented at 752567e. The two tests concern distinct assumptions about the reduced metric sector. Neither constructs a full noncompact quantum action (DS-G99i, DS-G99j, DS-G99l, DS-G99m).

<!-- CLAIMS: C-028 -->
The nonperiodic Matsubara calculation uses analytic reference frequency sums, finite-window remainders and the interior temporal Ward insertion. The Rust source and exact Wolfram insertion are at 8143e38 and 7736079. The independent continuum contact calculation and its conserving two-component pairing vertex are at 78b04b4 and 3f3c154, with both response reports at d190b6d. The former keeps a spatial lattice. The latter removes the spatial contact regulator by scattering-length matching (DS-B63, DS-B64, DS-B65, DS-B66).

<!-- CLAIMS: C-029 -->
The dynamical spatial-regulator comparison matches the low-momentum free mass and Yukawa parameters at fixed physical box length. Its empty-state exchange term is subtracted at fixed renormalized band chemical potential. At main commit 62f8a1e the local Wolfram calculation evaluates the low-momentum limits of the free dispersion and the massive exchange kernel, the spherical-cutoff vacuum integral, and the finite cubic-lattice vacuum shifts. Rust compares the raw and matched finite grids and checks the interior temporal Ward insertion at 20ffb8a (DS-B67, DS-B68).

<!-- CLAIMS: C-030 -->
The nonlinear Cartan kinetic rank was computed in eb7e6ab and independently at 58c09d2, which also checked the symplectic pullback. The explicit Bianchi I volume-clock measure and anisotropy cutoff removal are at 1748f89. The gauge-lifted finite cell, tree gauge and classical spacing tests are at d06ce73. The exact fixed-coframe grading-form Abel factor is at 9c1edce. These calculations distinguish a finite integration density, a conditional damping limit and an actual unitary evolution in a reduced homogeneous sector (DS-G99n, DS-G99o, DS-G99p, DS-G99q, DS-G99r, DS-G99s).

<!-- CLAIMS: C-031 -->
The contact transverse response uses e89ff52 and 58c09d2. The finite-range Yukawa pairing saddle and its Wilson-path insertion use 9c2275a and 88ad363. The uniform and finite-transfer screening at the finite-range saddle use 2f1cf6f and 87e0be2, with independent finite-transfer validation at 40d5adf. The contact and finite-range calculations have different equilibrium assumptions. Both use a probe coupled to total fermion number for the displayed transverse response (DS-B69, DS-B70, DS-B71, DS-B72, DS-B73, DS-B74).

<!-- CLAIMS: C-032 -->
The coupled Cartan spacing and finite-damping work uses 29092e8, 1ada2b6, fb96138 and a2a5d17. The all-component marginal and its logarithmic divergence at a diagonal example where the matrix coupling the integrated vectors has rank two use 34afbef and 2b7a5ca. The finite-part calculations for one or two vanishing singular values use 48a9ad2 and 656a106, with the derivation at f8d8a18. The damping-removal step fixes a positive coframe and action factor. The independent-cell test then varies the cell spacing. Stable Cargo and the installed Wolfram kernel reproduce the archived local checks (DS-G99t, DS-G99u, DS-G99v, DS-G99w, DS-G99x).

<!-- CLAIMS: C-033 -->
The dynamical transverse closure uses f690a50, b98053c, 34afbef and 48a9ad2. The archived $N=32$ pairing profile, where $N$ counts positive interacting frequencies, was generated by the Rust solver on 11 December 2026 at approximately 05:06 Pacific in a Codex session using GPT-6.2 Sol. The installed Wolfram kernel independently evaluated the residual of all the projected equations, with a successful check recorded by 05:11 Pacific and archived at approximately 05:12 Pacific (DS-B75, DS-B76).

<!-- CLAIMS: C-004 -->
The draft uses APS PRD REVTeX 4.2. The claim ledger checks both embedded Markdown environments, the body and appendices, by extracting them into a single audit input. The LaTeX formatting treats the abstract, figure captions and references as front and back matter. The Markdown edition displays citation hyperlinks in place of the TeX citation tokens.

<!-- CLAIMS: C-005 -->
~~~sh
(
set -e
cd research/dark_spinor
artifact_dir=$(mktemp -d)
python3 -B - "$artifact_dir" <<'PYTHON'
from pathlib import Path
import re
import sys
tex = Path("toward_quantum_gravity.tex").read_text()
mark = "markdown"
start = chr(92) + "begin{" + mark + "}"
stop = chr(92) + "end{" + mark + "}"
bodies = re.findall(re.escape(start) + r"\n(.*?)\n" + re.escape(stop), tex, re.S)
assert len(bodies) == 2
out = Path(sys.argv[1]) / "claims-input.tex"
out.write_text(start + "\n" + "\n\n".join(bodies) + "\n" + stop + "\n")
PYTHON
python3 -B code/python/claims_gate.py --tex "$artifact_dir/claims-input.tex" \
  --ledger toward_quantum_gravity_claims.csv
for pass_number in 1 2 3; do
  gtimeout -k 5 45 pdflatex -interaction=nonstopmode -halt-on-error -shell-escape \
    -output-directory="$artifact_dir" toward_quantum_gravity.tex
done
printf '%s\n' "$artifact_dir/toward_quantum_gravity.pdf"
)
~~~

<!-- CLAIMS: C-006 -->
The reviewed manuscript PDF's SHA-256 is recorded below.

<!-- CLAIMS: C-007 -->
~~~text
7e6d554517eea472f55050c879c03585d9b575371ee3960a29b71ecdea2c129b
~~~
