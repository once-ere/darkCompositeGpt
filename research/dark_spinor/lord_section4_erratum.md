# Erratum and corrected conventions for Lord §4

**Project:** darkCompositeGpt  
**Date:** 10 December 2026  
**Purpose:** Record the independently checked errors and safe corrections needed before Lord's Section 4 is used in the dark-spinor task.

## 1. Scope and conventions

The source is E. A. Lord, “General relativity from gauge invariance,” *Proceedings of the Cambridge Philosophical Society* **69**, 423–442 (1971), Section 4, printed pages 433–438. The supplied PDF's SHA-256 was checked against the value in the project brief: `c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275`. The equations discussed below were read from the supplied scan; the relevant pages are 434–437.

This audit uses the active spinor convention shown in Lord's Eq. (4-30),

\[
\psi'=S\psi,\qquad S(x)\in\mathrm{SL}(2,\mathbb C),
\]

and Lord's generalized derivative from Eq. (4-13),

\[
D_a\psi=d_a\psi-\Gamma_a\psi.
\]

For the Dirac trace, the project uses four-component matrices satisfying
\(\{\gamma^a,\gamma^b\}=2\eta^{ab}\mathbf 1_4\), with
\(\eta=\operatorname{diag}(1,-1,-1,-1)\). Thus
\(\operatorname{tr}(\gamma^a\gamma_b)=4\delta^a{}_b\). Checks `L-D01` and `L-D02` verify these identities using exact Wolfram Language matrices.

The checks are limited to the claims explicitly listed in this report. Section 4 was visually read, but this report does **not** claim that all equations (4-1)–(4-51) have passed an independent program check.

## 2. Finding A: sign error in Eqs. (4-14) and (4-31)

Lord defines \(D_a=d_a-\Gamma_a\) in Eq. (4-13), while Eqs. (4-14) and (4-31) print the connection law

\[
\Gamma'_a=S\Gamma_aS^{-1}+S(d_aS^{-1}).
\tag{L4.14/31 as printed}
\]

Applying this printed rule to \(\psi'=S\psi\) gives

\begin{align}
D'_a\psi'
 &=d_a(S\psi)-\big(S\Gamma_aS^{-1}+S(d_aS^{-1})\big)S\psi\\
 &=S D_a\psi+2(d_aS)\psi,
\end{align}

because \(S(d_aS^{-1})S=-(d_aS)\). The last term is generally nonzero. Exact Wolfram check `L-D06` exhibits this residual for a nonconstant \(S(x)\); check `L-D07` verifies that the corrected law removes it.

For the active convention above, the covariant law is

\[
\boxed{\Gamma'_a=S\Gamma_aS^{-1}+(d_aS)S^{-1}
      =S\Gamma_aS^{-1}-S(d_aS^{-1}).}
\tag{C4.14/31}
\]

Substitution now gives \(D'_a\psi'=S D_a\psi\). This is the sign that must be used if the project's spinor transforms as in Lord's Eq. (4-30) and its derivative is kept in the form of Eq. (4-13). Do not combine Lord's printed sign with those two conventions.

## 3. Finding B: trace coefficient in Eq. (4-20)

Lord's Eq. (4-20) contains a term printed as

\[
\frac12\operatorname{tr}\!\left[(d_a\gamma_b)\gamma^e\right].
\tag{L4.20 as printed}
\]

With four-component Dirac matrices, this coefficient is twice the coefficient that extracts a Clifford-vector component. For the exact witness \(d_a\gamma_b=q\gamma^0\), \(q=3\), the printed factor returns \(6\), while the coefficient required by \(\operatorname{tr}(\gamma^0\gamma_0)=4\) is \(3\). Wolfram checks `L-D02` and `L-D05` record the normalization and the witness.

The unambiguous formula obtained directly from Lord's compatibility condition (4-19),

\[
d_a\gamma_b-[\Gamma_a,\gamma_b]-C_{ba}{}^e\gamma_e=0,
\]

is

\[
\boxed{C_{ba}{}^e=\frac14\operatorname{tr}\!\left[
  \big(d_a\gamma_b-[\Gamma_a,\gamma_b]\big)\gamma^e\right].}
\tag{C4.20}
\]

This follows by multiplying the compatibility condition by \(\gamma^e\), taking the trace, and using \(\operatorname{tr}(\gamma_f\gamma^e)=4\delta_f{}^e\). The full trace formula, rather than a memorized split into a term proportional to Lord's auxiliary field plus a derivative trace, is the safe correction. The reduction of the commutator term to Lord's printed \(g a_{ab}{}^e\) term must be re-derived after the normalization of \(\gamma^{bc}\) in Eq. (4-15) is fixed explicitly. That reduction is **NOT COMPUTED** in this audit.

## 4. Corrected connection used for the dark spinor

The spinor representation of Lord's local \(\mathrm{SL}(2,\mathbb C)\) is the local Lorentz spin representation. It is not the new internal dark gauge group. To avoid the sign conflict, this project writes the Lorentz connection as \(\Omega_\mu=-\Gamma_\mu\) and uses a plus-sign derivative:

\[
\nabla_\mu\Psi=(\partial_\mu+\Omega_\mu)\Psi,
\qquad
\Omega'_{\mu}=S\Omega_\mu S^{-1}-(\partial_\mu S)S^{-1}.
\]

For the independent internal group \(\mathrm{SU}(2)_d\), with Hermitian generators \(T_d^a\), gauge field \(A_\mu^a\), and coupling \(g_d\), define

\[
\mathscr D_\mu\Psi=
\left(\partial_\mu+\Omega_\mu-i g_d A_\mu^aT_d^a\right)\Psi.
\]

If \(\Psi'=S U\Psi\), where \(U(x)\in\mathrm{SU}(2)_d\) acts in the adjoint and commutes with the Lorentz action, then covariance requires

\[
\Omega'_{\mu}=S\Omega_\mu S^{-1}-(\partial_\mu S)S^{-1},
\qquad
A'_{\mu}=U A_\mu U^{-1}-\frac{i}{g_d}(\partial_\mu U)U^{-1}.
\]

The Lorentz and internal connections have different indices and different roles. In particular, Lord's \(a_{abc}\) and coupling \(g\) must never be reused as the dark gauge field \(A_\mu^a\) or dark coupling \(g_d\).

## 5. Symbol dictionary for this erratum

| Symbol | Meaning here | Lord/context location |
|---|---|---|
| \(x\), \(x^\mu\) | A point and its coordinates on M31, represented by a Hermitian bi-quaternion; \(\eta=(+---)\) | M31 context, Definition 7.1 |
| \(S(x)\) | Local \(2\times2\), determinant-one spin transformation | Lord (4-1), (4-30) |
| \(\psi\), \(\Psi_A\) | Spinor; \(\Psi_A\) is the new quantized dark field, with internal adjoint index \(A=1,2,3\) | Lord (4-13), project definition |
| \(d_a\) | Lord's directional derivative; becomes a frame derivative only after the relevant integrability conditions | Lord (4-6), (4-7), (4-39) |
| \(\Gamma_a\) | Lord-sign spinor connection in \(D_a=d_a-\Gamma_a\) | Lord (4-13) |
| \(\Omega_\mu\) | Project's spin connection in \(\nabla_\mu=\partial_\mu+\Omega_\mu\); set \(\Omega=-\Gamma\) when identifying conventions | Project convention in this report |
| \(C_{ba}{}^e\) | Connection on local vector/frame indices chosen so the gamma matrices are covariantly constant | Lord (4-17)–(4-20) |
| \(a_{abc}\), \(g\) | Lord's auxiliary field and its coupling; neither is a dark Yang–Mills field/coupling | Lord (4-15) |
| \(A_\mu^a\), \(g_d\) | New internal \(\mathrm{SU}(2)_d\) gauge field and coupling | Dark-spinor model |
| \(\gamma^a\), \(C\) | Four-component Dirac matrices and charge-conjugation matrix, \(C=i\gamma^2\gamma^0\) | M31/project convention; `L-D01`–`L-D04` |

The M31 context defines spacetime points, not a dark matter species. Its Lorentz-super-loop “spinor charges” have commuting coordinates; they are not the anticommuting operator field \(\hat\Psi_A\). No identification between them is assumed.

## 6. Permanent task-instruction correction

Add the following rules to the project instructions:

1. State the representation convention and derivative convention before checking a gauge-connection formula. With \(\psi'=S\psi\) and \(D=d-\Gamma\), use \(\Gamma'=S\Gamma S^{-1}+(dS)S^{-1}\). Lord's printed Eqs. (4-14)/(4-31) fail this covariance check under those conventions.
2. For a four-component Dirac trace, use \(\operatorname{tr}(\gamma^a\gamma_b)=4\delta^a{}_b\). Derive the coefficient connection from Eq. (4-19) as Eq. (C4.20) above. Re-derive any simplified auxiliary-field term using the explicit normalization of \(\gamma^{ab}\); do not copy Eq. (4-20) without checking it.
3. Keep an equation-by-equation status table for Lord (4-1)–(4-51). A visual reading is not a program check. Mark only the equations actually derived and tested as checked; state all other entries as not computed in prose.
4. Every new Rust calculation is a standalone Cargo package with a valid `Cargo.toml`, the standard `src/main.rs` or `src/bin/` layout, and explicit `cargo build` and `cargo run` instructions. Execute it through Cargo and retain the run output.

## 7. Claims ledger

| ID | Claim | Status | Evidence |
|---|---|---|---|
| L-C01 | Lord defines the generalized derivative with a minus connection term. | cited | Lord (1971), Eq. (4-13), p. 434 |
| L-C02 | Under the active transformation \(\psi'=S\psi\), the printed (4-14)/(4-31) law leaves a residual \(2(d_aS)\psi\). | computed | `L-D06` |
| L-C03 | The corrected connection law makes \(D_a\psi\) covariant under the stated convention. | computed | `L-D07` |
| L-C04 | The four-component trace normalization is \(\operatorname{tr}(\gamma^a\gamma_b)=4\delta^a{}_b\), and one-quarter of the trace extracts a vector coefficient. | computed | `L-D02`, `L-D09` |
| L-C05 | Lord's printed one-half trace returns twice the coefficient for the exact witness \(q=3\). | computed | `L-D05` |
| L-C06 | The general connection coefficient follows from (4-19) by multiplying by \(\gamma^e\), taking a trace, and dividing by four. | computed | `L-D02`, `L-D09`; algebraic derivation in Sec. 3 |
| L-A01 | The project identifies \(\Omega_\mu=-\Gamma_\mu\) when translating Lord's minus-sign derivative into a plus-sign spin-covariant derivative. | assumed | Explicit convention choice in Sec. 4 |
| L-A02 | The dark \(\mathrm{SU}(2)_d\) gauge connection is an independent internal connection commuting with the local Lorentz action. | assumed | Model definition in Sec. 4 |
| L-C07 | The chosen Dirac charge-conjugation matrix is antisymmetric and the pair is odd under parity. | computed | `L-D03`, `L-D04` |
| L-C08 | The Dirac pair bilinear is invariant under the tested z-boost representation of \(\mathrm{SL}(2,\mathbb C)\). | computed | `L-D08` |

## 8. Verification record and remaining work

The exact Wolfram source is `code/wolfram/lord_audit.wl`. It was executed with `/Applications/Wolfram.app/Contents/MacOS/WolframKernel`; the result is `results/lord_audit_wolfram.txt`. `L-D01`–`L-D08` pass their stated checks. `L-F01` and `L-F02` are intentionally reported as failures of Lord's printed formulas; the corrected forms are tested by `L-D05` and `L-D07` respectively.

An equation-by-equation derivation and independent program check of every other equation in Lord §4, a full audit of §5, and the reduction of the commutator term in Eq. (C4.20) to Lord's auxiliary-field notation remain **NOT COMPUTED**. Do not cite this erratum as evidence that those tasks are complete.

## References

1. E. A. Lord, “General relativity from gauge invariance,” *Proceedings of the Cambridge Philosophical Society* **69**, 423–438 (1971), especially Eqs. (4-13)–(4-20), (4-30)–(4-31), pp. 434–436. DOI: 10.1017/S0305004100046862.
2. Project M31 conventions, `context_M31.md`, Definition 7.1 and the four-component field conventions.
