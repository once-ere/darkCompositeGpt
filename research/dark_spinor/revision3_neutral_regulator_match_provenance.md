# Provenance of the Revision 3 contact regulator match

<!-- CLAIMS: C-001 -->
The reference sharp spatial model is the neutral contact saddle at 82f8ef1. The proper-time constant-field potential was calculated at 1b2cc56 and its note at 6eb608d. For this match, the pseudoscalar source has the same normalization in both models. The common source position and curvature set the two bare parameters of the proper-time model, its cutoff and contact coupling. The symmetric-background subtraction is applied separately and both changes in potential are expressed in spatial-cutoff units (DS-G56, DS-G57, DS-G68, DS-G69, DS-G70, DS-G71).

<!-- CLAIMS: C-002 -->
The three independent programs and transcripts were published at e0b150d. Rust bisects the analytic spatial saddle and the proper-time curvature condition using quadrature. Python verifies the spatial stationary condition and curvature by direct radial integration and evaluates the proper-time integrals from the exponential-integral series. The installed Wolfram kernel independently solves the matching conditions and evaluates the two vacuum potentials. All three agree on the cutoff ratio and the energy difference to the precision quoted in the note (DS-G70, DS-G71).

<!-- CLAIMS: C-003 -->
From the repository root, run the following commands. The results folder holds all three reports with the prefix neutral_regulator_match.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_vacuum/Cargo.toml"
    cargo build --offline --locked --release --manifest-path "$manifest" --bins
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_regulator_match
    python3 -B "$rs/code/python/neutral_regulator_match.py"
    src="$PWD/$rs/code/wolfram/neutral_regulator_match.wl"
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    gtimeout -k 5 45 "$wl" -noprompt -run "Get[\"$src\"];Exit[]"
