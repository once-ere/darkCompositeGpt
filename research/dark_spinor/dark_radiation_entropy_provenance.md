# Provenance of the dark-radiation entropy benchmarks

<!-- CLAIMS: C-001 -->
The dark vector radiation conversion is DS-G37. This check adds separate dark and visible comoving entropy conservation and prescribes the early temperature and the early and late entropy counts for each benchmark. The late visible count uses the ideal neutrino-temperature ratio after electron–positron annihilation.

<!-- CLAIMS: C-002 -->
The installed Wolfram kernel solves both entropy equalities and evaluates each temperature and radiation contribution. Python builds the degree counts using rational arithmetic and independently evaluates the three benchmarks (DS-G54, DS-G55). The two implementations agree in all six tabulated values. The checked code and outputs were published at 2017d3e. The outputs begin with dark_radiation_entropy under research/dark_spinor/results.

<!-- CLAIMS: C-003 -->
From the repository root on the project Mac, run

<!-- CLAIMS: C-004 -->
    python3 -B research/dark_spinor/code/python/dark_radiation_entropy.py
    calc=research/dark_spinor/code/wolfram/dark_radiation_entropy.wl
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/$calc\"];Exit[]"
