# Provenance of the Toward Quantum Gravity research draft

<!-- CLAIMS: C-001 -->
This first assembled manuscript uses the author and affiliation placeholder specified in the supplied brief. The author confirmed inclusion of the 1984 paper “Identities satisfied by the generators of the Dirac algebra” for bibliography credit. The Clifford algebra identities used in the text are derived in the manuscript. [Nash, 1984](https://doi.org/10.1063/1.526141).

<!-- CLAIMS: C-002 -->
The compact-model foundation is at 9d61bac, the Lord supplement and its equation ledger are at 21d7a2c, and the revised master notation is at cf7edb1. The worked M31 examples are at adbaf2b and the fixed-number illustration at 49bc1ac. The Cartan construction is at 194a7c8, the neutral particle–antiparticle test at 7d19f21, and the static vacuum bounds at 6e673da.

<!-- CLAIMS: C-003 -->
The static separable bilocal pairing calculation is at 99b79bd. The phase-gradient note and retarded-kernel note are at 976de67 and f8d5100. The tested rotating scalar model is at 6a20a6e. The manuscript draws its displayed figures from the corresponding computed figure data. Renormalized stress matching, a microscopic paired spectrum and observational viability remain open.

<!-- CLAIMS: C-008 -->
The initial draft was published at 57913b2. This revision adds the residual anomaly analysis at 9c9702c, the physical Goldstone count at 5d74541, the Einstein–Cartan contact at b46eeff, and the Coulomb-enhanced Boltzmann benchmark at 83a7bc5. The compact and cosmological conclusions remain conditional on the displayed field content and thermal assumptions.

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
fe0ac090a0e06beff1d1bf3cd443d51e715b48dcb142f78049316c5acfc57c3b
~~~
