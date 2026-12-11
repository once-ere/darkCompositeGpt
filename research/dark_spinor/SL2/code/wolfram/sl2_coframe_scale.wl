(* DS-G97l. Integrate a common coframe scale for two timelike faces.
   Wolfram evaluates the Bessel functions directly at high precision. *)
gamma=7/10;
coframe=s IdentityMatrix[4];
(* Two inverse coframes multiply the volume determinant. This leaves
   the original face coefficient times s^2, and unit normals stay fixed. *)
If[FullSimplify[Det[coframe] Inverse[coframe][[1,1]]
 Inverse[coframe][[2,2]]-s^2,s>0]=!=0,Exit[1]];
(* The ratio limit is bounded using the derivative of z K_1(z).
   The alpha=5 constant is the integral after integration by parts
   and the substitution x=tan(theta). *)
If[FullSimplify[D[z BesselK[1,z],z]+z BesselK[0,z],z>0]=!=0,Exit[2]];
constant5=Integrate[-Log[Cos[theta]]/2,{theta,0,Pi/2}];
If[constant5=!=Pi Log[2]/4,Exit[3]];
face[eps_,coefficient_] := (BesselK[0,eps]-
 BesselK[0,Sqrt[eps^2+4 coefficient^2]])/(2 coefficient^2);
(* Use t=-log(s), with the interval split at gamma s^2=epsilon so
   the quadrature resolves the crossover toward small coframe factors. *)
partition[eps_,alpha_] := Module[{crossover=Log[gamma/eps]/2,upper},
 upper=Log[1/eps]/2+8;
 Exp[-5 eps] (alpha+1) NIntegrate[
   Exp[-(alpha+1)t] face[eps,gamma Exp[-2 t]]^2,{t,0,crossover,upper},
   WorkingPrecision->45,AccuracyGoal->16,PrecisionGoal->16]];
Print["DS-G97l conformal scaling, Bessel bound, and logarithmic integral checked"];
Print["epsilon,alpha,rescaled_partition,analytic_limit"];
Do[
 rescaling=Switch[a,5,e,7,Log[1/e]^-3,9,Log[1/e]^-2];
 limit=Switch[a,5,6 constant5/gamma^3,7,1/(3 gamma^4),9,5/(4 gamma^4)];
 row={e,a,rescaling partition[e,a],limit};
 Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]],
 {e,{1/10000,1/100000000,1/1000000000000}},{a,{5,7,9}}];
Exit[0];
