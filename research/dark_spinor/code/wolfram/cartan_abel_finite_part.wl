(* DS-G99w and DS-G99x. From research/dark_spinor run the next two lines in Terminal.
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/cartan_abel_finite_part.wl
   Compare standard output with results/cartan_abel_finite_part_wolfram.txt. *)
(* Check a Gaussian test function against the exact positive-ray Bessel formula. *)
ClearAll["Global`*"];
(* Alpha is the positive mixed coefficient and beta sets the width of the
   test Gaussian. The full even-line integral evaluates to an exponential
   times the order-zero modified Bessel function. *)
alpha=7/10; beta=13/10;
bess[d_] := Exp[2beta d^2/alpha^2] BesselK[0,2beta d^2/alpha^2]/alpha;
finite[d_]:=bess[d]-2 Log[1/d]/alpha;
exact=(2Log[alpha]-Log[beta]-EulerGamma)/alpha;
d=1/1000;
(* Use high-precision direct quadrature over both rays as a check
   independent of the Bessel evaluation. The finite value subtracts the
   coefficient of the damping logarithm. *)
direct=NIntegrate[Exp[-beta s^2]/Sqrt[4 d^2+alpha^2 s^2],{s,-Infinity,0,Infinity},
 WorkingPrecision->30,AccuracyGoal->19,PrecisionGoal->19];
integralError=Abs[direct-bess[d]];
Print["DS-G99w closed_limit=",N[exact,14]," independent_direct_error=",N[integralError,6],
 " epsilon_3e_minus_5=",N[finite[3/100000],14]];
(* Changing the matching radius cancels between its counterterm and finite integral. *)
matching=D[2 Log[alpha rr]/alpha,rr]-2/(alpha rr);
Print["DS-G99w matching_radius_derivative=",FullSimplify[matching]];
If[integralError>10^-15||Abs[finite[3/100000]-exact]>5 10^-6||FullSimplify[matching]=!=0,Exit[1]];
Exit[0];
