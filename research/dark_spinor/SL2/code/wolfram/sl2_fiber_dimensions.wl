(* DS-G98k. Check the two-dimensional and three-dimensional tangent
   examples. Differentiate the actual overlap map between sphere charts. *)
p = {0,0,1}; q = {1,0,0};
v = {2,-1,0}; w = {0,2,-1};
projected = (IdentityMatrix[3] - Outer[Times,q,q]).v;
If[{p.v,q.w,q.v,projected} =!= {0,0,2,{0,-1,0}},Exit[1]];
Print["S2 ambient vectors and projection: ",{v,w,projected}];

u = {u1,u2,u3};
chartInverse = Join[u,{Sqrt[1-u.u]}];
overlap = Rest[chartInverse];
jac = Table[D[overlap[[i]],u[[j]]],{i,3},{j,3}];
u0 = {1/Sqrt[2],0,0};
first = {2,-1,3};
at = Thread[u->u0];
out = FullSimplify[(jac/.at).first];
p0 = FullSimplify[chartInverse/.at];
ambient = FullSimplify[(Table[D[chartInverse[[i]],u[[j]]],{i,4},{j,3}]/.at).first];
If[out =!= {-1,3,-2} || ambient =!= {2,-1,3,-2} || p0.ambient =!= 0,Exit[2]];
Print["S3 overlap Jacobian, transformed components, ambient vector: ",{jac/.at,out,ambient}];
