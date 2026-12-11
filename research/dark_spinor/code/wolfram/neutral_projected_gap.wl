(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/neutral_projected_gap.wl
   Compare stdout with results/neutral_projected_gap_wolfram.txt. *)
(* Numerical radial quadrature and exact adjoint singlet weights. *)
gen=Table[Table[-I Signature[{a,i,j}],{i,3},{j,3}],{a,3}];
(* Use the normalized adjoint singlet to fix the three positive exchange
   weights from the generator traces. *)
weights=Tr[#.#]/9& /@ gen;
If[weights=!={2/9,2/9,2/9},Exit[1]];
s=6/(5 Pi); (* 3 g_d^2/Pi^2 for alpha_d=1/10 *)
(* Average each massive exchange over the polar angle. The largest row is
   evaluated separately at zero external momentum to avoid its removable
   quotient. *)
projection[m_,p_,k_] := Log[((p+k)^2+m^2)/((p-k)^2+m^2)]/(4 p k);
Do[
  base[k_] := k^2/Sqrt[k^2+d^2];
  m=s Total[Take[weights,2]] NIntegrate[base[k]/(1+k^2),{k,0,1},WorkingPrecision->30];
  c=s Last[weights] NIntegrate[1/Sqrt[k^2+d^2],{k,0,1},WorkingPrecision->30];
  row=s NIntegrate[base[k](Total[Take[weights,2]] projection[1,1/2,k]+Last[weights] projection[0,1/2,k]),
     {k,0,1/2,1},WorkingPrecision->30,AccuracyGoal->17];
  If[!TrueQ[0<row<m+c<1],Exit[1]];
  Print["DS-G66 bare_mass=",d," massive=",N[m,20]," massless=",N[c,20]," row_norm=",N[m+c,20]];
  Print["DS-G67 bare_mass=",d," row_at_half=",N[row,20]," contraction_margin=",N[1-m-c,20]];
,{d,{1/10,1,5}}];
