(* DS-B99q. Evaluate the pole residues and the cut integrals using
   the Feynman parameter on the Euclidean side and log mass on the cut. *)
m2=1/4; th=4m2; a=1/20; b=1/50; c=1/100;
weights={1/(8Pi^2),x(1-x)/(2Pi^2)};
loop[j_,s_?NumericQ]:=NIntegrate[Evaluate[weights[[j]] Log[1+x(1-x)s/m2]],
 {x,0,1},WorkingPrecision->28,PrecisionGoal->19];
deriv[j_,s_?NumericQ]:=NIntegrate[Evaluate[weights[[j]] x(1-x)/(m2+x(1-x)s)],
 {x,0,1},WorkingPrecision->28,PrecisionGoal->19];
ratios[s_?NumericQ]:=With[{d=loop[1,s],v=loop[2,s]},
 {a/s+b-(1+th/s)d,b-d,c-v}];
ratio[j_,s_?NumericQ]:=ratios[s][[j]];
poles=Table[s/.FindRoot[ratio[j,s],{s,SetPrecision[6,28]},
 WorkingPrecision->28,PrecisionGoal->17],{j,3}];
derivs[j_,s_?NumericQ]:={-a/s^2+th loop[1,s]/s^2-(1+th/s)deriv[1,s],
 -deriv[1,s],-deriv[2,s]}[[j]];
r=Table[1/(poles[[j]] derivs[j,poles[[j]]]),{j,3}];
z={0,1/b,1/c};

(* At nu=4m2 Exp[ell], combine the real logarithm and the phase
   jump without complex numerical integration on the full mass range. *)
cut[j_,ell_?NumericQ]:=Module[{beta,l,v,dr,vr,di,vi,re,im},
 beta=Sqrt[1-Exp[-ell]];
 l=ell+2 Log[1+beta]; v=beta-beta^3/3;
 dr=(-2+beta l)/(8Pi^2); vr=(-16/9+2beta^2/3+v l)/(8Pi^2);
 di=beta/(8Pi); vi=v/(8Pi);
 re={b-a Exp[-ell]/th-beta^2 dr,b-dr,c-vr}[[j]];
 im={beta^2 di,di,vi}[[j]];
 im/(Pi(re^2+im^2))
];
mass=Table[NIntegrate[cut[j,ell],{ell,0,1,10,Infinity},
 WorkingPrecision->28,PrecisionGoal->16],{j,3}];
Print["Euclidean poles: ",N[poles,15]," residues: ",N[r,15]];
Print["Continuum masses: ",N[mass,15]," sum rule residuals: ",N[z+r+mass,5]];
Do[
 ans=Table[z[[j]]/ss+NIntegrate[cut[j,ell] Exp[-ell]/(th+ss Exp[-ell]),
   {ell,0,1,10,Infinity},WorkingPrecision->28,PrecisionGoal->16],{j,3}];
 direct=1/(ss ratios[ss])-r/(ss-poles);
 Print["s=",ss," covariance=",N[ans,15]," agreement=",N[Max[Abs[direct-ans]],5]],
 {ss,{1,4,16}}
];

(* At nu=2 verify both analytic timelike logarithms independently by
   integrating the real logarithm across its two Feynman-parameter zeros. *)
nu=2; beta=Sqrt[1-th/nu]; ell=Log[nu/th]; ll=ell+2Log[1+beta];
low=(1-beta)/2; high=(1+beta)/2;
raw=Table[NIntegrate[Evaluate[weights[[j]] Log[Abs[1-x(1-x)nu/m2]]],
 {x,0,low,high,1},WorkingPrecision->32,PrecisionGoal->17],{j,2}];
exact={-2+beta ll,-16/9+2beta^2/3+(beta-beta^3/3)ll}/(8Pi^2);
Print["Timelike logarithms at nu=2: ",N[raw,15],
 " formula discrepancy=",N[Max[Abs[raw-exact]],5]];
