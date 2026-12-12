(* Independently integrate cross moments directly in q. *)
law=BetaDistribution[3/2,1/2];
p=CDF[law,1/2];
ee[f_]:= NIntegrate[PDF[law,q] f,{q,0,1/2},WorkingPrecision->28]/p;
y=(2 Sqrt[1-2 q]+1/Sqrt[1-2 q])/3;
vMean=(9 Pi/4) ee[Sqrt[1-q]];
aMean=3 Sqrt[Pi/2] ee[y];
cross=12 Mean[ChiDistribution[4]] ee[Sqrt[1-q] y];
cc=2048 (52-64 ee[q]/3);
vv=96 (1-ee[q])-vMean^2;
aa=3/(5 Pi p);
Print["E[volume*conductance] and covariance: ", N[{cross,cross-vMean aMean},14]];
Print["Positive-reference variances: ", N[{cc,vv,aa},14]];
(* Gaussian characteristic combination at the prescribed phase. *)
char[f_,g_,b_]:=Exp[-(cc ((f+1/64)^2-(1/64)^2)+
   vv ((g-1/64)^2-(1/64)^2)+aa b^2)/2];
Print["Constant probes: ",N[{char[0,0,1],char[3/1000,1/5,1]},14]];
