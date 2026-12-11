(* DS-G97z. Independent direct enumeration of integer Fourier modes.
   Compare their convolution with the zero-momentum contact subtraction. *)
c[v_] := 1/(4 Pi^2 (1+v.v));
shift[j_] := {j,0,0,0};
rows = Table[
  modes=Select[Tuples[Range[-n,n],4], #.#<=n^2&];
  t[j_] := 2 Total[N[(If[(#+shift[j]).(#+shift[j])<=n^2,
       c[#] c[#+shift[j]],0]&)/@modes,18]];
  s[j_] := -Total[N[((c[#]-c[#+shift[j]])^2&)/@modes,18]];
  {n,t[0],t[1]-t[0],t[2]-t[0],s[1],s[2]}, {n,{4,8,12}}];
If[!And@@(#[[3]]<0 && #[[4]]<#[[3]] & /@ rows),Exit[1]];
Print["Log coefficient from the three-sphere area: ",1/(4 Pi^2)];
Scan[Print[N[#,13]]&,rows];
