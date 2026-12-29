# QUANTUM-FISHER-NEURALESE — Bell-State Dephasing & Fisher–Rao Benchmarks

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
   - The initial Bell state has maximally mixed marginals and a value of $2\sqrt{2}$ for the selected CHSH operator.
   - The fixed `4 × 4` Bell-state simulation uses 180 RK4 steps. The selected CHSH expectation falls from `2.828427` to `1.414214` while the measured $Z\otimes Z$ correlation stays at `1.0`. This is a result for one observable and one witness; it does not certify Bell locality or system security.
2. **Amari Fisher–Rao Hellinger Geodesics & Helstrom–Holevo Quantum Cramér–Rao Bound (`crates/qfisher-core/src/fisher_rao.rs`):**
   - On the configured eight-category benchmark, the final natural-gradient KL reaches the `1e-16` reporting floor after 85 steps. The KL ratio uses that floor and is not a speedup. QFI and classical Fisher values are evaluated from closed-form equatorial qubit formulas; the code does not solve a general SLD system.

## Giải Thích Bằng Tiếng Việt
**QUANTUM-FISHER-NEURALESE** mô phỏng khử kết hợp trạng thái Bell và so sánh hai cách tối ưu trên dữ liệu tổng hợp. CHSH là giá trị của một phép đo đã chọn; tỷ số KL dùng ngưỡng số `1e-16`.

## License
MIT License — see [LICENSE](LICENSE).
