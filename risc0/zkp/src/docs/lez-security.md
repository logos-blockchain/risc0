# LEZ succinct receipt security

The fork targets 100 bits of classical security for an accepted LEZ private transaction. The quantitative results below are conditional. The outstanding soundness reductions and the zero-knowledge proof are release criteria.

## Statement and acceptance

The reference application is LEZ commit `c0f9197e6a6e0e1b5bb90012cdde18ed6d3b7745`. Its node reconstructs the journal from the public execution context and the proven execution. With development mode off it accepts a Borsh-encoded succinct receipt with a pruned claim, verifies the expected guest image ID, and authenticates the journal. The standalone `proof_verdict::judge` uses an empty verifier context with the default suites and the default succinct parameters. The LEZ prover requests `ProverOpts::succinct()` and prunes the claim before serialization. See `lee/state_machine/src/privacy_preserving_transaction/circuit/mod.rs` and `lee/proof_verdict/src/lib.rs` in that revision.

The default control tree authorizes RV32IM lifts at heights 14 through 22 inclusive and the listed recursion predicates. A custom root can authorize lifts through height 24. The LEZ consumer registers Poseidon2, SHA-256 and BLAKE2b. The default control root requires Poseidon2. For every root, including custom roots, the verifier requires height 19 for the terminal identity wrap and height 20 for every other control ID. It checks the exact eight-sibling path, the control ID at the indicated index in its compiled allowlist, the root computed from the path, and the control ID committed by the seal. The transfer guest also embeds a separate root authorizing five Keccak lifts at heights 14 through 18. Resolving its Keccak assumption binds that root and the accelerator claim into the final receipt.

The public statement includes the guest identity, journal, claim digest and authenticated recursion program. The final recursion program identifier is visible. Intermediate segment proofs, their sizes and prover-side execution data require a private proving environment. Publishing intermediate proofs or authorizing additional assumption roots changes the observation and trust model. Groth16, development receipts and custom verifier contexts fall outside this profile.

There is no proof-count bound in this admission rule. A binary merge of S RV32IM segments uses S native proofs, S lifts and S−1 joins. Count each accelerator proof, its lift, any unions of discharged assumptions, and each resolve as well. For example, consider the transfer with RV32IM heights 20 and 18 and one height-14 Keccak batch of 62 permutations. With `with_wrap(true)`, this takes three native proofs, two RV32IM lifts, one join, one combined Keccak resolve and the final identity wrap. A single segment at height 20 or 21 can instead fuse its lift with the resolve. Other transactions can have different proof trees. Claims about a service processing many receipts also need a total adversarial work budget.

The desired classical theorem would bound the probability of accepting a false image/journal statement by `min(1, Q / 2^100)` for every adversary making at most Q oracle queries, with Q ≥ 1. It needs a specified multi-oracle model, query accounting, round-by-round error for each compiled argument, and binding for every authorized predicate and cryptographic primitive used inside it. Block and Tiwari give the concrete work-per-success definition and analyze noninteractive FRI. Block et al. give a round-by-round framework and outline its application to RISC Zero. Instantiating those results for this implementation is an open proof obligation. [Concrete FRI security](https://eprint.iacr.org/2024/1161) and [Fiat–Shamir security of FRI and related SNARKs](https://eprint.iacr.org/2023/1071).

## Reproduce the arithmetic

Run from the fork root.

```sh
python3 risc0/zkp/src/docs/lez-security.py --terms --po2 22 --segments 8 --recursions 15
python3 risc0/zkp/src/docs/lez-security.py --terms --po2 24
python3 risc0/zkp/src/docs/lez-security.py --terms --heights 20 18 --keccak-heights 14 --recursions 4 --wrap
```

The calculator uses rational arithmetic until it displays bits. It reads the tapsets, interprets degree propagation through the generated constraint programs, and reads the native FRI and grinding constants. It distinguishes the extension-field cardinality from the 31-bit base field, counts all 16 check columns in power batching and reduces the polynomial dimension at each arity-16 fold. It includes an exceptional-point allowance for zero, the shifted trace domain and preimages of the FRI domain under the fourth power.

| Model input | Raw sum, bits | Work-weighted sum, bits |
| --- | ---: | ---: |
| One RV32IM proof at height 22 | 91.309 | 108.515 |
| One RV32IM proof at height 24 | 90.045 | 106.899 |
| One Keccak proof at height 14 | 92.194 | 109.349 |
| One recursion proof at height 20 | 92.067 | 110.428 |
| Identity wrap at height 19 | 92.140 | 110.849 |
| Transfer example with four height-20 recursion proofs and the wrap | 89.082 | 107.103 |
| Eight height-22 segments, eight lifts and seven joins | 87.233 | 104.932 |

For a binary merge without accelerator assumptions, the weighted sum at height 22 crosses the 100-bit target between 239 and 240 segments. At height 24 it crosses between 101 and 102. A theorem that depends on a fixed composition budget needs an authenticated limit on the accepted proof tree or a reduction that accounts for the adversary's work in constructing it.

The raw column sums the modeled algebraic errors. The weighted column divides each term by the expected SHA-256 trials for its own challenge and then adds the terms and proof multiplicities. Both columns assume uniform ideal challenges, with the four-draw fallback included for query indices. The second column is a work-factor estimate. A proof for the noninteractive verifier must bound adaptive transcript attempts, shared prefixes, the 32-bit nonce space, the concrete Fiat–Shamir sponge and Merkle binding in a stated classical random-oracle model. The ledger also inherits a provisional bound for lookup and permutation degrees from the upstream calculator. Each actual RAP, the DEEP-ALI reduction for these quotient batches, and recursive composition require a checked justification. The columns exclude those unresolved losses. [Unique-decoding arithmetic](https://github.com/ethereum/soundcalc/blob/main/soundcalc/proxgaps/unique_decoding.py) and [FRI round accounting](https://github.com/ethereum/soundcalc/blob/main/soundcalc/pcs/fri.py).

For one fixed commitment prefix in an idealized round, suppose the work oracle passes a fresh nonce with probability `2^-g`, and an independent challenge oracle selects a bad challenge with probability at most ε. Revealing both oracle answers when a distinct candidate is first queried gives joint probability at most `2^-g × ε`. A union bound over Q candidates gives `Q × 2^-g × ε`, including candidates for which only one answer was observed. This calculation explains the per-stage weights. Extending it to the concrete transcript requires proving the requisite conditional independence and bad-set bound for every reachable prefix.

The query-index correction has a direct derivation. In the ideal model, Poseidon2 samples four independent BabyBear elements and takes the low bits of the first nonzero one, falling back to zero if all four are zero. Every supported query domain divides `P−1`, so its residues occur equally often among the integers 1 through `P−1`. For a set occupying a fraction a of the query domain, the hit probability is at most `a + P^-4`. Here `P^4` is the extension-field cardinality used in the calculator.

The tag is `RISC0_STARK:lez2`. Both verifiers draw eight base elements, hash the little-endian raw Montgomery words followed by a little-endian u32 nonce with padded SHA-256, check the high bits of the first digest bytes and absorb the nonce as two raw u16 words in an eight-word digest. A zero-bit stage consumes no transcript input. The stage schedule is lookup 16, constraint mixing 0, DEEP 13, quotient batching 20, each fold 10, and final queries 20. There are 136 FRI queries. Fixed vectors pin the nonzero seed, digest, nonce with two nonzero halves, and following extension-field challenge.

## Witness hiding

The privacy goal compares witnesses producing the same public image, journal, claim and final predicate under the same verifier parameters. Without a wrap, the final predicate distinguishes a single lift, a join and a resolve. Wrapped receipts end in the same identity program. A single lift identifies its segment-height class. LEZ publishes the pruned outer receipt. The simulator for this goal receives those public values. A stronger claim that hides the choice of final predicate would require a different receipt policy.

For the accepted outer proof, each private data and accumulator column has 32,768 fresh blinding rows. Host witness generation uses a CSPRNG and rejection sampling to obtain reduced BabyBear residues without modular bias before the coset shift. The information-theoretic calculation assumes ideal independent masks. The recursive code columns are public. Grinding uses only the already committed transcript and public nonce. In debug builds constraint diagnostics use the unshifted trace and the proof uses the production coset and challenge sequence.

Fix all nonrandom rows of one column. Its interpolant is `f₀ + V × r`, where V vanishes on those rows and r is uniform over base-field polynomials of degree below the number B of random rows. Interpolation on the B free rows gives the bijection between the masks and r. For fixed opening points outside the nonrandom rows, take one minimal polynomial per distinct Frobenius orbit. If their degrees sum to at most B, polynomial division and the Chinese remainder theorem make the simultaneous residue map onto their product surjective with equal-size fibers. V is invertible in every factor. Consequently the joint direct openings of this column have a distribution independent of its fixed values, subject to the necessary conjugacy relations. This conclusion also holds when the next point depends only on independent public randomness and the previous direct answers from that column. Fix the randomness and each possible answer path in turn. The adaptive interaction follows that path exactly when the column satisfies its specified evaluations, whose joint probability is witness independent by the same calculation. In a real seal the next point also depends on commitments and other polynomials.

At height 20 there are three FRI folds, 256 final extension coefficients and 643 trace taps. Counting repetitions gives 136 base-field openings per private column and 31,948 scalar payloads across all DEEP coefficients, check rows, FRI rows and final coefficients. At height 19 the corresponding counts are 136 and 31,436, with 128 final extension coefficients. Both heights reserve 32,768 blinding rows. Proving that its joint distribution hides the witness still requires a simulator or equivalent rank/distribution argument for correlated, nonlinear check and accumulator values, adaptive challenges and commitments. Observing independently generated seals is a regression check on randomization. Upstream itself describes perfect zero knowledge as a target. [RISC Zero security model](https://dev.risczero.com/api/3.0/security-model).

## Rebuild the predicates

Use the Zirgen commit named in `risc0/circuit/recursion/zirgen-revision`, on the LEZ fork of Zirgen, and Bazel 6.0.0. On top of v3.2.0 (`bdfcb97f9b7960b1930904de521fc49d2d65103f`), the fork contains the recursive transcript, typed SHA compression, the matching protocol parameters, a fixed-vector test and per-program generation. With `RISC0` and `ZIRGEN` set to absolute paths, run the following.

```sh
read -r url rev < "$RISC0/risc0/circuit/recursion/zirgen-revision"
git clone "$url" "$ZIRGEN"
git -C "$ZIRGEN" checkout "$rev"
cd "$ZIRGEN"
bazel build //zirgen/circuit/predicates:gen_predicates //zirgen/circuit/keccak:predicates
bazel test //zirgen/circuit/predicates:golden_hashes_test
bazel test //zirgen/circuit/recursion/test:test --test_filter=RECURSION.LezPowTranscript
cd "$RISC0"
cargo xtask pack-zkrs "$ZIRGEN/bazel-bin/zirgen/circuit/predicates" \
    --keccak-dir "$ZIRGEN/bazel-bin/zirgen/circuit/keccak"
cargo xtask bootstrap
```

The default Poseidon2 control root is `8bcb08325337483ab13d3f2dbaefe93b6df2114382da9303557dc22e2223c846`. It authorizes 43 control IDs, including the identity program at both heights. The tables contain 47 Poseidon2 IDs and 47 SHA-256 IDs at height 20, a separate Poseidon2 wrap ID at height 19 and the BN254 identity ID. The five standalone Keccak lifts keep the same root as the previous LEZ fork, `20450f2820f4f66ca6a60a27e38bcd08a373381ec180d246439cc148fe2eee10`.

The largest program, `lift_rv32im_v2_21_keccak_18`, uses 936,427 of the 1,015,808 available instruction rows. The terminal identity wrap uses 369,763 of 491,520 rows. Both budgets leave 32,768 rows for blinding. Both archives exceed the upstream 10 MiB crate packaging budget. The fork stores their compressed bytes directly in Git for Cargo dependencies.

| Archive | Programs | Bytes | SHA-256 |
| --- | ---: | ---: | --- |
| `recursion-zkrs/src/zkrs.tar.xz` | 32 | 27,815,916 | `fd6d6fb4240940a09f94dd26138525efa9ea0d7f84d7fea4fc31e9687b0c4f6f` |
| `recursion-control-zkrs/src/zkrs.tar.xz` | 15 | 21,529,680 | `4d87fb862d0a406f7ff453166e39f73cd3a974149c6bd73d1257c7e9bb2345e1` |

For the 3.2.0 upgrade, all 47 decoded archive entries and five standalone Keccak lifts matched the generator output byte for byte. The 46 proof programs changed. The small recursion test program and the standalone Keccak lifts were unchanged. The raw programs reproduced all 48 Poseidon2 IDs, including the wrap, and the default root. The native and Zirgen transcript tests checked the same proof-of-work vectors. A CPU proof of the bundled `loop.bin` guest with one iteration verified after the height-14 RV32IM lift and again after the identity wrap. The verifier rejected each receipt with the other recursion height.

## Exercise the LEZ admission rule

`tools/lez/transfer.input` is the framed Borsh input from LEZ's public-to-private transfer test. It transfers 37 units to a private account using public test keys. Its SHA-256 is `9803541247489e4f681a1b798241f781776cccc97f1f062dae3a767b01435d70`. The upstream guest used for the earlier 3.1.0 comparison has SHA-256 `007cc60adb875608cea563f21f3276073d39b808ad23573749d2abf70f16bf68` and image ID `aac29d57cbe5db655a4de9ec6c148a61950f8aed067e67b0a9b41beba6e27413`. The older ELF committed at the reference LEZ revision has SHA-256 `732146a58e03ebaf6749f07f9cff07fd973fa57855330f8c3bd6154dde1f5db2` and rejects the fixture during Borsh decoding.

The fork guest must be built with the new Keccak root. One earlier 3.1.0 fork build using RISC Zero Rust 1.91.1 and the pinned LEZ source produced guest SHA-256 `02db9052aa9bf91f5e5f5dd6786d8217c392c64892e21501fe28549b7789284b`, image ID `4fbef7381e77383f24f9f0383d276572247c455f66d5fa8e5626a1d368873c16`, and the same public journal as the upstream guest. Pin the image ID derived from the artifact actually deployed. Rust source paths can affect guest image IDs. The build helper remaps paths and uses a temporary copy of the pinned LEZ source.

Use the 3.2.0 `cargo risczero` and `r0vm` tools. The guest helper updates the temporary LEZ lockfile to 3.2.0 for both the fork and the upstream comparison. The gate links the fork to the supplied checkout's actual `proof_verdict::judge`. It checks the matching journals, counts accelerator requests, checks that the final program is the identity wrap and measures the admitted Borsh bytes. Eleven rejection cases cover the wrong image and journal, an upstream receipt checked at its own image, a mixed-version seal, stale and malformed control paths, both alternate suite names, the wrong recursion height, and an unpruned claim. Reusing a saved fork receipt repeats verification. A second output path together with `--compare-fork` generates another honest proof and checks the public metadata and seal randomness.

```sh
python3 tools/lez/build_guest.py "$LEZ" /tmp/lez-upstream.bin --upstream
python3 tools/lez/build_guest.py "$LEZ" /tmp/lez-fork.bin
env -u RISC0_DEV_MODE "$UPSTREAM_R0VM" --elf /tmp/lez-upstream.bin --initial-input tools/lez/transfer.input \
    --po2 20 --receipt-kind succinct --receipt /tmp/lez-upstream.receipt
python3 tools/lez/receipt_gate.py "$LEZ" /tmp/lez-upstream.receipt 20 /tmp/lez-fork.receipt \
    --guest /tmp/lez-fork.bin --upstream-guest /tmp/lez-upstream.bin
```

The LEZ transfer test independently reproduced the 1,923-byte input and checked the decrypted 37-unit credit, public event, and canonical receipt form. Its expected 1,938-byte public journal has SHA-256 `98eb42d9f5c31dd30c013b1c9875c23077ac68652691c3935b91e760e1a3bfd1`. The gate checks that digest for the bundled fixture. Fork adoption requires the node and prover to use the same fork revision. A consumer linked to crates.io RISC Zero 3.2.0 uses the upstream protocol.

## Local performance measurements on the 3.1.0 fork

On an AMD Ryzen 7 PRO 7840U, a pinned single-core Criterion run checked the same 876,799 SHA-256 candidates in each implementation. The previous `hash_words` path took 80.1 ms (95% interval 78.1–82.6 ms). Prepadding the single SHA block and calling its compression function took 47.4 ms (46.8–48.5 ms). Both return nonce 876798. Reproduce with `cargo bench --locked -p risc0-zkp --features prove --bench hash -- grind_20_bits`.

At recursion height 20, the verifier performs three folds for each of 136 queries. Keeping the 16 extension elements on the stack removes 6,936 temporary vector allocations at the source level. Decoding the final 256 coefficients once saves 34,560 repeated coefficient constructions. The prover and verifier share Horner evaluation, which uses one field multiplication per polynomial degree.

For the blobs embedded in a compiled prover, per-program XZ with a 92-byte delta filter and LZMA2 preset 3 compressed the height-14 lift to 742,028 bytes and the join to 2,053,832 bytes. Plain preset 3 produced 1,506,136 and 4,344,212 bytes respectively. On the same machine, one full decode and byte comparison took 0.103 versus 0.154 CPU seconds for the lift and 0.335 versus 0.503 for the join. The deterministic distribution tarballs above use preset 9.
