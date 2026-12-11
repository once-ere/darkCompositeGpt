(* From dark_spinor/SL2 under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/sl2_single_plaquette.wl
   Compare stdout with results/sl2_single_plaquette_wolfram.txt. *)
(* DS-G97h: calculate the Lorentz matrix entry and both angular averages. *)
(* Choose a unit boost direction n and an exact spatial rotation. Compare the
   time-to-first-space entry of L-L^-1 with its boost-polar formula. *)
n={3/5,4/5,0};
rotation={{0,-1,0},{1,0,0},{0,0,1}};
boost[r_] := ArrayFlatten[{{{{Cosh[r]}},{Sinh[r] n}},
 {Transpose[{Sinh[r] n}],IdentityMatrix[3]+(Cosh[r]-1)Outer[Times,n,n]}}];
rot4=ArrayFlatten[{{{{1}},{{0,0,0}}},{ConstantArray[0,{3,1}],rotation}}];
forward=boost[r].rot4;
backward=Transpose[rot4].boost[-r];
ward=FullSimplify[(forward-backward)[[1,2]]-
 Sinh[r] n.({1,0,0}+rotation.{1,0,0}),r>=0];
(* For uniform rotation the length u of the sum of the rotated and original
   basis vector has density u/2 on [0,2]. The spherical boost-direction
   average is Sin[z u]/(z u). *)
angular=Integrate[(u/2) Sin[z u]/(z u),{u,0,2},Assumptions->z>0];
If[ward=!=0 || FullSimplify[angular-(1-Cos[2z])/(2z^2),z>0]=!=0,Exit[1]];
(* Use the Fourier integral for K_0 to compute the damping integral and
   independently integrate its angular-averaged form with t=Sinh[r]. *)
value[eps_,c_] := (BesselK[0,eps]-BesselK[0,Sqrt[eps^2+4c^2]])/(2c^2);
direct=NIntegrate[(1-Cos[2(7/10)t]) Exp[-Sqrt[1+t^2]/2]/
 (2(7/10)^2 Sqrt[1+t^2]),{t,0,10,35,Infinity},WorkingPrecision->30,
 AccuracyGoal->19,PrecisionGoal->19];
If[Abs[direct-value[1/2,7/10]]>10^-18,Exit[2]];
(* At fixed nonzero action coefficient remove the leading logarithm. In the
   joint limit scale by epsilon^2 and compare with the expression at fixed
   coefficient-to-damping ratio. *)
constant=(Log[2]-EulerGamma-BesselK[0,7/5])/(2(7/10)^2);
ratios=Table[{b, N[e^2 value[e,b e],15],N[Log[1+4b^2]/(4b^2),15]},
 {b,{1/2,1,2}}]/.e->1/10000;
ratios=N[ratios,14];
Print["DS-G97h Lorentz_entry_residual=",ward," angular=",angular,
 " direct=",N[direct,14]," fixed_finite_part=",N[constant,14],
 " joint_samples=",ratios];
Exit[0];
