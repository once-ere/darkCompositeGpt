(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/dark_goldstones.wl
   Compare stdout with results/dark_goldstones_wolfram.txt. *)
(* Differentiate the adjoint scalar potential at the vacuum aligned with the
   third axis. The gauge-boson squared masses come from the Gram matrix of
   the three tangent vectors. *)
phi = {p1, p2, p3};
potential = lam/4 (phi.phi - vd^2)^2;
vacuum = {p1 -> 0, p2 -> 0, p3 -> vd};
hessian = FullSimplify[Table[D[potential, left, right], {left, phi}, {right, phi}] /. vacuum];
tangents = Cross[#, {0, 0, vd}] & /@ IdentityMatrix[3];
vectorMass = FullSimplify[gd^2 tangents.Transpose[tangents]];
If[hessian =!= DiagonalMatrix[{0, 0, 2 lam vd^2}] ||
   vectorMass =!= DiagonalMatrix[{gd^2 vd^2, gd^2 vd^2, 0}], Exit[1]];
Print["DS-G42 adjoint potential Hessian: ", hessian, "; vector mass square: ", vectorMass];
(* The row gives the two species charges of the pair order parameter. Its
   kernel is the set of infinitesimal flavor phases leaving the pair
   unchanged. *)
chargeRow = {{1, 1}};
If[MatrixRank[chargeRow] =!= 1 || chargeRow.{1, -1} =!= {0}, Exit[1]];
Print["DS-G43 flavor phase rank 1; unbroken relative vector (1,-1)"];
(* Integrate the Bose distribution for one polarization with linear
   dispersion omega=cs k. The pressure includes the radial group velocity
   divided by three. *)
energy = FullSimplify[Integrate[cs k^3/(Exp[cs k/temp] - 1), {k, 0, Infinity}],
  Assumptions -> {cs > 0, temp > 0}];
pressure = FullSimplify[Integrate[k^3 D[cs k, k]/(3 (Exp[cs k/temp] - 1)), {k, 0, Infinity}],
  Assumptions -> {cs > 0, temp > 0}];
If[FullSimplify[pressure/energy] =!= 1/3, Exit[1]];
Print["DS-G44 one linear phonon polarization rho=", FullSimplify[energy/(2 Pi^2)],
  "; p/rho=", FullSimplify[pressure/energy]];
