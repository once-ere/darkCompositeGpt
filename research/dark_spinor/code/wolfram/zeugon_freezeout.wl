(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_freezeout.wl
   Compare stdout with results/zeugon_freezeout_wolfram.txt. *)
ClearAll["Global`*"];
fail[label_] := (Print["FAIL ", label]; Exit[1]);
(* In a charge-symmetric gas each charge state has half the total density. An
   annihilation removes both particles, giving the factor of two multiplying
   the product of the populations. *)
net = Expand[-2 sig ((n/2)^2 - (neq/2)^2)];
If[net =!= Expand[-sig (n^2 - neq^2)/2], fail["DS-G34"]];
Print["DS-G34 total number collision term: ", net];
(* Integrate the inverse-yield equation after neglecting the equilibrium
   contribution. The matching convention supplies its initial inverse yield. *)
tail = Integrate[lambda/x^2, {x, xf, Infinity}, Assumptions -> {xf > 0, lambda > 0}];
If[tail =!= lambda/xf, fail["DS-G35"]];
Print["DS-G35 inverse-yield increment: ", tail];
parameters = {xf -> 25, xi -> 1/2, g -> 427/4, gs -> 427/4, mpl -> 12209 10^15,
  alpha -> 1/10, conversion -> (14456/5)/(1053672/10^11), target -> 3/25};
yeq = 6 (xf/(2 Pi))^(3/2) Exp[-xf] xi^3/(2 Pi^2 gs/45);
ell = Sqrt[Pi/45] gs/Sqrt[g] mpl/xi (19 Pi alpha^2/9);
yield = 1/(1/(2 yeq) + ell/(xf mass));
root = mass /. FindRoot[(conversion mass yield == target) /. parameters,
  {mass, 9000}, WorkingPrecision -> 30];
If[Abs[N[(conversion mass yield - target) /. parameters /. mass -> root, 22]] > 10^-19, fail["DS-G36"]];
Print["DS-G36 m_Z/TeV=", N[root/1000, 15], " Y_infinity=", N[yield /. parameters /. mass -> root, 14]];
Print["DS-G36 Gamma_eq/H=", N[(yeq ell/(xf mass)) /. parameters /. mass -> root, 15]];
(* Compare the energy density of a massless dark vector with that of one
   visible neutrino species, each with its own late-time temperature. *)
radiation = FullSimplify[(2 Pi^2/30 (xiLate t)^4)/((7/8) 2 Pi^2/30 ((4/11)^(1/3) t)^4),
  Assumptions -> {t > 0, xiLate > 0}];
Print["DS-G37 Delta_N_eff=", radiation, " at xi_late=1/2: ", N[radiation /. xiLate -> 1/2, 15]];
