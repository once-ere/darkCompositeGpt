(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/reduced_pairing.wl
   Compare stdout with results/reduced_pairing_wolfram.txt. *)
(* Static source Legendre transformation for the one-channel fixed shell.
   This calculation does not represent the full bilocal CJT functional. *)
(* Let x be the source in cutoff units. Differentiate the determinant
   contribution to obtain the stationary anomalous density f. *)
w[x_] := -(Sqrt[1+x^2]-1+x^2 ArcSinh[1/x]);
f[x_] := x ArcSinh[1/x];
omegaHS[x_] := w[x]+x^2/lambda;
omegaDensity[x_] := w[x]+2x f[x]-lambda f[x]^2;
(* Compare the source-field and Legendre-transformed density functionals.
   At the saddle they agree because the source equals coupling times
   density. *)
identity = FullSimplify[{D[w[x],x]+2f[x],
   omegaHS[x]-omegaDensity[x]-(x-lambda f[x])^2/lambda}, x>0&&lambda>0];
If[identity =!= {0,0}, Print["DS-B06 FAIL"]; Exit[1]];
lam0 = 5/(2 Pi^2)*(4 Pi/30)*Log[5];
x0 = Csch[1/lam0];
If[Abs[N[x0-lam0 f[x0]]]>10^-12,Print["DS-B06 FAIL"];Exit[1]];
Print["DS-B06 three static representations agree at the saddle: PASS"];
radialHessian = FullSimplify[D[omegaHS[x],{x,2}] /. lambda->1/ArcSinh[1/x],x>0];
inverseResponse = 2/(D[f[x],x] /. x->x0)-2 lam0;
If[FullSimplify[radialHessian-2/Sqrt[1+x^2],x>0] =!=0 || N[inverseResponse]<=0,
   Print["DS-B07 FAIL"];Exit[1]];
Print["DS-B07 positive radial curvature and projected response: PASS"];
Print[N[{x0,f[x0],omegaHS[x0]/.lambda->lam0,radialHessian/.x->x0,inverseResponse},14]];
