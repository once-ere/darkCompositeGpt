(* Independent direct four-log evaluation of the two-lapse example. *)
cut = 10;
counts = CoefficientList[Expand[(1+2 Sum[t^(j^2),{j,1,cut}])^3],t];
radial = Select[Range[0,Length[counts]-1],counts[[# + 1]]>0&];
q = N[2 Pi, 26];
mass = N[Table[49/100+25 j/4,{j,0,3}],26];
coeffs = {1,-3,3,-1};
nmode[l_] := Flatten[Table[{q^2 (n^2/l^2+r),2 counts[[r+1]]},
 {n,-cut,cut},{r,radial}],1];
one = nmode[1];
two = nmode[2];
det[x_?NumericQ,table_] := Total[(#[[2]] (coeffs.Log[mass+x+#[[1]]]))& /@ table];
detr[x_?NumericQ,table_] := Total[(#[[2]] (coeffs.(1/(mass+x+#[[1]]))))& /@ table];
prob[x_?NumericQ,g_] := 1/(1+Exp[det[x,two]-det[x,one]-x/(4g)]);
crit = (2-prob[0,1])/(4 (prob[0,1] detr[0,one]+(1-prob[0,1]) detr[0,two]));
g=3/10;
gap[x_?NumericQ] := (2-prob[x,g])/(4g)-prob[x,g] detr[x,one]-(1-prob[x,g]) detr[x,two];
val=x/.FindRoot[gap[x]==0,{x,SetPrecision[1,18]},WorkingPrecision->18];
u[x_?NumericQ] := -Log[(Exp[det[x,one]-x/(4g)]+Exp[det[x,two]-x/(2g)])/2];
Print["cut=10: onset bound Gc, Delta, potential change: ",N[{crit,Sqrt[val],u[val]-u[0]},14]];
If[!TrueQ[val>0 && u[val]<u[0]],Exit[1]];
