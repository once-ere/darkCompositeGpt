(* DS-G98s. Integrate each of the two cap densities with an exact
   primitive, then evaluate the Haar integral in the original cosine. *)
q=1+c^2; z=c u/Sqrt[q];
p1=ArcTanh[z]/(c Sqrt[q]);
p2=u/(2q (q-c^2 u^2))+p1/(2q);
check=FullSimplify[{D[p1,u]-1/(q-c^2 u^2),D[p2,u]-1/(q-c^2 u^2)^2},
 Assumptions -> c>1 && 0<u<1];
If[check=!={0,0},Exit[1]];
Print["Exact primitive residuals: ",check];

(* ArcSinh is the numerically stable endpoint value of the primitive.
   Check both analytic angular means directly at a narrow cap. *)
i1[c_]:=ArcSinh[c]/(c Sqrt[1+c^2]);
i2[c_]:=(1+i1[c])/(2(1+c^2));
a=NIntegrate[1/(1+100^2(1-u^2)),{u,0,99/100,9999/10000,1},
 WorkingPrecision->27,PrecisionGoal->16];
b=NIntegrate[1/(1+100^2(1-u^2))^2,{u,0,99/100,9999/10000,1},
 WorkingPrecision->27,PrecisionGoal->16];
Print["C=100 independent angular quadrature discrepancies: ",N[{a-i1[100],b-i2[100]},8]];
ans=NIntegrate[Sqrt[c^2-1] i1[c]^2,{c,1,2,10,Infinity},
 WorkingPrecision->28,PrecisionGoal->15];
Print["Independent radial mass: ",N[ans,16]];
Do[
 locked=NIntegrate[Sqrt[c^2-1] i2[c],{c,1,2,Exp[x]},
 WorkingPrecision->25,PrecisionGoal->13];
 Print["log_endpoint=",x," locked_pairing=",N[locked,16]],
 {x,{2,4,8,16}}
];
Print["Locked scaled density limit: ",
 Limit[c Sqrt[c^2-1] i2[c],c->Infinity]];
