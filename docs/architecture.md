## Architectural Approaches for Zero-Trust Neural Inference

### Goals and Constraints
- **Zero trust**: No single compute provider can learn inputs, outputs, model weights, or usage patterns.
- **Honest majority**: Security holds when fewer than half of providers are malicious.
- **Verifiability baseline**: At minimum, detect gross misbehavior; stronger proofs can be added later.
- **Pragmatic performance**: Accept 100–1000x slowdown vs plaintext, keep latency under ~5 minutes for medium prompts.
- **Composable**: Pluggable crypto backends; separable network/economic layers.

### Candidate Approaches

1) Pure Multi-Party Computation (MPC)
- Secret-share inputs and model weights across n providers; compute on shares.
- Protocol families:
  - **Shamir/Polynomial** sharing for threshold k-of-n reconstruction.
  - **Additive sharing** for linear ops with low overhead.
  - **Preprocessing (Beaver triples)** for efficient secure multiplications.
- Pros: Strong privacy with honest-majority; mature literature; good for linear algebra.
- Cons: Round trips and communication-heavy; non-linear activations require approximations.

2) Homomorphic Encryption (HE)
- Single provider computes on ciphertexts.
- Pros: Simpler coordination, single executor.
- Cons: Orders of magnitude slower for large models; limited by supported ops; key management complexity.

3) Trusted Execution Environments (TEE)
- Run plaintext inference in enclaves (SGX/SEV/TDX). Network-level anonymity still required.
- Pros: Near-native performance; simpler software stack.
- Cons: Side-channel risks; trust in hardware vendors; attestation complexity.

4) Hybrid (MPC + TEE)
- Use MPC for most sensitive components (e.g., prompts) and TEEs for heavy compute or stateful caching.
- Pros: Tunable performance/privacy trade-off.
- Cons: Added system complexity; mixed trust model.

### Recommended Baseline
- Start with **honest-majority MPC**:
  - Inputs: Shamir k-of-n over a large prime field.
  - Linear algebra: additive sharing modulo prime, batched for tensors.
  - Multiplication: Beaver triples generated via offline preprocessing (initially simulated locally; later via MPC or distributed triple providers).
  - Activations: polynomial or piecewise-linear approximations for ReLU/softmax; avoid divisions in the critical path.
  - Attention: secure matmul + masked softmax approximation; chunked sequence processing.
  - Reconstruction strictly client-side.

### System Decomposition
- Crypto Engine (`src/crypto/`): secret sharing, field ops, triple generation, tensor adapters.
- Inference (`src/inference/`): secure kernels (matmul, add, mul), layer blocks, attention.
- Network (`src/network/`): provider discovery (DHT), session setup, message routing, timeouts, retries.
- Coordination (`src/network/coordinator.rs`): MPC round orchestration, quorum, byzantine handling.
- Economics (`src/economics/`): staking, payments, basic slashing/reputation hooks.
- CLI (`src/cli.rs`): `keygen`, `infer`, `provider start` user entry points.

### Data Flow (Happy Path)
1. Client loads model manifest and provider policy (n, k, regions, stake).
2. Client secret-shares the prompt (and optional adapter weights) → n shares.
3. Coordinator establishes a session with n providers (anonymous transport), exchanges ephemeral keys.
4. Providers run MPC rounds per layer; linear ops on additive shares; multiplies via triples.
5. Final share of output returned to client; client reconstructs plaintext response.
6. Payments released on delivery; basic correctness checks applied.

### Security Considerations
- Provider collusion bounded by honest majority; rotate providers across sessions.
- Metadata minimization: fixed-size message padding, batched rounds, cover traffic where practical.
- Key hygiene: per-session ephemeral keys; encrypt-at-rest disabled for providers.
- Side-channels: constant-time crypto primitives; avoid data-dependent branching in critical kernels.

### Performance Strategies
- Operator fusion for linear blocks to reduce rounds.
- Quantization to smaller rings/fields (e.g., 16–32 bit fixed-point) where accuracy permits.
- Chunked attention windows; KV caching with re-masking.
- Pipelining across layers and batching multiple tokens.

### Alternatives and Migration Paths
- Swap crypto backend to HE for single-provider environments.
- Offer TEE mode as a performance switch with weaker trust guarantees.
- Optional verifiable computation layer (SNARKs) on selected kernels later.

### Initial Scope Boundaries
- Target small/medium models and short prompts first.
- Simulator path for MPC to validate APIs prior to full distributed execution.


