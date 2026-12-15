# 参考文献

この解説と作品が使った資料。講義資料ではなく、元の論文・規格・記録を挙げる。
図は、gubsheep の記事に掲載された図（Szabo 1997 の二つのモデル、The mathematical computer、Universal Cryptographic Adapter）を、出典を示して引用している。

## 出発点

- Nick Szabo, "The God Protocols", 1997.
- gubsheep, "Programmable Cryptography (Part 1)", 0xPARC, 2024. https://0xparc.org/blog/programmable-cryptography-1
- Justin Glibert, "The Universal Cryptographic Adapter", Devcon 7 keynote, 2024. https://archive.devcon.org/devcon-7/keynote-the-universal-cryptographic-adapter

## 署名・証明・ゼロ知識性

- S. Goldwasser, S. Micali, C. Rackoff, "The Knowledge Complexity of Interactive Proof Systems", STOC 1985.
- A. Fiat, A. Shamir, "How to Prove Yourself: Practical Solutions to Identification and Signature Problems", CRYPTO 1986.
- R. Merkle, "A Digital Signature Based on a Conventional Encryption Function", CRYPTO 1987.
- J. Groth, "On the Size of Pairing-based Non-interactive Arguments", EUROCRYPT 2016.
- A. Gabizon, Z. Williamson, "plookup: A simplified polynomial protocol for lookup tables", ePrint 2020/315.
- C. Komlo, I. Goldberg, "FROST: Flexible Round-Optimized Schnorr Threshold Signatures", SAC 2020（ePrint 2020/852）.
- S. Agrawal ほか, "PASTA: PASsword-based Threshold Authentication", CCS 2018.
- B. Laurie, A. Langley, E. Kasper, RFC 6962 "Certificate Transparency", 2013.

## MPC・FHE

- A. Shamir, "How to Share a Secret", Communications of the ACM, 1979.
- A. Yao, "How to Generate and Exchange Secrets", FOCS 1986.
- O. Goldreich, S. Micali, A. Wigderson, "How to Play Any Mental Game", STOC 1987.
- R. Canetti, "Security and Composition of Multiparty Cryptographic Protocols", Journal of Cryptology, 2000.
- C. Gentry, "Fully Homomorphic Encryption Using Ideal Lattices", STOC 2009.
- G. Asharov ほか, "Multiparty Computation with Low Communication, Computation and Interaction via Threshold FHE", EUROCRYPT 2012.
- A. Ozdemir, D. Boneh, "Experimenting with Collaborative zk-SNARKs: Zero-Knowledge Proofs for Distributed Secrets", USENIX Security 2022.
- C. Knabenhans, A. Viand, A. Merino-Gallardo, A. Hithnawi, "vFHE: Verifiable Fully Homomorphic Encryption", WAHC 2024. https://pps-lab.com/publications/VFHE/

## 実装の道具

- J. Bruestle ほか, "RISC Zero zkVM: Scalable, Transparent Arguments of RISC-V Integrity", 2023.
- M. Bellés-Muñoz ほか, "Circom: A Circuit Description Language for Building Zero-Knowledge Applications", IEEE TDSC, 2023.
- leanEthereum/leanMultisig（leanVM）, commit ee8618e.
- L. de Moura, S. Ullrich, "The Lean 4 Theorem Prover and Programming Language", CADE 2021.

## 実例・測定

- CVE-2026-54496 / GHSA-ww9q-8r59-xv46（Zcash Orchard の halo2 回路の制約漏れ）, 2026.
- V. Nikolaenko ほか, "Powers-of-Tau to the People: Decentralizing Setup Ceremonies", ACNS 2024.
- Z. Wang ほか, "On How Zero-Knowledge Proof Blockchain Mixers Improve, and Worsen User Privacy", WWW 2023.

## 思考モデルを借りた研究

- Kekatos ほか, "Sound Distributed Runtime Verification under Incomplete Evidence", arXiv:2611.32868（定理 3.1、系 3.2）.
- Philipp, "Zero-Trust Formal Methods", arXiv:2611.28704.
- Acar, Goldweber, "Safe Autoformalization", arXiv:2611.31571.
- Clark, Katz, "FOL-Proof", arXiv:2611.33078.
- Sistla ほか, "Tether", arXiv:2611.25599.
- 今村, "Attestable Audit", arXiv:2610.04480（HASP 2026）.
- Nyx Foundation, Verity（公開リポジトリ）／「証明を実装に落とし込む５つの方法」Qiita、2026-12-07.
- C2PA Technical Specification 2.2.
- JPYC-bokin 規格（ars 0.1）.

## 前の作品と、これまでの研究活動

- Sumi（全国情報教育コンテスト 愛知県大会・優秀賞）.
- Lean4まるみえ、Lean4SemanticBench.
