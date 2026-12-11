(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_ground_capture.wl
   Compare stdout with results/zeugon_ground_capture_wolfram.txt. *)
(* DS-G88: direct high precision quadrature independent of the Rust Simpson grid. *)
alpha = 1/10;
x = 30000;
som[z_] := 2 Pi z/(1 - Exp[-2 Pi z]);
overlap[z_] := (512/3) (z^2/(1 + z^2))^2 Exp[-4 z ArcTan[1/z]];
(* Write the relative-speed distribution in its normalized Maxwell
   variable w. The Coulomb strength zeta changes inversely with w. *)
weight[w_] := 4 w^2 Exp[-w^2]/Sqrt[Pi];
zeta[w_] := alpha Sqrt[x]/(2 w);
direct = NIntegrate[weight[w] som[zeta[w]], {w, 0, Infinity}, WorkingPrecision -> 30];
(* Integrate the capture contribution with its bound-state and continuum
   overlap. Thermal suppression enters the inverse process separately. *)
capture = NIntegrate[weight[w] som[zeta[w]] overlap[zeta[w]]/
    (1 - Exp[-alpha^2 x/4 - w^2]), {w, 0, Infinity}, WorkingPrecision -> 30];
ionOverMass = Pi alpha^2 capture (1/((2 - alpha^2/4) 2 Pi x))^(3/2) *
    Exp[-alpha^2 x/4];
survival = (1/(1 + ionOverMass/((3/4) alpha^5)) +
    5/(1 + ionOverMass/((4/5) alpha^5)))/9;
ratio = (9/38) survival capture/direct;
cold = (6/38) (512/3) Exp[-4];
Print["DS-G88 capture_to_annihilation_at_x_30000=", N[ratio, 14],
      " cold_limit_ratio=", N[cold, 14], " ion_over_M=", N[ionOverMass, 8]];
If[Abs[ratio - 0.489243296489] > 3 10^-8, Exit[1]];
