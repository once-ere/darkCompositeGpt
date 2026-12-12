(* DS-B99u. Integrate the transfer-only lift of the spectral Pauli
   coefficient and compare two cutoff profiles after momentum matching. *)
m2=1/4; c=1/100;
density[l_?NumericQ]:=Module[{b,w,r,i},
 b=Sqrt[1-Exp[-l]]; w=b-b^3/3;
 r=(-16/9+2 b^2/3+w(l+2 Log[1+b]))/(8Pi^2);
 i=w/(8Pi);
 i/(Pi((c-r)^2+i^2))
];
jj[0,e_?NumericQ]:=1/e;
jj[s_?NumericQ,e_?NumericQ]:=4 ArcSinh[Sqrt[s/(4e)]]/(Sqrt[s]Sqrt[s+4e]);
eta[h_,u_]:=m2+4m2 Exp[h^2](1-u)/u^2;
integrand[s_,u_?NumericQ,h_?NumericQ]:=
 2h density[h^2](1-u) jj[s,eta[h,u]];
derivativeIntegrand[u_?NumericQ,h_?NumericQ]:=
 -2h density[h^2](1-u)/(6eta[h,u]^2);
form[s_]:=m2/(4Pi^2) (jj[s,m2]/(2c)+
 NIntegrate[integrand[s,u,h],{u,0,1},{h,0,1,Sqrt[40]},
   WorkingPrecision->19,AccuracyGoal->10,PrecisionGoal->8]);
f0=form[0];
df0=m2/(4Pi^2) (-1/(12c m2^2)+
 NIntegrate[derivativeIntegrand[u,h],{u,0,1},{h,0,1,Sqrt[40]},
   WorkingPrecision->19,AccuracyGoal->10,PrecisionGoal->8]);
Print["On-shell form at zero and slope: ",N[{f0,df0},14]];
radial[d_,l_,hard_]:=Log[1+l^2/d]-hard l^2/(l^2+d);
partial[s_,f_,l_,hard_]:=-(f NIntegrate[radial[m2+x(1-x)s,l,hard],
 {x,0,1},WorkingPrecision->21,PrecisionGoal->15]-f0 radial[m2,l,hard]-
 s(df0 radial[m2,l,hard]+f0 (D[radial[d,l,hard],d]/.d->m2)/6))/(4Pi^2);
Do[
 fs=form[s];
 res=-(fs-f0-s df0)/(4Pi^2);
 compare=Table[(partial[s,fs,256,hard]-partial[s,fs,128,hard])/Log[4],{hard,{1,0}}];
 Print["s=",s," limit, sharp and smooth slopes: ",N[Prepend[compare,res],14]],
 {s,{1,4,16}}
];
