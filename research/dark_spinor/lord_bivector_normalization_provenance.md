# Lord bivector audit: provenance and reproduction

<!-- CLAIMS: LB-001 -->
The source is E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The local scan has the SHA-256 digest below. It matches the digest specified in the project brief.

<!-- CLAIMS: LB-002 -->
```text
c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275
```

<!-- CLAIMS: LB-003 -->
The audit read the definitions and equations on printed pages 434–436, including the definition preceding Eq. (4-15) and the compatibility equation (4-19). The input scan remains local.

<!-- CLAIMS: LB-004 -->
Wolfram and Python both check the Clifford commutator (L-D10), the auxiliary coefficient and inverse trace (L-D11), and a local rotation witness for the derivative trace (L-D12). Python and Wolfram also check the sign of the spinor covariance residual (L-D06 and L-D07). The Python covariance witness includes a nonzero original connection. The correction gives a zero matrix of residual coefficients.

<!-- CLAIMS: LB-005 -->
The Python and Wolfram checks were run on 10 December 2026. The Python source and output are committed on main at 4fa3c07. The retained Wolfram output at 6662d00 on main includes L-D10, L-D11, and L-D12. Each program can be run locally from the repository root.

<!-- CLAIMS: LB-006 -->
```sh
python3 -B research/dark_spinor/code/python/lord_audit.py
cd research/dark_spinor/code/wolfram
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt \
  -run "Get[\"$PWD/lord_audit.wl\"];Exit[]"
```

<!-- CLAIMS: LB-007 -->
The witnesses distinguish the full repeated-index convention from the often used restricted sum. The supplement derives the results for the former, as written in Lord's repeated-index formulas. It records the tested sign and normalization without treating coverage of those checks as completion of the full Section 4 audit.
