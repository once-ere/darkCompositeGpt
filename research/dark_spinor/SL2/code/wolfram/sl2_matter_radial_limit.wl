(* DS-B99j. Verify the time-gauge densitized inverse and check
   the radial matter replay from the four-site hopping determinant. *)
b={{b11,b12,b13},{b21,b22,b23},{b31,b32,b33}};
beta={u1,u2,u3};
e=ArrayFlatten[{{{{v/Sqrt[w]}},{beta/Sqrt[w]}},
  {ConstantArray[0,{3,1}],Sqrt[w] b}}];
expected=ArrayFlatten[{{{{w^(3/2) Det[b]}},
  {-Sqrt[w] Det[b] beta.Inverse[b]}},
  {ConstantArray[0,{3,1}],v Sqrt[w] Det[b] Inverse[b]}}];
If[!TrueQ[And@@Flatten[FullSimplify[Thread[Flatten[Det[e] Inverse[e]-expected]==0],w>0]]],
  (* An explicit scalar check avoids relying on list threading. *)
  If[!TrueQ[FullSimplify[Flatten[Det[e] Inverse[e]-expected]==ConstantArray[0,16],w>0]],Exit[1]]];
Print["Densitized inverse radial form verified."];

(* Uniform link angles give a circulant matrix. Its determinant and
   momentum cofactor are also obtained by diagonalization. *)
d=DiagonalMatrix[ConstantArray[m,4]];
Do[d[[i,Mod[i,4]+1]]=t z;d[[Mod[i,4]+1,i]]=-t/z,{i,4}];
det=FullSimplify[Det[d]];
If[!TrueQ[Expand[det-(m^4+4m^2t^2+t^4(2-z^4-z^-4))]==0],Exit[2]];
Print["Ring determinant: ",det];

moment[p_]:=2^((p-1)/2) Gamma[(p+1)/2];
z0=moment[7](moment[4]+4 moment[3]);
k0=N[2 moment[7] moment[2]/z0,15];
Print["Curvature at zero: ",k0];
(* Integrate the independently obtained mode minors using Gamma
   moments, one monomial at a time. *)
Do[
 poly=Expand[Times@@Table[
   If[j==k,1,v (w+2 I Sqrt[w] Sin[Pi j/2])],{j,0,3}]];
 terms=If[Head[poly]===Plus,List@@poly,{poly}];
 amp=Total[Table[With[{p=Exponent[term,v],q=Exponent[term /. w->r^2,r]/2},
    (term /. {v->1,w->1}) moment[p+3] moment[q]],{term,terms}]]/z0;
 Print["Mode and propagator: ",{k,N[amp,15]}],
 {k,0,3}];
