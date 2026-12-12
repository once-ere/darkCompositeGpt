(* Exact matrix exponentials check finite Wilson and curvature formulas. *)
a = 4/5;
b = 11/10;
x = a PauliMatrix[1];
y = b PauliMatrix[3];
plaquette[h_] := MatrixExp[h x].MatrixExp[h y].MatrixExp[-h x].MatrixExp[-h y];
exact = FullSimplify[Tr[plaquette[h]], Assumptions -> h > 0];
If[!TrueQ[FullSimplify[exact == 2 - 4 Sinh[a h]^2 Sinh[b h]^2]], Exit[1]];
Do[Print["h=", h0, ": trace=", N[exact /. h -> h0, 16],
  ", (2-trace)/h^4=", N[(2-exact)/h^4 /. h -> h0, 16]],
 {h0, {1/4, 1/8, 1/16, 1/32}}];
(* Directly check the spacelike chart and curvature action cross term. *)
z = {2, -1, 3};
u = z/Sqrt[1 + z.z];
Print["Spacelike eigenvalues at T=I: ", Eigenvalues[IdentityMatrix[3] - Outer[Times, u, u]]];
f = x.y-y.x;
energy = Tr[ConjugateTranspose[f].f];
Print["Curvature energies at lapse 1 and 2: ", N[{energy, 2 energy}, 16]];
Print["Log mixed density ratio: ", N[-3 energy/10, 16]];
