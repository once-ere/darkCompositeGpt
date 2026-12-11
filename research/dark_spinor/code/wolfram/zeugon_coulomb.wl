(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_coulomb.wl
   Compare stdout with results/zeugon_coulomb_wolfram.txt. *)
(* Average the attractive Coulomb factor over relative speeds w in a
   normalized Maxwell distribution. The tail integral introduces
   q=sqrt(x_f/x) for the epoch after the matching point. *)
a = Pi/2;
kernel[q_, w_] := 4 Exp[-w^2] w^2/Sqrt[Pi] (a/w)/(1 - Exp[-a/(q w)]);
average = NIntegrate[kernel[1, w], {w, 0, Infinity}, WorkingPrecision -> 25, AccuracyGoal -> 13];
tail = 2 NIntegrate[kernel[q, w], {q, 0, 1}, {w, 0, Infinity},
  WorkingPrecision -> 25, AccuracyGoal -> 12];
If[!(tail > average > 1), Exit[1]];
Print["DS-G38 thermal enhancement at x_f=", N[average, 15]];
Print["DS-G39 annihilation tail multiplier=", N[tail, 15]];
(* Find the mass from the prescribed initial equilibrium yield and integrated
   inverse-yield correction, converted to the target abundance. *)
conversion = (14456/5)/(1053672/10^11);
yeq = 6 (25/(2 Pi))^(3/2) Exp[-25] (1/2)^3/(2 Pi^2 (427/4)/45);
ell = Sqrt[Pi/45] Sqrt[427/4] (12209 10^15) 2 (19 Pi/900);
matching = conversion mass/(1/(2 yeq) + ell tail/(25 mass));
root = mass /. FindRoot[matching == 3/25, {mass, 17000}, WorkingPrecision -> 20];
Print["DS-G39 prescribed mass m_Z/TeV=", N[root/1000, 15]];
If[FullSimplify[Integrate[4 w^2 Exp[-w^2]/(Sqrt[Pi] w), {w, 0, Infinity}]] =!= 2/Sqrt[Pi], Exit[1]];
Print["DS-G40 dimensionless inverse-speed average is 2/Sqrt[Pi]"];
