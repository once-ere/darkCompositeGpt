(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/rotating_fluid.wl
   Compare stdout with results/rotating_fluid_wolfram.txt. *)
(* Canonical rotating branch in a homogeneous FLRW patch.
   r is the amplitude squared; m2 and lam are positive. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
conditions = r>0 && m2>0 && lam>0;
(* Let r be the amplitude squared. The rotating stationary field equation
   determines the angular frequency from the derivative of the potential. *)
pot = m2 r+lam r^2;
mu = Sqrt[D[pot,r]];
charge = 2 r mu;
rho = r mu^2+pot;
pressure = r mu^2-pot;
check["DS-B22", FullSimplify[rho==2 m2 r+3 lam r^2 &&
  pressure==lam r^2 && rho+pressure==mu charge &&
  D[rho,r]==mu D[charge,r],Assumptions->conditions],
  "rotating canonical source and enthalpy identity"];
w = FullSimplify[pressure/rho /. r->y m2/lam,Assumptions->y>0 && m2>0 && lam>0];
(* Differentiate pressure and density along the stationary rotating
   family. This derivative determines the adiabatic sound speed squared. *)
cs2 = FullSimplify[(D[pressure,r]/D[rho,r]) /. r->y m2/lam,
  Assumptions->y>0 && m2>0 && lam>0];
check["DS-B23", FullSimplify[rho+3 pressure>0,Assumptions->conditions] &&
  FullSimplify[0<w<1/3 && 0<cs2<1/3,Assumptions->y>0] &&
  Limit[{w,cs2},y->0]=={0,0} && Limit[{w,cs2},y->Infinity]=={1/3,1/3},
  "repulsive quartic branch has positive pressure and bounded sound speed"];
Print["At y=1: w=", N[w/.y->1], ", c_s^2=", N[cs2/.y->1]];
