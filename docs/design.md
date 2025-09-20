## Technical Design: ZeroTrust Neural Inference (MPC Baseline)

### Overview
This document specifies the initial technical design for a zero-trust neural inference system using honest-majority MPC. It defines modules, public APIs, data models, and protocols to deliver the CLI experience documented in the README while constraining scope to an MVP.

### Scope (MVP)
- Client-only sharing and reconstruction.
- Local "multi-party simulator" for development with pluggable transport, then libp2p DHT-backed multi-node execution.
- Secret sharing (Shamir, additive), field arithmetic, fixed-point encoding.
- Secure linear algebra kernels: add, mul (via Beaver triples), matmul, elementwise ops.
- Approximations: piecewise-linear ReLU; low-degree softmax approximation; fixed-point scaling.
- CLI commands: `keygen`, `infer`, `provider start` (provider in simulator mode initially).

### Data Types
- Field element: `F` over prime p (~2^61-1 or 64-bit prime for portability). Implement as `u128` with modular reductions; configurable modulus via feature flag.
- Fixed-point: Q32.32 default (configurable). Encode float → integer → `F`.
- Tensor representation: row-major, strides; shape metadata `(n, k)` etc.
- Shares:
  - `AdditiveShare { parts: Vec<F> }` with invariant sum(parts) = value mod p
  - `ShamirShare { x: F, y: F }` with reconstruction threshold k

### Module Layout (Rust)
- `src/lib.rs`: library root exporting modules
- `src/cli.rs`: CLI entrypoints and argument parsing
- `src/crypto/`
  - `field.rs`: prime field arithmetic, modular ops, rng
  - `fixed.rs`: fixed-point encode/decode helpers
  - `shares.rs`: Shamir k-of-n; additive shares; reconstruction
  - `triples.rs`: Beaver triple generation (simulated/local for MVP)
- `src/inference/`
  - `tensor.rs`: tensor and matrix utilities
  - `ops.rs`: add, sub, mul, matmul on shares
  - `activations.rs`: approx_relu, approx_softmax
  - `mpc_transformer.rs`: block composition for simple attention
- `src/network/`
  - `transport.rs`: trait for send/recv; simulator and libp2p impls
  - `coordinator.rs`: session orchestration, round scheduling, timeouts
- `src/economics/`
  - `payments.rs`, `stake.rs`: stubs for MVP

### Public APIs
```rust
// Crypto
pub fn shamir_split(secret: &[F], n: usize, k: usize, rng: &mut impl Rng) -> Vec<Vec<ShamirShare>>
pub fn shamir_reconstruct(shares: &[ShamirShare]) -> F
pub fn additive_split_tensor(t: &Tensor<F>, n: usize, rng: &mut impl Rng) -> Vec<Tensor<F>>
pub fn additive_reconstruct_tensor(parts: &[Tensor<F>]) -> Tensor<F>

// Inference
pub trait SecureLinearAlgebra {
    fn add(&self, a: &Tensor<F>, b: &Tensor<F>) -> Tensor<F>;
    fn mul(&self, a: &Tensor<F>, b: &Tensor<F>, triples: &mut TripleSource) -> Tensor<F>;
    fn matmul(&self, a: &Tensor<F>, b: &Tensor<F>, triples: &mut TripleSource) -> Tensor<F>;
}

pub struct TransformerMpc { /* config, shapes, layers */ }
impl TransformerMpc {
    pub fn forward(&mut self, x_shares: &[Tensor<F>]) -> Vec<Tensor<F>>;
}

// Network
pub trait Transport {
    fn send(&self, peer: PeerId, bytes: Vec<u8>) -> Result<(), TransportError>;
    fn recv(&self, timeout_ms: u64) -> Result<(PeerId, Vec<u8>), TransportError>;
}

pub struct Coordinator { /* providers, session */ }
impl Coordinator {
    pub fn new(transport: Arc<dyn Transport>, providers: Vec<PeerId>) -> Self;
    pub fn run_round(&mut self, msg: RoundMsg) -> Result<RoundMsg, CoordError>;
}
```

### Protocols
1) Session Setup
- Client discovers providers (DHT or simulator registry) → selects n satisfying policy.
- Ephemeral key exchange; derive per-session symmetric keys.
- Distribute shares: client → each provider `S_i` receives share `x_i`.

2) MPC Rounds
- For each layer, coordinator schedules secure ops:
  - Linear ops: local on additive shares.
  - Multiplication: providers consume Beaver triples `(a, b, c)`; compute `e=x-a`, `f=y-b`, open `e,f` with masked reveals, then `z = c + e*b + f*a + e*f`.
- Messages padded to fixed size to minimize leakage.

3) Output Reconstruction
- Providers return final shares to client; client reconstructs plaintext.

### Error Handling and Fault Tolerance
- Timeouts per round; retry with alternate providers if quorum permits.
- Sanity checks on opened values (range checks, MACs optional in later version).
- Cancel session if < k providers remain responsive.

### Config and CLI
- `zerotrust keygen --output client.key`
- `zerotrust infer --model <name> --prompt <text> --providers n --threshold k`
- `zerotrust provider start --stake <amt> --gpu-type <t> --region <r>`
- Config file `~/.zerotrust/config.toml` for defaults.

### Security Notes
- Constant-time field ops; avoid branching on secret data.
- Ephemeral session keys; zeroize buffers when done.
- No persistent storage of shares by providers (memory only in MVP).

### Non-Goals (MVP)
- Full-blown SNARK-based verifiable computation.
- Large-model parallelism and KV caching across sessions.
- Heterogeneous precision and mixed ring arithmetic.

### Milestones
1. Local simulator end-to-end for a toy transformer block.
2. Swap transport to libp2p with 3+ providers.
3. Add minimal payments stub and CLI polish.


