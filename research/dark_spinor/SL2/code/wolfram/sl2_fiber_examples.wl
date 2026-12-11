(* DS-G98a. Exact checks for the student guide's worked examples. *)
circle[t_] := {Cos[t],Sin[t]};
velocity=D[circle[t],t];
p=circle[0]; q=circle[Pi/2];
vp=velocity/.t->0; vq=velocity/.t->Pi/2;
If[{p.vp,q.vq,q.vp} =!= {0,0,1},Exit[1]];
Print["Tangents and the incorrect translated tangent test: ",{vp,vq,q.vp}];
coframe={{2,0},{0,1}};
basis=Inverse[coframe];
v={1,1}; w=coframe.v;
metric=Transpose[coframe].coframe;
If[coframe.basis =!= IdentityMatrix[2] || w =!= {2,1} || v.metric.v =!= 5,Exit[2]];
Print["Duality, frame components, squared length: ",{coframe.basis,w,v.metric.v}];
(* First sum link weights within each row, then divide by the mass. *)
joint={{1,1},{Exp[I Pi/3],Exp[-I Pi/3]}}/4;
rows=FullSimplify[Total/@joint];
marginal=FullSimplify[rows/Total[rows]];
If[rows =!= {1/2,1/4} || marginal =!= {2/3,1/3},Exit[3]];
Print["Unnormalized and normalized geometry weights: ",{rows,marginal}];
