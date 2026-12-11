(* DS-G98b. Independent four-dimensional mode enumeration of the
   constant-source characteristic logarithm and its local subtraction. *)
cov[k_] := 1/(4 Pi^2 (1+k.k));
t=12;
Do[
  modes=Select[Tuples[Range[-n,n],4], #.#<=n^2&];
  lambda=N[cov /@ modes,26];
  total=Total[-I t lambda-Log[1-2 I t lambda]/2];
  ren=total+t^2 Log[n]/(8 Pi^2);
  noquad=total+t^2 Total[lambda^2];
  If[!TrueQ[Re[noquad]>0 && Im[ren]<0],Exit[1]];
  Print[N[{n,Total[lambda^2]-Log[n]/(8 Pi^2),Re[ren],Im[ren],Re[noquad]},14]],
  {n,{3,6,10}}];
