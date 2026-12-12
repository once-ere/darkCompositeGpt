(* DS-B99r. Independent adaptive integration of the spectral Pauli
   coefficient. Keep the vector spectral mass and the on-shell kernel
   in separate functions to expose the massless and continuum pieces. *)
m2=1/4; threshold=4m2; c=1/100;
mass[ell_?NumericQ]:=Module[{b,l,w,re,im},
 b=Sqrt[1-Exp[-ell]]; l=ell+2Log[1+b]; w=b-b^3/3;
 re=(-16/9+2b^2/3+w l)/(8Pi^2); im=w/(8Pi);
 im/(Pi((c-re)^2+im^2))
];
average[0,eta_?NumericQ]:=1/eta;
average[s_?NumericQ,eta_?NumericQ]:=
  4 ArcSinh[Sqrt[s/(4 eta)]]/(Sqrt[s] Sqrt[s+4 eta]);
pure[s_]:=m2 average[s,m2]/(8Pi^2 c);
kernel[s_,u_?NumericQ,h_?NumericQ]:=
  2 h mass[h^2] (1-u) average[s,m2+threshold Exp[h^2](1-u)/u^2];

(* Replace ell by h^2 to resolve the square-root threshold. The
   omitted ell>40 portion is bounded by a constant times Exp[-40].
   This follows from multiplying the kernel by nu and bounding it
   by m^2 u^2 before the prefactor. *)
Do[
 cont=m2/(4Pi^2) NIntegrate[kernel[s,u,h],{u,0,1},{h,0,1,Sqrt[40]},
   WorkingPrecision->20,AccuracyGoal->10,PrecisionGoal->9,MaxRecursion->14];
 Print["s=",s," pole, continuum, total: ",N[{pure[s],cont,pure[s]+cont},14]],
 {s,{0,1,4,16}}
];
