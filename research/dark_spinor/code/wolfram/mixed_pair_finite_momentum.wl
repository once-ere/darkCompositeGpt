(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/mixed_pair_finite_momentum.wl
   Compare stdout with results/mixed_pair_finite_momentum_wolfram.txt. *)
(* The dimensionless ratio z compares the pair momentum energy shift with the
   mismatch. The angular logarithm is evaluated here on the branch z>1. *)
phi[z_] := ((1+z)Log[1+z]+(z-1)Log[z-1])/(2z)-1;
assert[test_, name_] := If[!TrueQ[test],Print["Failure: ",name];Exit[1]];
assert[FullSimplify[D[phi[z],z]==(2z-Log[(z+1)/(z-1)])/(2z^2),z>1],"angular derivative"];
(* At the endpoint of the linear instability, stationarity of the angular
   function fixes z. Convert this solution to the mismatch and the optimal
   momentum in the chosen shell units. *)
opt=z /. FindRoot[2z==Log[(z+1)/(z-1)],{z,6/5},WorkingPrecision->35];
inv=3 Pi/Log[5];
d0=Csch[inv];
edge=Exp[-inv-phi[opt]];
momentum=2 opt edge (1/50)/(1/5);
assert[edge(1+opt)<1,"shell support"];
Print["DS-B30 optimal_z=",N[opt,16]," angular_log=",N[phi[opt],16]];
Print["DS-B31 mismatch_over_gap=",N[edge/d0,16]," mismatch_over_cutoff=",N[edge,16],
 " momentum_over_vector_mass=",N[momentum,16]];
