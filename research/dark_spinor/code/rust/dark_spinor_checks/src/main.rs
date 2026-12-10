//! Independent Rust checks for the SU(2)_d adjoint pairing model.
//!
//! This program uses only the Rust standard library.  It checks exact integer
//! group and pairing identities and evaluates the same illustrative,
//! dimensionless weak-coupling BCS benchmark as model_checks.py.
//! This is a Cargo binary crate. From the repository root, build and run with:
//!   cargo build --release --manifest-path research/dark_spinor/code/rust/dark_spinor_checks/Cargo.toml
//!   cargo run --release --manifest-path research/dark_spinor/code/rust/dark_spinor_checks/Cargo.toml

fn eps(a: usize, b: usize, c: usize) -> i32 {
    if a == b || b == c || a == c {
        return 0;
    }
    match (a, b, c) {
        (0, 1, 2) | (1, 2, 0) | (2, 0, 1) => 1,
        _ => -1,
    }
}

fn main() {
    let mut k = [[[0_i32; 3]; 3]; 3];
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                // Real anti-Hermitian adjoint generators K^a_bc=-epsilon_abc.
                k[a][b][c] = -eps(a, b, c);
            }
        }
    }

    let mut jacobi_ok = true;
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                for d in 0..3 {
                    let mut sum = 0;
                    for e in 0..3 {
                        sum += eps(a, b, e) * eps(e, c, d)
                            + eps(b, c, e) * eps(e, a, d)
                            + eps(c, a, e) * eps(e, b, d);
                    }
                    jacobi_ok &= sum == 0;
                }
            }
        }
    }
    assert!(jacobi_ok);

    // T^a=iK^a makes -i A^a T^a = A cross, and [T^a,T^b]=i eps_abc T^c.
    let mut traces_ok = true;
    for a in 0..3 {
        for b in 0..3 {
            let mut trace_kk = 0;
            for i in 0..3 {
                for j in 0..3 {
                    trace_kk += k[a][i][j] * k[b][j][i];
                    let commutator: i32 = (0..3)
                        .map(|m| k[a][i][m] * k[b][m][j] - k[b][i][m] * k[a][m][j])
                        .sum();
                    let expected: i32 = (0..3).map(|c| eps(a, b, c) * k[c][i][j]).sum();
                    assert_eq!(commutator, expected);
                }
            }
            traces_ok &= -trace_kk == if a == b { 2 } else { 0 };
        }
    }
    assert!(traces_ok);

    // The normalized adjoint singlet has <T1^a T2^a>=-2/3 for each a.
    // The real matrix elements are exact rationals represented as numerator/3.
    let mut pair_numerators = [0_i32; 3];
    for a in 0..3 {
        for i in 0..3 {
            for j in 0..3 {
                pair_numerators[a] -= k[a][i][j] * k[a][i][j];
            }
        }
    }
    assert_eq!(pair_numerators, [-2, -2, -2]);
    let broken_pair_numerator = pair_numerators[0] + pair_numerators[1];
    assert_eq!(broken_pair_numerator, -4);

    // Apply T_1^a T_2^a to two neutral states represented by their diagonal
    // Cartesian coefficients. Each product of two factors of i gives -1.
    let plane = [1, 1, 0];
    let axis = [0, 0, 1];
    let exchange = |state: [i32; 3], generators: &[usize]| {
        let mut out = [[0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                for &a in generators {
                    for m in 0..3 {
                        out[i][j] -= k[a][i][m] * k[a][j][m] * state[m];
                    }
                }
            }
        }
        out
    };
    assert_eq!(exchange(plane, &[2]), [[-1, 0, 0], [0, -1, 0], [0, 0, 0]]);
    assert_eq!(exchange(axis, &[2]), [[0; 3]; 3]);
    assert_eq!(exchange(plane, &[0, 1]), [[0, 0, 0], [0, 0, 0], [0, 0, -2]]);
    assert_eq!(exchange(axis, &[0, 1]), [[-1, 0, 0], [0, -1, 0], [0, 0, 0]]);

    // Each real adjoint generator is antisymmetric and therefore annihilates
    // the invariant delta_AB. Sample finite rotations check the exponentiated action.
    for a in 0..3 {
        for i in 0..3 {
            for j in 0..3 {
                assert_eq!(k[a][i][j] + k[a][j][i], 0);
            }
        }
    }

    // Sample residual rotations preserve the symmetric invariant delta_AB.
    let rotations = [
        [[1_i32, 0, 0], [0, 0, -1], [0, 1, 0]],
        [[0_i32, 0, 1], [0, 1, 0], [-1, 0, 0]],
        [[0_i32, -1, 0], [1, 0, 0], [0, 0, 1]],
    ];
    for r in rotations {
        for i in 0..3 {
            for j in 0..3 {
                let mut dot = 0;
                for a in 0..3 {
                    dot += r[a][i] * r[a][j];
                }
                assert_eq!(dot, if i == j { 1 } else { 0 });
            }
        }
    }

    // The dark adjoint-Higgs VEV v=(0,0,1) gives the mass matrix
    // M^2_ab=(K^a v).(K^b v), proportional to g_d^2 v_d^2.
    let vev = [0_i32, 0, 1];
    let mut shifted_vev = [[0_i32; 3]; 3];
    for a in 0..3 {
        for i in 0..3 {
            for j in 0..3 {
                shifted_vev[a][i] += k[a][i][j] * vev[j];
            }
        }
    }
    let mut mass_matrix = [[0_i32; 3]; 3];
    for a in 0..3 {
        for b in 0..3 {
            for i in 0..3 {
                mass_matrix[a][b] += shifted_vev[a][i] * shifted_vev[b][i];
            }
        }
    }
    assert_eq!(mass_matrix, [[1, 0, 0], [0, 1, 0], [0, 0, 0]]);
    // The real and imaginary parts of the row (1,-i,0) are a convenient
    // integer representation. Verify the row is a +1 eigenvector of i K^3.
    let (re, im) = ([1, 0, 0], [0, -1, 0]);
    for j in 0..3 {
        let rotated_re: i32 = (0..3).map(|i| -im[i] * k[2][i][j]).sum();
        let rotated_im: i32 = (0..3).map(|i| re[i] * k[2][i][j]).sum();
        assert_eq!((rotated_re, rotated_im), (re[j], im[j]));
    }
    let z_charge = 1_i32;
    let zbar_charge = -1_i32;
    assert_eq!(z_charge + zbar_charge, 0);
    assert_eq!(z_charge + z_charge, 2);

    // The M31 C matrix is antisymmetric.  C tensor delta_AB is therefore
    // antisymmetric in the combined Dirac and dark-adjoint indices.
    let c = [[0_i32, 1, 0, 0], [-1, 0, 0, 0],
             [0, 0, 0, -1], [0, 0, 1, 0]];
    for s in 0..4 {
        for t in 0..4 {
            for a in 0..3 {
                for b in 0..3 {
                    let left = c[s][t] * if a == b { 1 } else { 0 };
                    let right = c[t][s] * if b == a { 1 } else { 0 };
                    assert_eq!(left, -right);
                }
            }
        }
    }

    // The adjoint has T(adj)=2 in the convention T(fundamental)=1/2.
    // Thus 2T(adj)=4 is even, and a Dirac adjoint contributes two even Weyl
    // indices to the SU(2) global-anomaly parity check.
    let witten_index_per_weyl = 4;
    let dirac_witten_count = 2 * witten_index_per_weyl;
    assert_eq!(witten_index_per_weyl % 2, 0);
    assert_eq!(dirac_witten_count % 2, 0);

    // The residual charges are vectorlike for a four-component Dirac field.
    // The sums below are the adjoint charge trace and cubic trace; L-R
    // subtraction then vanishes separately because left and right match.
    let residual_charges = [-1_i32, 0, 1];
    let linear_charge_sum: i32 = residual_charges.iter().sum();
    let cubic_charge_sum: i32 = residual_charges.iter().map(|q| q.pow(3)).sum();
    assert_eq!(linear_charge_sum, 0);
    assert_eq!(cubic_charge_sum, 0);

    // Explicit model inventory: gravitational and dark-gauge terms only.
    // The empty portal list is a model choice, not a theorem about every EFT
    // operator that could be added in another model.
    let fields = ["Psi_d", "A_d", "phi_d", "Delta_d"];
    let vertices = ["gravity", "SU(2)_d gauge", "dark four-fermion", "dark six-fermion"];
    let sm_portals: [&str; 0] = [];
    let sm_labels = ["neutrino", "quark", "electron", "lepton", "color", "hypercharge"];
    let inventory_text = format!("{} {}", fields.join(" "), vertices.join(" ")).to_lowercase();
    assert!(sm_labels.iter().all(|label| !inventory_text.contains(label)));
    assert!(sm_portals.is_empty());

    // Dimensionless illustration: N(0)=1, cutoff=1, N(0)G=0.5.
    // No differential equation is solved here; the closed BCS solution is used.
    let density_of_states = 1.0_f64;
    let cutoff = 1.0_f64;
    let coupling = 0.5_f64;
    let gap = cutoff / (1.0 / (density_of_states * coupling)).sinh();
    let residual = (cutoff / gap).asinh() - 1.0 / (density_of_states * coupling);
    let root = (cutoff * cutoff + gap * gap).sqrt();
    let integral = 0.5 * (cutoff * root - cutoff * cutoff
        + gap * gap * ((cutoff + root) / gap).ln());
    let delta_omega = gap * gap / coupling - 2.0 * density_of_states * integral;
    assert!(residual.abs() < 1.0e-12);
    assert!(delta_omega < 0.0);

    println!("DS-G01 SU(2)_d adjoint Jacobi identity: PASS (all indices)");
    println!("DS-G02 Tr(T^a T^b)=2 delta_ab and C2(adj)=2: PASS");
    println!("DS-G03 <T1^a T2^a>=-2/3 each; broken-vector sum=-4/3: PASS");
    println!("DS-G04 adjoint generators and sample rotations preserve delta_AB: PASS");
    println!("DS-G05 C_LL tensor product delta_AB is antisymmetric: PASS");
    println!("DS-G07 adjoint-Higgs mass matrix diag(1,1,0); Z-dagger Z neutral, Z Z charged: PASS");
    println!("DS-G11 Hermitian commutators have the sign required by D=partial-i g A T: PASS");
    println!("DS-G12 neutral exchange has distinct Coulomb and massive-vector matrices: PASS");
    println!("DS-G08 anomaly parity: 2T(adj)={witten_index_per_weyl} (even), Dirac count={dirac_witten_count} (even)");
    println!("DS-G09 vectorlike residual U(1) cubic/gravitational anomaly sums: PASS");
    println!("DS-G10 selected model inventory has no SM matter or portal vertex: PASS");
    println!("DS-B01 illustrative BCS benchmark: Delta={gap:.12}, residual={residual:.3e}, Omega difference={delta_omega:.12}");
    println!("DS-B01 first quasiparticle threshold={gap:.12}; even two-quasiparticle threshold={:.12}", 2.0 * gap);
    println!("NOTICE: DS-B01 inputs are illustrative and dimensionless, not data or a prediction.");
}
