(* DS-G98d. Compute two-time scalar reflection covariance by summing
   the unperiodized line kernel over time shifts. *)
period = 8;
cov[t_] := N[Sum[Exp[-Abs[t + period j]]/2,{j,-20,20}],30];
times = {1/4,5/4};
matrix = Outer[cov[#1+#2]&,times,times];
value = Det[matrix];
If[!TrueQ[Abs[matrix[[1,2]] - 0.112354490403] < 10^-10 &&
   value > 0],Exit[1]];
Print["Zero-mode covariance at 1.5: ", matrix[[1,2]], "; determinant: ", value];
