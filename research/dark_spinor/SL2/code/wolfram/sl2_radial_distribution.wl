(* DS-G98j. Pair the lapse and radius transform with Gaussian probes.
   Integrate one half-line analytically and the other adaptively. *)
Do[
 theta=c n;
 ans=n^3/2 NIntegrate[y^3 Exp[-(1+theta^2)y^2/2]
     (1-I Erfi[theta y/Sqrt[2]]),{y,0,12},
     WorkingPrecision->32,PrecisionGoal->16];
 exact=n^3 (1-I(3theta+theta^3)/2)/(1+theta^2)^2;
 If[Abs[ans-exact]>10^-10,Exit[1]];
 Print["Scale, cosmological coefficient, and pairing: ",{n,c,N[ans,18]}],
 {c,{0,1/4,1,-1}},{n,{1,2,4,8}}];
pow3=Limit[n^3/n^3,n->Infinity];
pow2=Limit[n^3(3c n+c^3 n^3)/(2(1+c^2 n^2)^2 n^2),n->Infinity,Assumptions->c!=0];
If[pow3=!=1||!TrueQ[FullSimplify[pow2==1/(2c),c!=0]],Exit[2]];
Print["Scaled coefficients: ",{pow3,-I pow2}];
