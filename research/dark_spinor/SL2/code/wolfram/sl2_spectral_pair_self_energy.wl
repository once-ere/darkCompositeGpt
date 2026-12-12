(* DS-B99z. Adaptive pair integrals as independent checks of the
   amplitude and pseudoscalar mass and vector coefficients. *)
m2=1/4; a=1/20; b=1/50; c=1/100;
dens[ell_?NumericQ]:=Module[{beta,w,l,ds,dt,v,r},
 beta=Sqrt[1-Exp[-ell]]; w=beta-beta^3/3; l=ell+2 Log[1+beta];
 ds=(-2+beta l)/(8Pi^2); dt=(-16/9+2beta^2/3+w l)/(8Pi^2);
 r={b-a Exp[-ell]/(4m2)-beta^2 ds,b-ds,c-dt};
 v={beta^3,beta,w}/(8Pi);
 v/(Pi(r^2+v^2))
];
getDensity[l_?NumericQ,j_]:=dens[l][[j]];
mass=Table[NIntegrate[getDensity[l,j],{l,0,1,10,Infinity},
 WorkingPrecision->24,PrecisionGoal->13],{j,3}]+{0,1/b,1/c};
Print["Total spectral masses: ",N[mass,15]];
Print["Combined large-transfer slopes: ",N[{-(mass[[1]]+mass[[2]])/(32Pi^2),
 (mass[[1]]-mass[[2]]-3mass[[3]])/(16Pi^2)},15]];

(* The logarithm is bounded at any fixed transfer and falls with large
   mass. Integrate h=Sqrt[ell] over the cut through ell=40. *)
loop[s_,nu_,x_]:=Log[1+x(1-x)s/(x nu+(1-x)m2)];
kernel[s_,j_,power_,x_?NumericQ,h_?NumericQ]:=
  2h dens[h^2][[j]] x^power loop[s,4m2 Exp[h^2],x];
Do[
 pieces=Table[(NIntegrate[kernel[s,j,p,x,h],{x,0,1},{h,0,1,Sqrt[40]},
 WorkingPrecision->20,AccuracyGoal->9,PrecisionGoal->8]+
 If[j==2,NIntegrate[Evaluate[x^p Log[1+x s/m2]/b],{x,0,1},
 WorkingPrecision->24,PrecisionGoal->14],0])/(16Pi^2),{j,2},{p,{1,0}}];
 Print["s=",s," pair vector and mass corrections: ",N[pieces {{-1,1},{-1,-1}},13]],
 {s,{1,4,16}}
];
