# Model foundation audit and build record

<!-- CLAIMS: PV-001 -->
**Prepared:** 10 December 2026. The six-page model foundation PDF has this SHA-256 digest:
```text
118ef0ef45ba53966486482b396d253759b80c476f4473ed76dfcc3d3df40bdc
```

## Inputs

<!-- CLAIMS: PV-002 -->
The audit reviewed the original research brief, the four-page project rules PDF, the M31 coordinate convention in Definition 7.1 of the supplied context, and the model foundation revision on GitHub main at b259cf1. The new computations use the compact adjoint model and the parity convention in which the dark Dirac field transforms by the time-like Dirac matrix under spatial inversion.

## Verified changes

<!-- CLAIMS: PV-003 -->
The adjoint generator sign now agrees with the covariant derivative in the main text. DS-G11 checks the sign of the commutator for every generator pair. DS-G07 checks the residual charges and broken vector mass matrix. The symbolic tree-level mass is distinguished from an evaluated physical mass.

<!-- CLAIMS: PV-004 -->
DS-G12 checks the neutral exchange matrix in the symmetric neutral two-particle subspace. The original diagonal singlet expectation value is still useful. The massive and massless exchange pieces act differently, so the expectation value alone gives no eigenchannel or bound-state solution.

<!-- CLAIMS: PV-005 -->
DS-G13 checks the free positive-energy reduction of the pseudoscalar pair operator. The two-component spin matrix is symmetric and linear in relative momentum. Its zero at zero momentum was checked independently in Python and Wolfram Language. The result selects a spin triplet with orbital angular momentum one and total angular momentum zero for this projection. The original identification with a constituent spin singlet was removed.

<!-- CLAIMS: PV-006 -->
DS-B01 agrees across all three implementations for the dimensionless constant-gap example. The revision records only the shared numbers from this one illustrative functional. Matching a microscopic zeugon kernel to the shell and solving the Cornwall–Jackiw–Tomboulis and Kohn–Sham equations remain open.

## Reproducing the checks

<!-- CLAIMS: PV-007 -->
Run these from the repository root. The Python source and output are tracked on main at c11b6bc. The Rust Cargo package and output are at 3646a3c. The Wolfram source and output are at 8e2fc55. The Rust program uses the standard library and a Cargo manifest, with separate build and run instructions in the package.

<!-- CLAIMS: PV-008 -->
```sh
cd research/dark_spinor
python3 code/python/model_checks.py
cd code/rust/dark_spinor_checks
cargo build --locked --release
cargo run --locked --release
```

<!-- CLAIMS: PV-009 -->
From the repository root, use the installed Wolfram kernel with this command. The saved Wolfram run includes the full output from the model checks.

<!-- CLAIMS: PV-010 -->
```sh
cd research/dark_spinor/code/wolfram
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt \
  -run "Get[\"$PWD/model_checks.wl\"];Exit[]"
```

## Build and independent review

<!-- CLAIMS: PV-011 -->
The document and CSV were reviewed independently together. The second review confirmed the constituent-spin correction, the exchange matrix scope, the separate status of the three pairing methods, and the distinction between symbolic and numerical mass. The document was then edited to clarify fermion parity, mark phase-mode couplings uncomputed, and limit the Kim entry to its bibliography.

<!-- CLAIMS: PV-012 -->
The claims gate passed for all 29 annotated blocks before each LaTeX pass. This verifies source and ledger correspondence at block level. It does not decide whether every assertion in a block has enough evidence. The final six-page PDF was rendered and checked visually. The residual noncompact gauge dynamics, vacuum binding, and cosmological predictions remain unresolved.
