# Provenance of the transverse coupling comparison

<!-- CLAIMS: C-001 -->
DS-B99i was derived and executed on 11 December 2026. It uses the parabolic joint projection of DS-B99g and the uniform inverse bounds of DS-B99h. The gauge-covariant probe map, its strength and its spatial scale are specified model inputs (DS-B99g, DS-B99h, DS-B99i).

<!-- CLAIMS: C-002 -->
Rust reuses the same polarization and gap solver for both choices. The original replay remains the default. Wolfram uses the Rust polarization at six transfers as input to a direct Gaussian matrix inversion and also verifies the shell integral independently. The replay instructions include both choices and the figure build (DS-B99i).
