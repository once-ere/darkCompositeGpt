(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/pair_spatial.wl
   Compare stdout with results/pair_spatial_wolfram.txt. *)
(* Linearized symmetric shell: delta = v_F q cos(theta)/2.
   Check diagonal weights, small transfer and integral primitives. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
(* Shift the two dispersions by opposite amounts before constructing the
   negative- and positive-band projectors. *)
eMinus = Sqrt[(xi-delta)^2+d^2];
ePlus = Sqrt[(xi+delta)^2+d^2];
e = Sqrt[xi^2+d^2];
pMinus = (IdentityMatrix[2] - {{xi-delta,-d},{-d,-xi+delta}}/eMinus)/2;
pPlus = (IdentityMatrix[2] + {{xi+delta,-d},{-d,-xi-delta}}/ePlus)/2;
tauR = {{0,1},{1,0}};
tauI = {{0,-I},{I,0}};
(* Contract the amplitude and phase insertions separately, then expand in
   the momentum shift before the angular and radial averages. *)
rad = FullSimplify[2 Tr[pMinus.tauR.pPlus.tauR]/(eMinus+ePlus),
  Assumptions->d>0 && Element[{xi,delta},Reals]];
phase = FullSimplify[2 Tr[pMinus.tauI.pPlus.tauI]/(eMinus+ePlus),
  Assumptions->d>0 && Element[{xi,delta},Reals]];
cross = Tr[pMinus.tauR.pPlus.tauI];
check["DS-B17", FullSimplify[
  (D[rad,{delta,2}]/2 /. delta->0) == -5 d^2 xi^2/(2 e^7) &&
  (D[phase,{delta,2}]/2 /. delta->0) == -3 d^2/(2 e^5) &&
  cross+(cross /. xi->-xi)==0,
  Assumptions->d>0 && Element[{xi,delta},Reals]],
  "spatial expansion and odd mixed Nambu weight"];

rPrimitive=(v^3/3-v^5/5)/d^2 /. v->xi/e;
iPrimitive=(v-v^3/3)/d^2 /. v->xi/e;
cR=(5 s^3/3-s^5)/12;
cI=(s-s^3/3)/4;
check["DS-B18", FullSimplify[D[rPrimitive,xi]==d^2 xi^2/e^7 &&
  D[iPrimitive,xi]==d^2/e^5 && cR>0 && cI>0,
  Assumptions->d>0 && 0<s<1 && Element[xi,Reals]],
  "scaled radial and phase spatial gradient coefficients"];
cRatio=(1-s^2/3)/2;
check["DS-B19", FullSimplify[cRatio==cI/(s/2) && (cRatio /. s->1)==1/3,
  Assumptions->0<s<1], "projected phase speed and weak-shell ratio"];
lambda = 5/(2 Pi^2) (4 Pi/30) Log[5];
sBench=1/Sqrt[1+Csch[1/lambda]^2];
Print["Scaled radial, phase, c_phase: ",N[{cR,cI,Sqrt[cRatio]/5}/.s->sBench,13]];
