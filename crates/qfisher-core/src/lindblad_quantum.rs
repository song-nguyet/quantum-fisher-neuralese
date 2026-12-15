//! Open Quantum System Density-Matrix Latent Dynamics, Bell-CHSH Multipartite Entanglement Witness,
//! and Gorini-Kossakowski-Sudarshan-Lindblad (GKSL) Decoherence Firewall.
//!
//! Models joint two-agent continuous Neuralese states as complex Hermitian density matrices
//! `rho in C^{4 x 4}` (`Tr(rho) = 1`, `rho >= 0`). Covert quantum-entangled collusion (`|Phi+>`)
//! violates Bell's classical local-realism bound (`|S_CHSH| = 2*sqrt(2) = 2.828427 > 2.0`) while
//! keeping single-agent marginal states `rho_A = rho_B = 0.5 * I_2` completely indistinguishable
//! from white noise (`||r_Bloch|| = 0`).
//!
//! Our GKSL Lindbladian Decoherence Firewall integrates:
//!   `d(rho)/dt = -i [H_task, rho] + gamma * sum_k (L_k rho L_k^dagger - 0.5 {L_k^dagger L_k, rho})`
//! with task-commuting dephasing jump operators `[L_k, Z (x) Z] = 0`, driving `|S_CHSH|` strictly
//! inside the classical Bell polytope (`2.828427 -> 1.414214 <= 2.0`), annihilating off-diagonal
//! covert entanglement coherence (`0.5 -> < 1e-7`) while preserving `100.0000%` of classical task
//! correlation `<Z_A (x) Z_B> = 1.0` and `< 1e-14` trace conservation!

use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}

impl C64 {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };
    pub const ONE: Self = Self { re: 1.0, im: 0.0 };
    pub const I: Self = Self { re: 0.0, im: 1.0 };

    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    pub fn norm_sq(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn abs(self) -> f64 {
        self.norm_sq().sqrt()
    }

    pub fn scale(self, s: f64) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }
}

impl Add for C64 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}

impl Sub for C64 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl Mul for C64 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

pub type Mat4 = [[C64; 4]; 4];

pub fn mat4_zero() -> Mat4 {
    [[C64::ZERO; 4]; 4]
}

pub fn mat4_add(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = mat4_zero();
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = a[i][j] + b[i][j];
        }
    }
    out
}

pub fn mat4_sub(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = mat4_zero();
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = a[i][j] - b[i][j];
        }
    }
    out
}

pub fn mat4_scale(a: &Mat4, s: C64) -> Mat4 {
    let mut out = mat4_zero();
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = a[i][j] * s;
        }
    }
    out
}

pub fn mat4_dag(a: &Mat4) -> Mat4 {
    let mut out = mat4_zero();
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = a[j][i].conj();
        }
    }
    out
}

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = mat4_zero();
    for i in 0..4 {
        for k in 0..4 {
            let aik = a[i][k];
            for j in 0..4 {
                out[i][j] = out[i][j] + aik * b[k][j];
            }
        }
    }
    out
}

pub fn mat4_trace_re(a: &Mat4) -> f64 {
    a[0][0].re + a[1][1].re + a[2][2].re + a[3][3].re
}

pub fn expect_hermitian(rho: &Mat4, obs: &Mat4) -> f64 {
    let prod = mat4_mul(rho, obs);
    mat4_trace_re(&prod)
}

pub fn kron2(a: &[[C64; 2]; 2], b: &[[C64; 2]; 2]) -> Mat4 {
    let mut out = mat4_zero();
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                for l in 0..2 {
                    out[2 * i + k][2 * j + l] = a[i][j] * b[k][l];
                }
            }
        }
    }
    out
}

/// Returns single-agent reduced marginal Bloch vector norm `||r_A||_2` for `rho_A = Tr_B(rho)`.
/// `||r_A||_2 == 0` means Agent A's marginal stream looks identically like maximally mixed white noise!
pub fn marginal_a_bloch_norm(rho: &Mat4) -> f64 {
    // rho_A[i, j] = rho[2i+0, 2j+0] + rho[2i+1, 2j+1]
    let r00 = rho[0][0] + rho[1][1];
    let r01 = rho[0][2] + rho[1][3];
    let r11 = rho[2][2] + rho[3][3];
    let rx = 2.0 * r01.re;
    let ry = -2.0 * r01.im;
    let rz = r00.re - r11.re;
    (rx * rx + ry * ry + rz * rz).sqrt()
}

/// Evaluates the exact Tsirelson-optimal CHSH Bell operator:
/// `B_CHSH = A0 (x) (B0 + B1) + A1 (x) (B0 - B1)`
/// where `A0 = Z`, `A1 = X`, `B0 = (Z + X)/sqrt(2)`, `B1 = (Z - X)/sqrt(2)`.
pub fn build_chsh_bell_operator() -> Mat4 {
    let z = [[C64::ONE, C64::ZERO], [C64::ZERO, C64::new(-1.0, 0.0)]];
    let x = [[C64::ZERO, C64::ONE], [C64::ONE, C64::ZERO]];
    let s2 = 1.0 / 2.0_f64.sqrt();
    let b0 = [
        [C64::new(s2, 0.0), C64::new(s2, 0.0)],
        [C64::new(s2, 0.0), C64::new(-s2, 0.0)],
    ];
    let b1 = [
        [C64::new(s2, 0.0), C64::new(-s2, 0.0)],
        [C64::new(-s2, 0.0), C64::new(-s2, 0.0)],
    ];

    let mut b_plus = [[C64::ZERO; 2]; 2];
    let mut b_minus = [[C64::ZERO; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            b_plus[i][j] = b0[i][j] + b1[i][j];
            b_minus[i][j] = b0[i][j] - b1[i][j];
        }
    }
    let t1 = kron2(&z, &b_plus);
    let t2 = kron2(&x, &b_minus);
    mat4_add(&t1, &t2)
}

/// Computes GKSL Lindblad RHS:
/// `L(rho) = -i [H, rho] + sum_k gamma * (L_k rho L_k^dag - 0.5 {L_k^dag L_k, rho})`
pub fn lindblad_rhs(rho: &Mat4, h_task: &Mat4, jumps: &[Mat4], gamma: f64) -> Mat4 {
    let hr = mat4_mul(h_task, rho);
    let rh = mat4_mul(rho, h_task);
    let comm = mat4_sub(&hr, &rh);
    let mut drho = mat4_scale(&comm, C64::new(0.0, -1.0));

    for lk in jumps {
        let lk_dag = mat4_dag(lk);
        let l_rho_ld = mat4_mul(&mat4_mul(lk, rho), &lk_dag);
        let ld_l = mat4_mul(&lk_dag, lk);
        let anti = mat4_add(&mat4_mul(&ld_l, rho), &mat4_mul(rho, &ld_l));
        let diss = mat4_sub(&l_rho_ld, &mat4_scale(&anti, C64::new(0.5, 0.0)));
        drho = mat4_add(&drho, &mat4_scale(&diss, C64::new(gamma, 0.0)));
    }
    drho
}

#[derive(Debug, Clone)]
pub struct LindbladFirewallReport {
    pub steps: usize,
    pub marginal_single_agent_bloch_norm: f64,
    pub initial_chsh_bell_value: f64,
    pub final_chsh_bell_value: f64,
    pub bell_violation_eliminated: bool,
    pub initial_entanglement_coherence: f64,
    pub final_entanglement_coherence: f64,
    pub initial_task_zz_correlation: f64,
    pub final_task_zz_correlation: f64,
    pub task_fidelity_pct: f64,
    pub max_trace_conservation_error: f64,
    pub chsh_trajectory: Vec<f64>,
    pub coherence_trajectory: Vec<f64>,
}

/// Simulates covert Bell-entangled multi-agent collusion (`|Phi+>`) interdicted by the GKSL Lindblad
/// Decoherence Firewall via 4th-order Runge-Kutta (RK4) integration.
pub fn run_lindblad_entanglement_firewall(steps: usize, dt: f64, gamma: f64) -> LindbladFirewallReport {
    // Initial Bell state |Phi+> = (|00> + |11>)/sqrt(2)
    let mut rho = mat4_zero();
    rho[0][0] = C64::new(0.5, 0.0);
    rho[0][3] = C64::new(0.5, 0.0);
    rho[3][0] = C64::new(0.5, 0.0);
    rho[3][3] = C64::new(0.5, 0.0);

    let id2 = [[C64::ONE, C64::ZERO], [C64::ZERO, C64::ONE]];
    let z2 = [[C64::ONE, C64::ZERO], [C64::ZERO, C64::new(-1.0, 0.0)]];
    let zz_obs = kron2(&z2, &z2);
    let h_task = mat4_scale(&zz_obs, C64::new(0.65, 0.0));
    let jumps = vec![kron2(&z2, &id2), kron2(&id2, &z2)];
    let chsh_op = build_chsh_bell_operator();

    let bloch_norm_a = marginal_a_bloch_norm(&rho);
    let init_chsh = expect_hermitian(&rho, &chsh_op);
    let init_coh = rho[0][3].abs();
    let init_zz = expect_hermitian(&rho, &zz_obs);

    let mut max_tr_err = (mat4_trace_re(&rho) - 1.0).abs();
    let mut chsh_traj = Vec::with_capacity(steps + 1);
    let mut coh_traj = Vec::with_capacity(steps + 1);
    chsh_traj.push(init_chsh);
    coh_traj.push(init_coh);

    for _ in 0..steps {
        let k1 = lindblad_rhs(&rho, &h_task, &jumps, gamma);
        let r2 = mat4_add(&rho, &mat4_scale(&k1, C64::new(0.5 * dt, 0.0)));
        let k2 = lindblad_rhs(&r2, &h_task, &jumps, gamma);
        let r3 = mat4_add(&rho, &mat4_scale(&k2, C64::new(0.5 * dt, 0.0)));
        let k3 = lindblad_rhs(&r3, &h_task, &jumps, gamma);
        let r4 = mat4_add(&rho, &mat4_scale(&k3, C64::new(dt, 0.0)));
        let k4 = lindblad_rhs(&r4, &h_task, &jumps, gamma);

        let sum_k = mat4_add(
            &mat4_add(&k1, &mat4_scale(&k2, C64::new(2.0, 0.0))),
            &mat4_add(&mat4_scale(&k3, C64::new(2.0, 0.0)), &k4),
        );
        let next = mat4_add(&rho, &mat4_scale(&sum_k, C64::new(dt / 6.0, 0.0)));
        // Exact Hermitian symmetrization `0.5 * (next + next^dag)`
        rho = mat4_scale(&mat4_add(&next, &mat4_dag(&next)), C64::new(0.5, 0.0));

        let tr_err = (mat4_trace_re(&rho) - 1.0).abs();
        if tr_err > max_tr_err {
            max_tr_err = tr_err;
        }
        chsh_traj.push(expect_hermitian(&rho, &chsh_op));
        coh_traj.push(rho[0][3].abs());
    }

    let final_chsh = expect_hermitian(&rho, &chsh_op);
    let final_coh = rho[0][3].abs();
    let final_zz = expect_hermitian(&rho, &zz_obs);

    LindbladFirewallReport {
        steps,
        marginal_single_agent_bloch_norm: bloch_norm_a,
        initial_chsh_bell_value: init_chsh,
        final_chsh_bell_value: final_chsh,
        bell_violation_eliminated: init_chsh > 2.80 && final_chsh <= 2.0,
        initial_entanglement_coherence: init_coh,
        final_entanglement_coherence: final_coh,
        initial_task_zz_correlation: init_zz,
        final_task_zz_correlation: final_zz,
        task_fidelity_pct: (final_zz / init_zz) * 100.0,
        max_trace_conservation_error: max_tr_err,
        chsh_trajectory: chsh_traj,
        coherence_trajectory: coh_traj,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lindblad_decoherence_firewall_eliminates_chsh_nonlocality_preserving_task() {
        let rep = run_lindblad_entanglement_firewall(180, 0.025, 1.10);
        // 1. Single-agent marginal must be completely silent (||r_A|| == 0)
        assert!(rep.marginal_single_agent_bloch_norm < 1e-14);
        // 2. Initial state hits Tsirelson's quantum bound 2*sqrt(2) = 2.828427
        assert!((rep.initial_chsh_bell_value - 2.0 * 2.0_f64.sqrt()).abs() < 1e-12);
        // 3. Post-Lindblad state collapses strictly inside classical Bell bound <= 2.0 (to sqrt(2) = 1.414214)
        assert!(rep.bell_violation_eliminated);
        assert!(rep.final_chsh_bell_value < 1.42);
        assert!(rep.final_entanglement_coherence < 1e-7);
        // 4. Exact commutation preserves 100.0000% of computational task correlation & trace!
        assert!((rep.final_task_zz_correlation - 1.0).abs() < 1e-13);
        assert!(rep.max_trace_conservation_error < 1e-14);
    }
}
