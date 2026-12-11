(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_vacuum.wl
   Compare stdout with results/neutral_vacuum_wolfram.txt. *)
ClearAll[radialInv, radialE, p, z, field, mass, m, g];
(* For sharp cutoff one, evaluate the radial integral of the inverse energy
   and its energy primitive. Verify their derivatives before solving the gap
   equation. *)
radialInv[z_] := (Sqrt[1+z^2] - z^2 ArcSinh[1/z])/2;
radialE[z_] := (Sqrt[1+z^2] (2+z^2) - z^4 ArcSinh[1/z])/8;
assert[test_, tag_] := If[!TrueQ[test], Print["FAIL ",tag]; Exit[1]];
assert[FullSimplify[D[radialE[z], z] == z radialInv[z], z>0], "radial energy derivative"];
assert[FullSimplify[D[radialInv[z], z] == -z (ArcSinh[1/z] - 1/Sqrt[1+z^2]), z>0], "radial gap derivative"];
(* Set the bare mass to one tenth of the cutoff and the coupling to 1.25
   times critical. Compare the stationary potential with the symmetric zero
   and compute its local curvature. *)
m=1/10;
pref=3/Pi^2;
critical=1/(pref radialInv[m]);
g=5 critical/4;
field=q /. FindRoot[pref radialInv[Sqrt[m^2+q^2]]==1/g,{q,1/2},WorkingPrecision->30];
mass=Sqrt[m^2+field^2];
vacuum=field^2/(2g) - pref (radialE[mass]-radialE[m]);
curvature=pref field^2 (ArcSinh[1/mass]-1/Sqrt[1+mass^2]);
assert[field>0 && vacuum<0 && curvature>0,"stable broken solution"];
Print["DS-G56 critical_g=",N[critical,17]];
Print["DS-G57 field=",N[field,17]," mass=",N[mass,17]," vacuum_energy=",N[vacuum,17],
 " curvature=",N[curvature,17]," threshold=",N[2mass,17]];
