(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_split_gas.wl
   Compare stdout with results/neutral_split_gas_wolfram.txt. *)
(* Independent constrained density root and stationary quasiparticle edge. *)
Do[
(* Give the three weights masses m minus split, m, and m plus split. *)
 split=Sqrt[z]; m=5;
 chem[k_] := (Sqrt[k^2+(m+split)^2]+Sqrt[k^2+(m-split)^2])/2;
 rad[k_] := Sqrt[chem[k]^2-m^2];
(* Solve the fixed-population equation at equal charged radii. Use their
   unequal group velocities to evaluate the minimum gapped excitation. *)
 kc=k/.FindRoot[2k^3+rad[k]^3==3,{k,99/100},WorkingPrecision->35];
 mu=chem[kc]; q=m split/mu;
 vp=kc/(mu+q); vm=kc/(mu-q);
 eta=(vp-vm)/(vp+vm);
 loc=eta/Sqrt[1-eta^2];
 edge=Sqrt[1+loc^2]-eta loc;
 Print["DS-B46 z=",z," mu=",N[mu,22]," gauge_multiplier=",N[q,22],
    " charged_kf=",N[kc,22]," neutral_kf=",N[rad[kc],22]];
 Print["DS-B47 velocity_asymmetry=",N[eta,22]," excitation_gap_over_input_gap=",N[edge,22]];
,{z,{23/24,31/36}}];
