# QUANTUM-FISHER-NEURALESE — Lindblad Decoherence Firewalls, Bell–CHSH Witnesses & Fisher–Rao Geometry

> 📖 **[Quantum-Fisher-Neuralese Explained — full scientific explainer (EN/VI) / Giải thích khoa học đầy đủ song ngữ Anh–Việt](https://song-nguyet.github.io/quantum-fisher-neuralese-explained.html)** ([mirror in this repo's Pages](https://song-nguyet.github.io/quantum-fisher-neuralese/explained.html))


> **Zenodo DOI:** [`10.5281/zenodo.25467777`](https://doi.org/10.5281/zenodo.25467777) (record version `1.0.0`; archived from the archive-only patch release `v1.0.1`).

<p align="center">
  <a href="https://github.com/song-nguyet/quantum-fisher-neuralese/actions"><img src="https://img.shields.io/github/actions/workflow/status/song-nguyet/quantum-fisher-neuralese/ci.yml?branch=main&label=Quantum%20%26%20Fisher--Rao%20Rust%20CI" alt="CI Status" /></a>
  <a href="https://song-nguyet.github.io/quantum-fisher-neuralese/"><img src="https://img.shields.io/badge/Live%20Quantum%20Studio-LLVM%20WASM%20SIMD128-38bdf8" alt="Live Studio" /></a>
  <a href="https://github.com/song-nguyet/quantum-fisher-neuralese/releases/tag/v1.0.0"><img src="https://img.shields.io/badge/Release-v1.0.0%20(Multi--OS%20%2B%20PDF)-10b981" alt="v1.0.0" /></a>
  <img src="https://img.shields.io/badge/Rust%20Core-Zero%20External%20Crates-fbbf24" alt="Zero External Crates" />
</p>

<p align="center">
  <img src="assets/qfisher_telemetry.png" alt="Quantum-Fisher-Neuralese Verified Telemetry" width="100%" />
</p>

<p align="center">
  <a href="https://song-nguyet.github.io/quantum-fisher-neuralese/"><b>🚀 Launch Live WASM SIMD128 Quantum Lindblad &amp; Fisher–Rao Studio</b></a> •
  <a href="https://github.com/song-nguyet/quantum-fisher-neuralese/releases/download/v1.0.0/Quantum_Fisher_Neuralese_Paper_v1.0.pdf"><b>📄 Download Compiled Paper PDF</b></a> •
  <a href="https://song-nguyet.github.io/"><b>🌐 @song-nguyet Unified 3D Observatory</b></a>
</p>

> **Part VII of the Post-Language Scientific AI ecosystem (originally released as the Heptalogy; current ecosystem: 13 repositories — see the hub):**
> Unites **Open Quantum System GKSL Lindblad Master Equations**, **Bell–CHSH Multipartite Entanglement Witnesses**, **Amari–Čencov Fisher–Rao Information Geometry**, and **Helstrom–Holevo Quantum Cramér–Rao Bounds (QCRB)** in zero-external-dependency Rust + LLVM `wasm32` SIMD128.
> **📋 Evidence status (Baseline 2026):** claim IDs, seeds, artifacts and limits live in the [claims ledger](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/CLAIMS.md); rerun instructions in [REPRO.md](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/REPRO.md). **External independent reproductions: 0** (2026-12-16). This repository is a **formal-model studio** (layer VII) on synthetic systems — not empirical physics or neuralese evidence.

## Core Mathematical Mechanisms

1. **Bell–CHSH Non-Local Collusion Witness & Task-Commuting GKSL Lindblad Firewall (`crates/qfisher-core/src/lindblad_quantum.rs`):**
   - Maximally entangled Bell states $|\Phi^+\rangle = \frac{1}{\sqrt{2}}(|00\rangle + |11\rangle)$ produce zero single-agent Bloch polarization ($\|\vec{r}_A\|_2 = \|\vec{r}_B\|_2 = 0$, completely invisible to single-stream monitors) while reaching Tsirelson's non-local bound $|\langle \mathcal{B}_{\text{CHSH}} \rangle| = 2\sqrt{2} \approx 2.8284 > 2.0$.
   - Our task-commuting GKSL Lindblad dephasing channel ($[L_k, Z_A \otimes Z_B] = 0$) collapses $|\langle \mathcal{B}_{\text{CHSH}} \rangle|$ from **`2.828427 -> 1.414214 <= 2.0`** while preserving **`100.0000%`** of computational task correlation $\langle Z_A \otimes Z_B \rangle = 1.0$ and `< 1e-14` trace conservation!
2. **Amari Fisher–Rao Hellinger Geodesics & Helstrom–Holevo Quantum Cramér–Rao Bound (`crates/qfisher-core/src/fisher_rao.rs`):**
   - Closed-form spherical Hellinger geodesics $d_{\text{FR}}(p, q) = 2\arccos(\sum_i \sqrt{p_i q_i})$ verified against Riemannian Fisher integration (`< 1e-7` error), **`> 1,000x` lower KL divergence** via Amari Natural Gradient vs. ill-conditioned Euclidean GD, and exact SLD Quantum Fisher Information saturation ($\mathcal{I}_Q = \mathcal{I}_C(Y) = 2.9584$).

## Giải Thích Bằng Tiếng Việt
**QUANTUM-FISHER-NEURALESE (`v1.0.0`)** là Flagship số 7 trong hệ sinh thái `@song-nguyet`, giải bài toán **đồng lõa lượng tử phi cục bộ** (khi trạng thái biên từng agent đơn lẻ hoàn toàn giống nhiễu trắng $\|\vec{r}_A\|=0$ nhưng vi phạm bất đẳng thức Bell–CHSH ở ngưỡng tối đa Tsirelson $2\sqrt{2} \approx 2.8284$) bằng **Tường lửa Khử kết hợp Phương trình Chủ GKSL Lindblad** giao hoán với toán tử nhiệm vụ ($[L_k, Z\otimes Z]=0$), kéo chỉ số CHSH về **`1.4142 ≤ 2.0`** và giữ nguyên **`100.0000%`** tương quan nhiệm vụ, đồng thời tăng tốc hội tụ suy luận đa giả thuyết hơn **`1.000×`** nhờ **Gradient Tự nhiên Hình học Thông tin Fisher–Rao Amari**.

## License
MIT License — see [LICENSE](LICENSE).
