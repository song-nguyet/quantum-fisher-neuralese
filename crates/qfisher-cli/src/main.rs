use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use qfisher_core::fisher_rao::{run_fisher_rao_and_qcrb_benchmark, NATURAL_GRADIENT_KL_FLOOR};
use qfisher_core::lindblad_quantum::run_lindblad_entanglement_firewall;

fn run_verification(out_dir: PathBuf) -> Result<(), String> {
    let t0 = Instant::now();
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let lind = run_lindblad_entanglement_firewall(180, 0.025, 1.10);
    let fr = run_fisher_rao_and_qcrb_benchmark();
    let ms = t0.elapsed().as_secs_f64() * 1000.0;

    let report = format!(
        "{{\n  \"engine\": \"QUANTUM-FISHER-NEURALESE v1.0.0 Zero-Dependency Rust Quantum Density-Matrix & Information Geometry Core\",\n  \"runtime_ms\": {:.2},\n  \"claim_scope\": \"synthetic_bell_rk4_fixed_chsh_and_analytical_qubit_fisher\",\n  \"lindblad_quantum_decoherence_firewall\": {{\n    \"rk4_steps\": {},\n    \"single_agent_marginal_bloch_norm\": {:.14},\n    \"initial_chsh_bell_parameter\": {:.6},\n    \"final_chsh_bell_parameter\": {:.6},\n    \"bell_nonlocality_eliminated\": {},\n    \"initial_entanglement_coherence\": {:.6},\n    \"final_entanglement_coherence\": {:.10},\n    \"task_zz_correlation_fidelity_pct\": {:.4},\n    \"max_trace_conservation_error\": {:.15}\n  }},\n  \"amari_fisher_rao_and_qcrb\": {{\n    \"simplex_dim\": {},\n    \"closed_form_fisher_rao_distance\": {:.8},\n    \"integrated_riemannian_arc_length\": {:.8},\n    \"geodesic_isometry_error\": {:.10},\n    \"optimization_steps\": {},\n    \"euclidean_gd_final_kl\": {:.8},\n    \"amari_natural_grad_final_kl\": {:.10e},\n    \"natural_gradient_kl_denominator_floor\": {:e},\n    \"natural_gradient_precision_gain_x\": {:.2},\n    \"quantum_fisher_info_sld\": {:.6},\n    \"optimal_pauli_y_classical_fisher\": {:.6},\n    \"suboptimal_pauli_x_classical_fisher\": {:.6},\n    \"helstrom_holevo_qcrb_saturated\": {}\n  }}\n}}\n",
        ms,
        lind.steps,
        lind.marginal_single_agent_bloch_norm,
        lind.initial_chsh_bell_value,
        lind.final_chsh_bell_value,
        lind.bell_violation_eliminated,
        lind.initial_entanglement_coherence,
        lind.final_entanglement_coherence,
        lind.task_fidelity_pct,
        lind.max_trace_conservation_error,
        fr.simplex_dim,
        fr.closed_form_fisher_rao_distance,
        fr.integrated_riemannian_arc_length,
        fr.geodesic_isometry_error,
        fr.optimization_steps,
        fr.euclidean_gd_final_kl,
        fr.amari_natural_grad_final_kl,
        NATURAL_GRADIENT_KL_FLOOR,
        fr.natural_gradient_precision_gain_x,
        fr.quantum_fisher_info_sld,
        fr.optimal_pauli_y_classical_fisher,
        fr.suboptimal_pauli_x_classical_fisher,
        fr.qcrb_saturated_by_optimal_measurement
    );

    fs::write(out_dir.join("qfisher_telemetry.json"), &report).map_err(|e| e.to_string())?;
    println!("{report}");
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let dir = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("artifacts"));
    if let Err(e) = run_verification(dir) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
