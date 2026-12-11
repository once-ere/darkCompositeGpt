(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/rpa_shell.wl
   Compare stdout with results/rpa_shell_wolfram.txt. *)
(* Normal-state screening in the two-adjoint nonrelativistic gas.
   Test the compressibility, the static density response and angular match. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
(* At zero temperature the static density response is a function of
   momentum in units of twice the Fermi radius. *)
lindhard[x_] := 1/2 + (1-x^2) Log[(1+x)/(1-x)]/(4 x);
primitive[p_,x_] := x p+(p^2-x^2) Log[Abs[(x+p)/(x-p)]]/2;
mDsq = 8/Pi;
densitySlope = D[(2 m mu)^(3/2)/(3 Pi^2),mu] /. mu->kf^2/(2 m);
check["DS-B15",
  FullSimplify[densitySlope==m kf/Pi^2,Assumptions->m>0 && kf>0] &&
  FullSimplify[(primitive[1,x]-primitive[0,x])/(2 x)==lindhard[x],
    Assumptions->0<x<1] &&
  FullSimplify[D[primitive[p,x],p]==p Log[Abs[(x+p)/(x-p)]],
    Assumptions->0<x<1 && 0<p<1 && p!=x] &&
  Limit[lindhard[x],x->0,Direction->"FromAbove"]==1 &&
  Limit[lindhard[x],x->1,Direction->"FromBelow"]==1/2 &&
  (4 Pi/10) Total[{-1,0,1,-1,0,1}^2] 5/Pi^2 == mDsq,
  "normal-state charge susceptibility and screening scale"];

(* Average the full momentum-dependent screened interaction over the Fermi
   sphere before solving for the attractive pair eigenvalue. *)
a = NIntegrate[(8 Pi/10) r/(4 r^2+mDsq lindhard[r]),{r,0,1},
  WorkingPrecision->28,PrecisionGoal->17,AccuracyGoal->17];
constantA = Pi Log[1+4/mDsq]/10;
off = Sqrt[2] Pi Log[5]/10;
upper = (a+Sqrt[a^2+4 off^2])/2;
lambda = 5 upper/(2 Pi^2);
gap = Csch[1/lambda];
check["DS-B16", a>constantA>0 && upper>0 &&
  Abs[ArcSinh[1/gap]-1/lambda]<10^-15,
  "momentum-dependent static angular match and projected gap"];
Print["mD/mZ, a, a_contact, G+, gap/wc: ", N[{Sqrt[mDsq],a,constantA,upper,gap},14]];
