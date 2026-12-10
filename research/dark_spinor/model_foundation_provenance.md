# Model foundation audit and build record

<!-- CLAIMS: PV-001 -->
**Prepared:** 10 December 2026. The final 7-page model foundation PDF has this SHA-256 digest:
```text
100a326fa269977f99aae4aa3777d257af9a10a64b65864cc78a2c90324e56f9
```

## Inputs

<!-- CLAIMS: PV-002 -->
The first audit reviewed the original research brief, the four-page project rules PDF, the M31 coordinate convention in Definition 7.1 of the supplied context, and the model foundation revision on GitHub main at b259cf1. The new computations use the compact adjoint model and the parity convention in which the dark Dirac field transforms by the time-like Dirac matrix under spatial inversion.

## Verified changes

<!-- CLAIMS: PV-003 -->
The adjoint generator sign now agrees with the covariant derivative in the main text. DS-G11 checks the sign of the commutator for every generator pair. DS-G07 checks the residual charges and broken vector mass matrix. The symbolic tree-level mass is distinguished from an evaluated physical mass.

<!-- CLAIMS: PV-004 -->
DS-G12 checks the neutral exchange matrix in the symmetric neutral two-particle subspace. The original diagonal singlet expectation value is still useful. The massive and massless exchange pieces act differently, so the expectation value alone gives no eigenchannel or bound-state solution.

<!-- CLAIMS: PV-005 -->
DS-G13 checks the free positive-energy reduction of the pseudoscalar pair operator. The two-component spin matrix is symmetric and linear in relative momentum. Its zero at zero momentum was checked independently in Python and Wolfram Language. The result selects a spin triplet with orbital angular momentum one and total angular momentum zero for this projection. The original identification with a constituent spin singlet was removed.

<!-- CLAIMS: PV-006 -->
DS-B01 agrees across all three implementations for the dimensionless constant-gap example. The revision records only the shared numbers from this one illustrative functional. The later update includes restricted static shell matching and records the remaining microscopic functional calculations.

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
The first revision and its CSV were reviewed independently together. Its second review confirmed the constituent-spin correction, the exchange matrix scope, the separate status of the three pairing methods, and the distinction between symbolic and numerical mass. The document was then edited to clarify fermion parity, mark phase-mode couplings uncomputed, and limit the Kim entry to its bibliography.

<!-- CLAIMS: PV-012 -->
The earlier claims gate passed for all 29 annotated blocks before each LaTeX pass. This verifies source and ledger correspondence at block level. It does not decide whether every assertion in a block has enough evidence. The earlier six-page PDF was rendered and checked visually.

## Later verified results included in the foundation

<!-- CLAIMS: PV-013 -->
The stabilizer calculation L-S01, L-S04, and L-S07 is on main at 4c020fe. The spin-parity candidate uses two equal-mass dark Dirac fields of opposite intrinsic parity and the matrix contraction with the fourth-dimensional chirality matrix. DS-G14 is on main at 751439c. The positive-definite kinetic obstruction and trace example are DS-G15 and DS-G16 on main at ab5bf83.

<!-- CLAIMS: PV-014 -->
The matched massive exchange shell is checked by DS-B04 and DS-B05 at 58a053e. DS-B06 and DS-B07 at 1ce6c62 check the shared restricted static pairing functional. DS-B11 and DS-B12 at 60244f3 check the homogeneous real-frequency result. DS-B13 at 0056f60 and DS-B15 and DS-B16 at e3d9249 check the screened eigenchannel and normal-state screening. The phase-speed result DS-B19 and its spatial-coefficient check DS-B18 are at 2d0dc36.

<!-- CLAIMS: PV-015 -->
The curvature and source update uses L-D20 and L-D21 at 2c7a7b6, L-D22 and L-D23 at 562b46e, L-D24, L-D25 and L-D26 at c084b85, and L-D27 and L-D28 at ec304e6. The convention is metric signature $(+---)$ and positive stress variation with respect to the inverse metric. The scalar source is a canonical example. Matching it to the microscopic dark sector across cosmological backgrounds remains outside the calculation.

<!-- CLAIMS: PV-016 -->
The refreshed foundation was checked against the same ledger gate and reviewed independently with the ledger and this record. The document describes the compact model, restricted paired candidate, and exact background checks, and records the unfinished dynamics separately.

<!-- CLAIMS: PV-017 -->
The earlier refresh reached the 360-second limit and was handed off at 8d81b38. Its final review and publication preparation resumed after separate completed stages. The latest update integrates the shell 2PI result at 99b79bd, the reviewed Lord supplement at 21d7a2c, the residual kinetic classification at 50c986b, the constrained Cartan branch at 194a7c8, and the neutral particle–antiparticle test at 7d19f21. The PDF digest above comes from the final typeset foundation file.
