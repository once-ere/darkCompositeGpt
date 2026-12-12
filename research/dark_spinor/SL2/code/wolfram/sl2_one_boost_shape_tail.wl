(* DS-G98m. Verify the boost-rotation composition and integrate the
   radial tail in the cosine variable using independent quadrature. *)
rmat={{0,1,0},{-1,0,0},{0,0,1}}; n={1,0,0};
cosh=cc; sinh=ss;
boost=ArrayFlatten[{{{{cc}},{ss n}},
 {Transpose[{ss n}],IdentityMatrix[3]+(cc-1)Outer[Times,n,n]}}];
lor=boost.ArrayFlatten[{{{{1}},{{0,0,0}}},{ConstantArray[0,{3,1}],rmat}}];
rot={lor[[3,4]]-lor[[4,3]],lor[[4,2]]-lor[[2,4]],lor[[2,3]]-lor[[3,2]]};
x=lor[[1,2;;4]]+lor[[2;;4,1]];
If[rot=!={0,0,1+cc}||x=!={ss,ss,0},Exit[1]];
b2={1,1/5,3/(10(1+cc))}; b3={1/5,1,-2/(5(1+cc))};
If[FullSimplify[Cross[b2,b3].x-2ss/(25(1+cc))]=!=0,Exit[2]];
Print["Rotation row, boost vector, bounded coframe contraction: ",{rot,x,2ss/(25(1+cc))}];
pref=Pi^3/(2 Sqrt[2]);
Print["Logarithmic coefficient: ",N[pref,16]];
Do[
 (* Analytically remove the log-scale interval by setting z=eps c.
    Partition around eps to preserve the near-threshold behavior. *)
 eps=Exp[-l];
 ans=NIntegrate[Exp[-z] Sqrt[z^2-eps^2]/((z+eps)^2+eps^2),
     {z,eps,2eps,Sqrt[eps],1,Infinity},WorkingPrecision->25,PrecisionGoal->12];
 Print["Negative log damping and scaled pairing: ",{l,N[pref ans/l,15]}],
 {l,{4,8,16,24,31}}];
