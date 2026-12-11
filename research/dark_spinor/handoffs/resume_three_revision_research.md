# How to resume the dark-spinor project

## 1. Open the project and carry over the brief

<!-- CLAIMS: C-001 -->
When your weekly limit renews, open the existing darkCompositeGpt conversation if it is available. In a new project conversation, use the darkCompositeGpt working folder and provide the tracked research handoff and restart instructions from the research/dark_spinor/handoffs directory. The PDFs are reading copies. Ask the next assistant to read the Markdown files and the tracked project_brief_revisions.md before changing anything.

<!-- CLAIMS: C-002 -->
The local working folder is /Users/nsh/Developer/github/darkCompositeGpt. The handoff was based on GitHub main at b10b047a7d83c92166261a949d9c9f8eecad0ccf, plus its own later publication. The full source hash is given in the verification block below. Use the current main tip if newer work has been published. The local prompt.txt is ignored by Git and may be absent in a new checkout. The tracked brief contains the authoritative revision instructions. Recover the full background and manuscript instructions from the original pasted brief in this conversation or the original Mac’s local prompt.txt. Keep the field dark, with gravity and its own gauge interactions, and preserve the project’s exclusion of Standard Model matter, axions, and supersymmetry.

### Message to paste

<!-- CLAIMS: C-003 -->
    Resume darkCompositeGpt from the three-revision research handoff and
    restart instructions in research/dark_spinor/handoffs. Read both files,
    research/dark_spinor/project_brief_revisions.md and NEW HARD RULES.md.
    Continue all three numbered investigations independently. Treat the
    checked Revision 1 exclusion as the outcome under its original scope.
    Begin with the pending audited Revision 2 finite-momentum and Revision 3
    spatial-response writeups. Then continue the open calculations in the
    order given in the restart instructions. Use the local Wolfram apps, the
    prescribed IDA or CVODE solvers, and complete Cargo packages for Rust.
    Stop only the timed-out stage at 360 seconds, record its command and
    provenance plus a named handoff, and continue unaffected work.
    Push each completed object to GitHub main as soon as it is ready.
    Keep my approved 1984 Dirac algebra citation in the manuscript.

## 2. Verify the live checkpoint

<!-- CLAIMS: C-004 -->
For the existing working folder, open Terminal and run these read-only checks. The first hash printed by git ls-remote is the live GitHub main tip. Compare it to the handoff’s source checkpoint, allowing for the later handoff publication and any subsequent authorized changes.

<!-- CLAIMS: C-005 -->
    (
      cd "/Users/nsh/Developer/github/darkCompositeGpt" || exit 1
      repo=https://github.com/once-ere/darkCompositeGpt.git
      git ls-remote "$repo" refs/heads/main
      git status --short --branch --untracked-files=no | head -30
    )

<!-- CLAIMS: C-006 -->
The local checkout can have a different origin and unrelated working changes. Preserve them. Use a separate clone of the published tree to reproduce the saved checkpoint. This avoids running against uncommitted files or an unrelated branch. Start the following block in Terminal. It keeps the reference path in the current shell and leaves the project checkout alone.

<!-- CLAIMS: C-007 -->
    repo=https://github.com/once-ere/darkCompositeGpt.git
    source_commit=b10b047a7d83c92166261a949d9c9f8eecad0ccf
    reference_dir=$(mktemp -d /tmp/dark-main-reference.XXXXXX) &&
      git clone --quiet --branch main --single-branch "$repo" \
        "$reference_dir/checkout" &&
      git -C "$reference_dir/checkout" switch --detach "$source_commit" &&
      git -C "$reference_dir/checkout" rev-parse HEAD

<!-- CLAIMS: C-008 -->
The printed hash must equal the source commit. If setup fails, resolve it before the run. If the original working folder is missing, use a fresh clone of the named GitHub repository for future edits. Keep a local copy of context_M31.md and General relativity from gauge invariance.pdf where available. Verify the source scan with the checksum given below. Record any missing local input and continue independent stages. Its copyrighted PDF stays local.

<!-- CLAIMS: C-009 -->
    c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275

## 3. Reproduce the two open calculation records

<!-- CLAIMS: C-010 -->
Use the verified reference checkout from Step 2. The following stage uses a bounded shell, validates the source hash again, and compares both Rust runs byte-for-byte to their archived output. Both packages use the Rust standard library. The separate zeugon Boltzmann package has a pinned external Rust SolveIt dependency and may need cargo fetch before an offline build. The bounded shell requires GNU gtimeout as in the project’s archived commands.

<!-- CLAIMS: C-011 -->
    gtimeout -k 5 340 /bin/bash -s -- \
      "$reference_dir/checkout" "$source_commit" <<'BASH'
    set -eo pipefail
    cd "$1"
    test "$(git rev-parse HEAD)" = "$2"
    rust=research/dark_spinor/code/rust
    results=research/dark_spinor/results
    mixed="$rust/mixed_pair_imbalance/Cargo.toml"
    neutral="$rust/neutral_vacuum/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$mixed"
    cargo run --offline --locked --release --manifest-path "$mixed" \
      --bin finite_momentum | diff - "$results/mixed_pair_finite_momentum_rust.txt"
    cargo build --offline --locked --release --manifest-path "$neutral"
    cargo run --offline --locked --release --manifest-path "$neutral" \
      --bin neutral_gradient | diff - "$results/neutral_vacuum_gradient_rust.txt"
    BASH

<!-- CLAIMS: C-012 -->
Empty diff output means the archived texts match. The finite-momentum mismatch divided by the balanced gap is approximately 0.75443360. The zero-frequency spatial coefficient is approximately 0.03634311. The Python direct quadratures are independent checks with lower reported precision. Their logs end in _python.txt, and the Wolfram logs end in _wolfram.txt, beside the Rust logs under research/dark_spinor/results (DS-B31, DS-G64).

<!-- CLAIMS: C-013 -->
Use the same verified checkout for the installed Wolfram and Python cross-checks. The commands below put a shorter limit on each invocation. Run these as the next bounded stage and retain their output separately from the archive.

<!-- CLAIMS: C-014 -->
    gtimeout -k 5 340 /bin/bash -s -- \
      "$reference_dir/checkout" "$source_commit" <<'BASH'
    set -eo pipefail
    cd "$1"
    test "$(git rev-parse HEAD)" = "$2"
    code=research/dark_spinor/code
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    for stem in mixed_pair_finite_momentum neutral_vacuum_gradient; do
      gtimeout -k 5 55 python3 -B "$code/python/$stem.py"
      calc="$code/wolfram/$stem.wl"
      gtimeout -k 5 55 "$wl" -noprompt \
        -run "If[Check[Get[\"$PWD/$calc\"],\$Failed]===\$Failed,Exit[1],Exit[0]]"
    done
    BASH

## 4. Continue in these bounded stages

<!-- CLAIMS: C-015 -->
First, document and audit the Revision 2 finite-momentum instability. Use the already published angular equation check, archived output and sample CSV. At zero temperature and fixed mean chemical potential, take a linearized shell with half-mismatch $h$, Fermi speed $v_F$, total pair momentum $q$, and angular ratio $z=v_Fq/(2h)$. If $y$ is the cosine of the angle between relative and total momentum, expand the two species energies as shifted by plus and minus $h-v_F qy/2$. Derive the cutoff logarithm from the unblocked normal shell. The angular penalty is $\frac12\int_{-1}^1\log|1-zy|\,dy$. For $z>1$ its optimum solves $\log[(z+1)/(z-1)]=2z$. The published result is a linear normal-state onset, with no nonlinear phase selection established. Render the sampled CSV with a separate legend for the uniform thermodynamic crossing and the maximum instability. Report the approximations, check IDs, provenance and scope (DS-B30, DS-B31).

<!-- CLAIMS: C-016 -->
Second, document the Revision 3 spatial response and audit its routing. The loop three-momentum $\mathbf p$ is restricted by the cutoff, and each fermion leg uses $\mathbf p\pm\mathbf q/2$. The dimensionless static gradient and the derivative of the squared pole energy with respect to squared momentum are independently checked. Keep the positive-gradient result separate from any regulator-independent propagation claim. In particular, the quoted pole coefficient is a low-momentum derivative in a boost-breaking cutoff, so it is not a front velocity. Derive the finite-momentum trace and the static and on-shell derivatives from that same routing (DS-G64, DS-G65).

<!-- CLAIMS: C-017 -->
Third, compare nonlinear finite-momentum Revision 2 trial states against the homogeneous and normal grand potentials in the same ensemble. Use at least a single plane wave and a superposition of opposite wavevectors. Verify the zero-momentum limit and the linear normal-state onset, then test convergence in the retained momenta or harmonics. Report coexistence, gaps, or absence of a stable minimum only within the tested ansatz. Afterward test sensitivity to the normal-state screening choice and identify the remaining paired-state feedback.

<!-- CLAIMS: C-018 -->
Fourth, carry Revision 3 past the contact benchmark. Construct the finite-momentum neutral interaction with the massive and residual massless gauge modes treated separately. Check its compact-singlet and Dirac projections, regulator stability, and its neutral vacuum gap or eigenvalue criterion. Compare it to the already published zero-transfer contact result. Attribute a vacuum condensate to zeugon exchange only if the dynamics of the checked kernel supplies it. State any independent short-distance attraction as an assumption. Extend the three effective-action constructions and stress only to the extent supported by the calculation.

<!-- CLAIMS: C-019 -->
Fifth, revisit the unresolved cross-cutting work. Check dynamical selection and stability of the proposed noncompact gravity branch, obtain a matched and renormalized gravitational source, and test cosmology with physically justified reaction and thermal histories. Update the APS draft only after the revision results are organized and audited. Preserve author Patrick Lee Nash, Ph.D., the affiliation placeholder, and the approved 1984 Dirac algebra citation. The owner handles submission.

## 5. Run, audit, and publish each finished object

<!-- CLAIMS: C-020 -->
Follow the root hard rules. Every Rust calculation lives in a valid Cargo package with a manifest, build and run instructions and retained outputs. Use only the local Wolfram apps for Wolfram work. For numerical ODEs use IDA in Wolfram and the designated Rust SolveIt CVODE or IDA implementation when applicable. Use the project’s checked equations and notation rather than replacing signs or symbols by guesswork.

<!-- CLAIMS: C-021 -->
Prepare each scientific note as Markdown, LaTeX and PDF with the corresponding provenance and a claims CSV. Run the claims gate before building, use the independent E5 text-only reviewer, render and inspect the PDFs, and retain source and figure data. Apply the 360-second limit to a running agent or stage. If it expires, stop that process, record the exact command, why it matters, and a named handoff, notify the owner, and advance independent work.

<!-- CLAIMS: C-022 -->
Place verified artifacts under research/dark_spinor, then use the project publisher from the working root. The option --once runs one cycle. Preserve unrelated changes and verify GitHub main after publication.

<!-- CLAIMS: C-023 -->
    ./push_to_main.sh --once
    git ls-remote https://github.com/once-ere/darkCompositeGpt.git \
      refs/heads/main

<!-- CLAIMS: C-024 -->
Check the final commit message or the live remote tip, together with the specific artifacts. The scheduled publisher may publish the same verified items first; an unchanged project and a new remote tip can be a successful outcome. A successful upload does not by itself establish a completed scientific investigation.
