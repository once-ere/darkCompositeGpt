(* DS-B99o. Determine the roots using an analytic unweighted logarithm
   and independent adaptive integration of the vector-weighted one. *)
m2=1/4; amp=1/20; ph=1/50; vec=1/100;
pc[s_?NumericQ]:=2(Sqrt[1+4m2/s] ArcSinh[Sqrt[s/(4m2)]]-1)/(8 Pi^2);
vc[s_?NumericQ]:=NIntegrate[x(1-x) Log[1+s x(1-x)/m2],
  {x,0,1},WorkingPrecision->23,PrecisionGoal->13]/(2 Pi^2);
a[s_?NumericQ]:=amp/s+ph-(1+4m2/s)pc[s];
p[s_?NumericQ]:=ph-pc[s]; v[s_?NumericQ]:=vec-vc[s];
roots=Table[s/.FindRoot[f[s],{s,SetPrecision[6,24]},WorkingPrecision->23,
  PrecisionGoal->13],{f,{a,p,v}}];
Print["Independent Euclidean zeros: ",N[roots,16]];

(* Evaluate at a finite cutoff by adding the actual local counterterms
   to the unsubtracted saddle response, before doing any simplification. *)
Do[
 su=4; l2=l^2;
 jb[s_,pow_]:=NIntegrate[(x(1-x))^pow
   Log[(m2+x(1-x)s+l2)^2/((m2+x(1-x)s)(m2+x(1-x)s+2l2))],
   {x,0,1},WorkingPrecision->22,PrecisionGoal->14]/(16 Pi^2);
 k4=amp/(8m2)-jb[0,0];
 z=ph-2jb[0,0]; bare=vec-8jb[0,1];
 ans={(2(su+4m2)jb[su,0]+8m2 k4+z su)/su,
      2jb[su,0]+z,bare+8jb[su,1]};
 Print["Finite cutoff and matched inverse ratios: ",{l,N[ans,16]}],
 {l,{4,16,64}}];
Print["Cutoff-free at s=4: ",N[{a[4],p[4],v[4]},16]];
