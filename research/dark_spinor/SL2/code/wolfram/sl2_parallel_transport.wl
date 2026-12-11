(* DS-G97y. Verify frame components, spin lifts, and lattice transport
   conventions independently with exact matrix algebra. *)
rot[t_] := {{Cos[t],-Sin[t]},{Sin[t],Cos[t]}};
component = Simplify[Transpose[rot[t]].{1,0}];
connection = Simplify[Transpose[rot[t]].D[rot[t],t]];
If[Simplify[D[component,t]+connection.component] =!= {0,0},Exit[1]];
If[(component /. t->Pi/2) =!= {0,-1},Exit[2]];
spin[t_] := DiagonalMatrix[{Exp[-I t/2],Exp[I t/2]}];
pauli1={{0,1},{1,0}}; pauli2={{0,-I},{I,0}};
lift=FullSimplify[spin[t].pauli1.ConjugateTranspose[spin[t]],Element[t,Reals]];
If[FullSimplify[lift-Cos[t]pauli1-Sin[t]pauli2,Element[t,Reals]] =!= ConstantArray[0,{2,2}],Exit[3]];
If[{spin[2 Pi],spin[4 Pi]} =!= {-IdentityMatrix[2],IdentityMatrix[2]},Exit[4]];
a={{1,1},{0,1}}; b={{1,0},{1,1}};
edges={a,b,Inverse[a],Inverse[b]};
loop=Dot@@edges;
If[loop =!= {{3,-1},{1,0}} || loop.Transpose[loop] =!= {{10,3},{3,1}},Exit[5]];
gauges={a,b,a.b,IdentityMatrix[2]};
changed=Table[gauges[[j]].edges[[j]].Inverse[gauges[[Mod[j,4]+1]]],{j,4}];
If[(Dot@@changed) =!= a.loop.Inverse[a],Exit[6]];
(* Formal order-h^2 expansion of the four smooth backward links at a square.
   dxB and dyA are the derivatives in the two oriented edge directions. *)
aa=Array[aa0,{2,2}]; bb=Array[bb0,{2,2}];
dxB=Array[bx,{2,2}]; dyA=Array[ay,{2,2}];
dxA=Array[ax,{2,2}]; dyB=Array[by,{2,2}]; id=IdentityMatrix[2];
series=(id+h aa+h^2 (dxA+aa.aa)/2).(id+h bb+h^2 (dxB+(dyB+bb.bb)/2)).
       (id-h aa+h^2 (-dyA+(-dxA+aa.aa)/2)).(id-h bb+h^2 (-dyB+bb.bb)/2);
second=Map[Coefficient[Expand[#],h,2]&,series,{2}];
If[Map[Expand,second-(dxB-dyA+aa.bb-bb.aa),{2}] =!= ConstantArray[0,{2,2}],Exit[7]];
Print["Parallel vector components: ",component];
Print["Spin lift at full angles 2 Pi and 4 Pi: ",{spin[2 Pi],spin[4 Pi]}];
Print["Plaquette holonomy and vector image: ",{loop,loop.Transpose[loop]}];
Print["Frame-change covariance and second-order plaquette term verified"];
