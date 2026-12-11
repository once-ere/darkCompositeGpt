(* DS-B99c. Independent integrals for the transverse anomalous vertex
   and contact, and a symbolic telescoping check of the Ward signs. *)
g[f_] := (1/25) Exp[-1/16-f^2];
(* With P=(0,0,1/4,0) and Q=(1/2,q,0,0), the anomalous transverse
   first derivative is 2 P_y g. For the second derivative the two
   Wilson parameters contribute through their difference, of density
   1-|t| on [-1,1]. *)
Do[
  rate=Sqrt[1/4+q^2];
  single=NIntegrate[g[rate t]/2,{t,-1/2,1/2},WorkingPrecision->24];
  contact=NIntegrate[(7/2)(1-t) g[rate t],{t,0,1},WorkingPrecision->24];
  Print[N[{q,single,contact},14]],
  {q,{0,1,2,3}}];
(* Differentiate any polynomial along the segment, then compare the
   definite integral to its endpoint difference. *)
p={p0,p1,p2,p3}; qv={q0,q1,q2,q3}; rv={r0,r1,r2,r3};
f=(p.p)^2+p1 p2;
grad=D[f,#]& /@ p;
second=Outer[D[#1,#2]&,grad,p];
sub[t_,u_] := Thread[p -> p+t qv+u rv];
test1=Integrate[Expand[qv.(grad/.sub[t,0])],{t,-1/2,1/2}]-(f/.sub[1/2,0])+(f/.sub[-1/2,0]);
column=second[[All,3]];
test2=Integrate[Expand[qv.(column/.sub[t,u])],{t,-1/2,1/2},{u,-1/2,1/2}]-Integrate[
  Expand[(grad[[3]]/.sub[1/2,u])-(grad[[3]]/.sub[-1/2,u])],{u,-1/2,1/2}];
If[Expand[test1]=!=0 || Expand[test2]=!=0,Exit[1]];
Print["Both contracted identities verified for the polynomial test"];
