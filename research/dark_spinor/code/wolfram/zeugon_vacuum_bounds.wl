(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_vacuum_bounds.wl
   Compare stdout with results/zeugon_vacuum_bounds_wolfram.txt. *)
(* Static Yukawa bound and independent symbolic radial Coulomb trial. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
(* Integrate the attractive Yukawa strength that bounds the number of
   bound levels in the massive-only radial channel. *)
strength=2 mu Sqrt[2] alp Integrate[Exp[-m r],{r,0,Infinity},Assumptions->m>0];
bench=strength /. {mu->5/2,alp->1/10,m->1};
check["DS-B26",bench===1/Sqrt[2] && bench<1,
  "massive-only vacuum bound 0.707106781187 < 1"];
(* The trial radial normalization and energy reduce to moments of powers
   of radius against an exponential weight. *)
moment[k_] := Gamma[k+1]/(2 b)^(k+1);
norm=moment[2 l+2];
rate=(l+1)^2 moment[2 l]-2 (l+1) b moment[2 l+1]+b^2 norm;
kin=(rate+l(l+1)moment[2 l])/(2 mu norm);
pot=-alp moment[2 l+1]/norm;
min=FullSimplify[(kin+pot) /. b->mu alp/(l+1),
  Assumptions->Element[l,Integers] && l>=0 && mu>0 && alp>0];
check["DS-B27",FullSimplify[min+mu alp^2/(2(l+1)^2),Assumptions->l>=0]===0 &&
  (min /. {l->0,mu->5/2,alp->1/10})===-1/80 &&
  (min /. {l->1,mu->5/2,alp->1/10})===-1/320,
  "full static Coulomb trial E/m_Z <= -0.012500000000 (S), -0.003125000000 (P)"];
