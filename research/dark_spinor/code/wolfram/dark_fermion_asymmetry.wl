(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/dark_fermion_asymmetry.wl
   Compare stdout with results/dark_fermion_asymmetry_wolfram.txt. *)
(* Algebraic bound on total yield and exact evaluation of the benchmark. *)
(* The absolute excess of particles over antiparticles bounds the number
   that can survive symmetric annihilation from below. The total matter
   budget therefore bounds that excess from above. *)
If[!TrueQ[FullSimplify[n+nb>=Abs[n-nb],n>=0 && nb>=0]],Exit[1]];
mass=5 (17204444930/10^6);
conversion=(28912/10)/(1053672/10^11);
(* Convert the GeV mass times the comoving yield to the assumed present
   abundance with the given entropy conversion. *)
cap=(12/100)/(mass conversion);
If[!TrueQ[508/10^17<cap<509/10^17],Exit[1]];
Print["DS-G86 fermion_mass_gev=",N[mass,16]," whole_budget_asymmetry_cap=",N[cap,19]];
