(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/pair_spectrum.wl
   Compare stdout with results/pair_spectrum_wolfram.txt. *)
(* Exact kernel reduction with a symmetric, zero-temperature shell.
   u=real frequency divided by 2d. s=omega_c/Sqrt[omega_c^2+d^2]. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
(* Use the same gap equation subtraction in the amplitude and phase
   spectral kernels. The scaled frequency u is the frequency divided by
   twice the gap. *)
ampIntegrand = 1/e - 4 e (xi/e)^2/(4 e^2 - (2 d u)^2);
phaseIntegrand = 1/e - 4 e/(4 e^2 - (2 d u)^2);
root = Sqrt[1-u^2];
(* After substituting v=xi/E, the radial primitive is an arctangent below
   the pair threshold. Separate the amplitude and phase prefactors before
   taking the threshold limit. *)
primitive = ArcTan[u v/root]/(u root);
amp = 2 root ArcTan[s u/root]/u;
phase = -2 u ArcTan[s u/root]/root;
check["DS-B11", FullSimplify[
  (ampIntegrand /. xi->Sqrt[e^2-d^2]) == (4 d^2-(2 d u)^2)/(e (4 e^2-(2 d u)^2)) &&
  phaseIntegrand == -(2 d u)^2/(e (4 e^2-(2 d u)^2)) &&
  D[primitive,v] == 1/(1-u^2+u^2 v^2) && amp>0 && phase<0,
  Assumptions->(0<u<1 && 0<s<1 && e>d>0 && Element[v,Reals])],
  "closed real-frequency radial and phase kernel signs"];
check["DS-B12", FullSimplify[
  Limit[amp,u->0,Direction->"FromAbove"] == 2 s &&
  Limit[phase,u->0,Direction->"FromAbove"] == 0 &&
  Limit[amp/root,u->1,Direction->"FromBelow",Assumptions->0<s<1] == Pi &&
  Limit[phase root,u->1,Direction->"FromBelow",Assumptions->0<s<1] == -Pi,
  Assumptions->0<s<1], "static phase zero and square-root threshold coefficients"];
lambda = 5/(2 Pi^2) (4 Pi/30) Log[5];
gap = Csch[1/lambda];
Print["Normalized single quasiparticle threshold d/wc=", N[gap, 13], "; 2d/wc=", N[2 gap, 13]];
