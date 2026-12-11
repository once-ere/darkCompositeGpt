(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/screened_shell.wl
   Compare stdout with results/screened_shell_wolfram.txt. *)
(* Check the two-channel static Born kernel and selected eigenmode.
   Screening regulates only the residual Abelian propagator in this example. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
clearConditions = a>0 && b>0;
(* Diagonalize the positive-attraction sign convention for the two-channel
   matrix. The determinant is negative when the off-diagonal exchange is
   nonzero. *)
upper = (a+Sqrt[a^2+4 b^2])/2;
lower = (a-Sqrt[a^2+4 b^2])/2;
mat = {{a,b},{b,0}};
eigen = {upper,b};
integrand = (4 Pi alpha)/(2 (mass^2+2 momentum^2(1-u)));
antiderivative = -(Pi alpha/momentum^2) Log[mass^2+2 momentum^2(1-u)];
(* Compare the gauge singlet direction with the screened eigenmode. The
   eigenmode weight gives its charged-component probability. *)
singlet = {Sqrt[2/3],1/Sqrt[3]};
projected = singlet.{{0,b},{b,0}}.singlet;
check["DS-B13",
  FullSimplify[mat.eigen == upper eigen && upper>0>lower && Det[mat]==upper lower &&
    projected == 2 Sqrt[2] b/3, Assumptions->clearConditions] &&
  FullSimplify[D[antiderivative,u]==integrand,Assumptions->mass>0 && momentum>0],
  "screened static exchange has one attractive and one repulsive eigenchannel"];

density = 5/(2 Pi^2);
off = Sqrt[2] Pi Log[5]/10;
diag[mass_] := Pi Log[1+4/mass^2]/10;
strength[mass_] := upper /. {a->diag[mass],b->off};
nFraction[mass_] := off^2/(strength[mass]^2+off^2);
check["DS-B14",
  TrueQ[N[strength[1/8] - strength[1/2]]>0] &&
  TrueQ[N[strength[1/2] - strength[2]]>0] &&
  TrueQ[N[nFraction[1/8] - nFraction[1/2]]<0] &&
  TrueQ[N[nFraction[1/2] - nFraction[2]]<0] &&
  TrueQ[N[Csch[1/(density strength[1/2])]]>0],
  "conditional largest-channel gap and screening sensitivity"];
values = {strength[1/2], (lower /. {a->diag[1/2],b->off}), 1-nFraction[1/2],
  density strength[1/2], Csch[1/(density strength[1/2])]};
Print["G+, G-, weight_P, lambda+, gap/wc: ", N[values,15]];
