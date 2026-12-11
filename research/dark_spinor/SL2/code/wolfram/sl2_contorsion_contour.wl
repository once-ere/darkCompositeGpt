(* DS-G97v. Independently evaluate the contour transformation and the
   fluctuating-coframe example by exact polynomial and Gaussian identities. *)
T[lam_] := (1+I Sign[lam])/Sqrt[2 Abs[lam]];
modes={-2,-1,1,2};
If[Simplify[(T[#]^2-I/#)& /@ modes] =!= ConstantArray[0,4],Exit[1]];
(* Two groups of opposite eigenvalues ensure cancellation of the
   phase of the Jacobian for the 24 axial and nonaxial modes together. *)
If[FullSimplify[(T[-2]T[2])^4 (T[-1]T[1])^8] =!= 1/16,Exit[2]];
(* Integrate the coframe determinant times the axial current squared. *)
exact[u_] := Evaluate[Integrate[(3/16)(1+u t)^4 (1+t)^2,{t,0,1}]];
If[exact[0]=!=7/16,Exit[3]];
Print["Exact cellular contour covariance eigenvalues: ", T[#]^2& /@ modes];
Print["Continuum phase as a polynomial in the coframe amplitude: ",exact[u]];
avg[expr_] := 5 NIntegrate[Exp[I expr],{u,-1/10,1/10},WorkingPrecision->30];
ref=avg[exact[u]];
Print["Average continuum phase factor: ",N[ref,15]];
Do[
  approx=Sum[(3/(16 n))(1+u (i-1/2)/n)^4 (1+(i-1/2)/n)^2,{i,1,n}];
  Print[N[{n,Re[avg[approx]],Im[avg[approx]],Abs[avg[approx]-ref]},14]],
  {n,{4,16,64}}];
