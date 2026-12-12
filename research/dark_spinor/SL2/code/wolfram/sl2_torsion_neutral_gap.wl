(* DS-B99m. Independently verify the axial Fierz tensor and the
   constant pseudoscalar saddle using symbolic and integral checks. *)
sigma=Table[PauliMatrix[i],{i,3}]; z=ConstantArray[0,{2,2}];
g=Join[{DiagonalMatrix[{1,1,-1,-1}]},
   Table[ArrayFlatten[{{z,sigma[[i]]},{-sigma[[i]],z}}],{i,3}]];
eta={1,-1,-1,-1}; g5=I Dot@@g; ps=I g5;
ax=Map[#.g5&,g]; id=IdentityMatrix[4];
res=Table[Sum[eta[[j]](2ax[[j,a,b]]ax[[j,c,d]]+
    g[[j,a,d]]g[[j,c,b]]+ax[[j,a,d]]ax[[j,c,b]]),{j,4}]
    +2 id[[a,d]]id[[c,b]]+2 ps[[a,d]]ps[[c,b]],{a,4},{b,4},{c,4},{d,4}];
If[Flatten[res]=!=ConstantArray[0,256],Exit[1]];
Print["Exact axial exchange tensor verified."];

(* Numerically integrate the positive, unsubtracted-counterterm
   radial difference at a test mass ratio. *)
f[y_]:=If[y==0,0,y Log[y]]-2(y+1)Log[y+1]+(y+2)Log[y+2];
yy=2/7;
i1=NIntegrate[2 p^3/((p^2+yy)(p^2+yy+1)(p^2+yy+2))/(8 Pi^2),
   {p,0,1,Infinity},WorkingPrecision->26,PrecisionGoal->14];
If[Abs[i1-f[yy]/(16 Pi^2)]>10^-13,Exit[2]];
Print["Independent PV loop at squared gap ratio 2/7: ",i1];
crit=16 Pi^2/(3 Log[2]);
Print["Critical dimensionless coupling and Planck-scale ratio: ",
 N[{crit,Sqrt[crit/(8 Pi)]},17]];
Do[
 root=y/.FindRoot[f[y]==2Log[2]/r,{y,1/100,1},WorkingPrecision->26,PrecisionGoal->16];
 If[!TrueQ[root>0],Exit[3]];
 Print["Ratio and gap/cutoff: ",{r,N[Sqrt[root],16]}],
 {r,{101/100,11/10,3/2,2,3}}];
