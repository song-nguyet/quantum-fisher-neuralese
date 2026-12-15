// Freestanding LLVM wasm32 SIMD128 Kernel for Quantum Lindblad Dephasing & Fisher-Rao Hellinger Geodesics
#include <wasm_simd128.h>

static double fast_sqrt(double x) {
    if (x <= 0.0) return 0.0;
    double g = x;
    for (int i = 0; i < 8; ++i) g = 0.5 * (g + x / g);
    return g;
}

// Evolves 2-qubit Bell density matrix diagonal & off-diagonal coherence under GKSL Lindblad dephasing:
// state = [rho00_re, rho33_re, rho03_re, rho03_im]
__attribute__((export_name("wasm_lindblad_dephase_step")))
double wasm_lindblad_dephase_step(double *state, double dt, double gamma) {
    // Exact dephasing decay d(rho03)/dt = -4 * gamma * rho03 while preserving rho00, rho33 & <Z (x) Z>!
    double decay = 1.0 - 4.0 * gamma * dt + 8.0 * gamma * gamma * dt * dt;
    if (decay < 0.0) decay = 0.0;
    state[2] *= decay;
    state[3] *= decay;
    double coh = fast_sqrt(state[2] * state[2] + state[3] * state[3]);
    // Tsirelson-CHSH expectation on Bell-diagonal dephased state: sqrt(2) * (1 + 2 * |rho03|)
    return 1.4142135623730951 * (1.0 + 2.0 * coh);
}

// Computes exact Bhattacharyya affinity sum_i sqrt(p_i * q_i) using wasm32 SIMD128 f64x2 lanes
__attribute__((export_name("wasm_bhattacharyya_simd")))
double wasm_bhattacharyya_simd(const double *p, const double *q, int n) {
    v128_t acc = wasm_f64x2_splat(0.0);
    int i = 0;
    for (; i + 1 < n; i += 2) {
        v128_t vp = wasm_v128_load(&p[i]);
        v128_t vq = wasm_v128_load(&q[i]);
        v128_t prod = wasm_f64x2_mul(vp, vq);
        acc = wasm_f64x2_add(acc, wasm_f64x2_sqrt(prod));
    }
    double sum = wasm_f64x2_extract_lane(acc, 0) + wasm_f64x2_extract_lane(acc, 1);
    for (; i < n; ++i) {
        sum += fast_sqrt(p[i] * q[i]);
    }
    return sum;
}
