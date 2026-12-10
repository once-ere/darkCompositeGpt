(* Symbolic real-coordinate mass shell and source-free spin bridge. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
zero[x_] := AllTrue[Flatten[x], Expand[#] === 0&];
one=IdentityMatrix[2];zz=0 one;four=IdentityMatrix[4];
pauli=PauliMatrix /@ Range[3];
block[a_,b_,c_,d_] := ArrayFlatten[{{a,b},{c,d}}];
gam=Prepend[block[zz,#,-#,zz]& /@ pauli,block[zz,one,one,zz]];
p2=p0^2-p1^2-p2s^2-p3^2;
slash={p0,p1,p2s,p3}.gam;
op=-I slash;
check["L-D59",zero[(op-m four).(op+m four)+(p2+m^2) four] &&
  zero[(slash-m four).(slash+m four)-(p2-m^2) four],
  "with real coordinates Lord's printed mass term gives p^2=-m_L^2; project equation gives p^2=m_d^2"];

conn[a_,b_,c_] := cap[Min[a,b], Max[a,b],c];
jet[a_,b_,c_] := partial[a,Min[b,c],Max[b,c]];
potential[a_,b_] := pd[a,b];
field[a_,b_] := potential[b,a]-potential[a,b];
plain[a_,b_,c_] := jet[b,a,c]-jet[a,b,c];
cov[a_,b_,c_] := plain[a,b,c]-Sum[conn[a,c,k] field[k,b]+conn[b,c,k] field[a,k],{k,4}];
check["L-D60",!zero[Table[cov[a,b,c]-plain[a,b,c],{a,4},{b,4},{c,4}]] &&
  zero[Table[cov[a,b,c]+cov[b,c,a]+cov[c,a,b],{a,4},{b,4},{c,4}]],
  "torsion-free cyclic derivative of the exterior curvature vanishes as in (5-9)–(5-10)"];

sgn={1,-1,-1,-1};
g[a_,b_] := KroneckerDelta[a,b] sgn[[a]];
s[a_,b_] := ss[Min[a,b],Max[a,b]];
k[a_,b_,c_,d_] := g[a,c] s[b,d]-g[b,c] s[a,d]+g[b,d] s[a,c]-g[a,d] s[b,c];
second[a_,b_,c_,d_] := (a+b)^3 (c+d)^2 + a b c d;
rfull[a_,b_,c_,d_] := k[a,b,c,d]+
  (second[a,d,b,c]+second[b,c,a,d]-second[b,d,a,c]-second[a,c,b,d])/2;
ric[a_,b_] := Sum[sgn[[r]] rfull[r,a,b,r],{r,4}];
sc=Sum[sgn[[r]] ric[r,r],{r,4}];
w[a_,b_,c_,d_] := rfull[a,b,c,d]+(g[a,c] ric[b,d]-g[b,c] ric[a,d]+
  g[b,d] ric[a,c]-g[a,d] ric[b,c])/2-sc (g[a,c] g[b,d]-g[a,d] g[b,c])/6;
check["L-D61",!zero[Table[ric[a,b],{a,4},{b,4}]] &&
  !zero[Table[w[a,b,c,d],{a,4},{b,4},{c,4},{d,4}]] &&
  zero[Table[k[a,b,c,d]+k[b,c,a,d]+k[c,a,b,d],{a,4},{b,4},{c,4},{d,4}]] &&
  zero[Table[k[a,b,c,d]-k[c,d,a,b],{a,4},{b,4},{c,4},{d,4}]] &&
  zero[Table[Sum[sgn[[r]] w[r,a,b,r],{r,4}],{a,4},{b,4}]],
  "the Weyl tensor is Ricci free; the other algebraic curvature symmetries allow a nonzero Ricci part"];
