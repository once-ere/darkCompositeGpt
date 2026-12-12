(* DS-G98o. Independent exact-arithmetic check of the cyclic link
   reconstruction, for noncommuting determinant-one matrices. *)
nT = 4;
link[a_,b_] := {{1+a b,a},{b,1}};
left = Table[link[n/11,-n/17],{n,nT}];
right = Table[link[-n/13,(n+1)/19],{n,nT}];
spatial = Table[link[(n+1)/23,n/29],{n,nT}];
next[j_] := Mod[j,nT]+1;
faces = Table[left[[j]].spatial[[next[j]]].Inverse[right[[j]]].
  Inverse[spatial[[j]]],{j,nT}];

(* Retain the link just after the omitted face. Propagate around the
   cycle through only the other faces and verify the dropped face. *)
Do[
  start = next[k]; j = start; u = spatial[[start]];
  residuals = {};
  Do[
    u = Inverse[left[[j]]].faces[[j]].u.right[[j]];
    j = next[j];
    AppendTo[residuals, u-spatial[[j]]],
    {nT-1}];
  missing = left[[k]].spatial[[start]].Inverse[right[[k]]].Inverse[u];
  maxError = Max[Abs[Flatten[{residuals, missing-faces[[k]]}]]];
  If[maxError != 0, Exit[1]];
  Print["omitted_layer=",k-1," exact_error=",maxError],
  {k,nT}
];

(* The omitted-layer Hölder product uses T factors, each containing
   T-1 layers raised to power 1/(T-1). Its local integrability ceiling
   is the single-site ceiling 3 divided by T/(T-1). *)
Do[Print["T=",t," Holder_exponent=",t/(t-1)," p_upper=",3(t-1)/t],{t,2,5}];
