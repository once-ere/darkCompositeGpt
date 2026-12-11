(* DS-G98c. Independently check the compact-time Fourier covariance
   and the zero-mode conditional volume interaction. *)
period=64;
cov[t_] := N[(1+2 Sum[Cos[2 Pi n t/period]/(1+(2 Pi n/period)^2)^6,{n,1,3000}])/period,18];
vals=cov /@ {1,2,3};
norm=vals[[3]]-vals[[2]]^2/vals[[1]];
If[!TrueQ[norm<0],Exit[1]];
Print["Compact-time covariances: ",vals,"; reflected norm: ",norm];
do[l_] := Module[{w,z,m},
  w[u_] := Exp[-period u^2/2-l period Exp[4 u]];
  z=NIntegrate[w[u],{u,-Infinity,Infinity},WorkingPrecision->25];
  m=NIntegrate[u w[u],{u,-Infinity,Infinity},WorkingPrecision->25];
  Print[N[{l,z Sqrt[period/(2 Pi)],m/z},14]]];
Scan[do,{0,1/1000,1/100}];
