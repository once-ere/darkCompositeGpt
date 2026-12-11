(* DS-G97j. Run from research/dark_spinor/SL2 using the installed Wolfram
   kernel per sl2_plaquette_law_provenance.md. Print comma-separated rows. *)
(* Cancel 1/gamma^2 between numerator and denominator of each probability.
   The order-zero Bessel difference integrates the weight over all rapidity. *)
norm[eps_,gamma_] := (BesselK[0,eps]-BesselK[0,Sqrt[eps^2+4 gamma^2]])/2;
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]& /@ row,","]];
(* Numerically integrate using t=sinh(r). Include one cutoff per phase
   interval of length Pi; NIntegrate then resolves the oscillations locally. *)
fixed[eps_,f_] := Module[{gamma=7/10,tmax,pts},
 tmax=N[Sinh[f Log[1/eps]],30];
 pts=Join[{0},Range[Floor[N[tmax gamma/Pi]]] Pi/gamma,{tmax}];
 NIntegrate[Exp[-eps Sqrt[1+t^2]] Sin[gamma t]^2/Sqrt[1+t^2],
 Evaluate[Prepend[pts,t]],WorkingPrecision->22,AccuracyGoal->10,
 PrecisionGoal->10]/norm[eps,gamma]];
Print["DS-G97j fixed (epsilon,rapidity fraction,CDF,uniform limit)"];
Do[csv[{eps,f,fixed[eps,f],f}],{eps,{1/100,1/10000}},{f,{1/4,1/2,3/4}}];
(* Fourier differentiation gives the exact limiting normalization:
   derivative in b of the integral is the Laplace transform of Sin[2 b y]. *)
check=FullSimplify[Integrate[Exp[-y] Sin[2 b y],{y,0,Infinity}]-
 D[Log[1+4 b^2]/4,b],b>0];
If[check=!=0,Exit[1]];
joint[eps_,ratio_,upper_] := NIntegrate[
 Exp[-Sqrt[eps^2+y^2]] Sin[ratio y]^2/Sqrt[eps^2+y^2],
 {y,0,upper},WorkingPrecision->32,AccuracyGoal->20,PrecisionGoal->20,MaxRecursion->20];
Print["DS-G97j joint (epsilon,b,y,CDF,limiting CDF)"];
Do[csv[{eps,b,y,joint[eps,b,y]/norm[eps,b eps],4 joint[0,b,y]/Log[1+4 b^2]}],
 {eps,{1/100,1/10000}},{b,{1/2,1,2}},{y,{1/10,1,3}}];
Exit[0];
