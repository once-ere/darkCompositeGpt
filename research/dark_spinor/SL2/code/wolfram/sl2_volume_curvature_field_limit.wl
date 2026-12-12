(* DS-G98u. Exact cumulants of the local volume and tilted white-noise
   characteristic function for trigonometric tests. *)
chi[j_,r_]:=2^(r/2) Gamma[(j+r)/2]/Gamma[j/2];
moment[r_]:=FullSimplify[Product[chi[j,r],{j,1,4}]];
mv=moment[1]; vv=moment[2]-mv^2; c3=moment[3]-3mv moment[2]+2mv^3;
If[{mv,vv,c3}=!={3,15,198},Exit[1]];
Print["Volume cumulants: ",{mv,vv,c3}];
Do[
 values=Table[1+Cos[2Pi j/n],{j,0,n-1}];
 Print["n=",n," volume variance and third cumulant: ",
 FullSimplify[{vv Total[values^2]/n,c3 Total[values^3]/n^3}]],
 {n,{4,8,16,32,64}}
];

(* Integrate smooth real probes exactly on the unit coordinate torus.
   Curvature and volume source variables have independent covariances. *)
a=1/64; b=1/2; vcurv=73728;
f=t(-a+Cos[2Pi x]/64);
g=t(b+Sin[2Pi y]/4);
logPhi=FullSimplify[-Integrate[vcurv f^2+vv g^2,{x,0,1},{y,0,1}]/2
 -vcurv a Integrate[f,{x,0,1}] + vv b Integrate[g,{y,0,1}]];
Print["Log characteristic polynomial: ",logPhi," at one: ",logPhi/.t->1];
Print["One-point mean coefficients of I: ",{vcurv a,-vv b}];
