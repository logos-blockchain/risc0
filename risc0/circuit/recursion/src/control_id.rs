// Copyright 2025 RISC Zero, Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use risc0_zkp::core::digest::Digest;
use risc0_zkp::digest;

/// Smallest cycle limit, as a power of two (po2), supported as a lift program.
pub const MIN_LIFT_PO2: usize = 14;

/// Control IDs allowed in the default set of recursion programs. Includes control IDs for the base
/// set of recursion programs, and each power-of-two of the rv32im circuit, using Poseidon2.
pub const ALLOWED_CONTROL_IDS: &[Digest] = &[
    digest!("dc55eb081bd0c34dd89bb43bcc30b50b9a6515219aacc84e740d1e687cc8f70d"), // recursion identity.zkr
    digest!("9b061f68017fe5348a9f2b0bbbe74f554a677a705873ff25fe4c356243378b0d"), // recursion join.zkr
    digest!("a18e6c39c5cd203e1c9e6f5b84ab575ed6fb54716bf6d206b214d2619c1dba66"), // recursion join_povw.zkr
    digest!("74250523265a966549b20b47b81c162fe4538a62ca082852c49bbc62b83e315c"), // recursion join_unwrap_povw.zkr
    digest!("94ad9b37995fee69e861f65edc1e63654bc5f7310becb260e9e4f6755d19cd68"), // recursion lift_rv32im_v2_14.zkr
    digest!("499b5c3e682f2d4c1e8ec046b5787f2c3889602a3657f36ce8c3f205dfb81f51"), // recursion lift_rv32im_v2_15.zkr
    digest!("ce82c5657343281a72b83e724ec2bc4dec74c503607eae6c58fe7e0ceaae9809"), // recursion lift_rv32im_v2_16.zkr
    digest!("13ff39227e6c8c0ca6744054f2311c172befa942cd1cd4474f0da602cd32fc64"), // recursion lift_rv32im_v2_17.zkr
    digest!("c315980d5961cb03214a6144da1aa86ca09844121e889811c054160cba01bf4c"), // recursion lift_rv32im_v2_18.zkr
    digest!("655f632305e4dc4026df205956e18a5a53372469ed848e5feb8b860f5011f447"), // recursion lift_rv32im_v2_19.zkr
    digest!("25fc3263d267850a75f2740cea41f120657a470b6530af3233975c527a692c5e"), // recursion lift_rv32im_v2_20.zkr
    digest!("7472c34fcdab873d431ed801ef29c34a4b53db2555d4da0e4ddd8d57a7dc0072"), // recursion lift_rv32im_v2_20_keccak_14.zkr
    digest!("4c2d311af94f443df45b2244d1798b1926696171994e3f1c4667281c2a14062c"), // recursion lift_rv32im_v2_20_keccak_15.zkr
    digest!("65cd6854435bf84ef7cb9d73a9dd9d5ffc3dc51fa986e75b5044c717090f0b3a"), // recursion lift_rv32im_v2_20_keccak_16.zkr
    digest!("82a64c0d145fe7193c245025e0096d2ddd37f03fec501703ca44c31a791cc776"), // recursion lift_rv32im_v2_20_keccak_17.zkr
    digest!("27ac46009033a642c8358a3e872e603967d059283804461ae818646e7b6c5011"), // recursion lift_rv32im_v2_20_keccak_18.zkr
    digest!("dd58e52308a3a10670c069052514443e82a03c4d9527ac27ef6f1e264f33185c"), // recursion lift_rv32im_v2_21.zkr
    digest!("e28572357070ec5027002840f7100d44854fa3298aca7e56eed08746f42f2f4b"), // recursion lift_rv32im_v2_21_keccak_14.zkr
    digest!("faee893629ee0717a80c5a4f0a87dd1090a6955856124a5c8f246158dea2b035"), // recursion lift_rv32im_v2_21_keccak_15.zkr
    digest!("9c622f07654a9805810d023b2bef3524f277eb1ac6b8b05d9b87bb432fb2c00c"), // recursion lift_rv32im_v2_21_keccak_16.zkr
    digest!("fd23e50068b6d608180f2b0603dae81d8e264c39a6fabf771a4f884edddeba60"), // recursion lift_rv32im_v2_21_keccak_17.zkr
    digest!("e8bc733f4416740bee12843dbf34df32d55c6650b73604766f66543495aaf96a"), // recursion lift_rv32im_v2_21_keccak_18.zkr
    digest!("a39c5c2102cc6a222e26b556ada447175ffbfd4ad325ac69f21dd255ed877457"), // recursion lift_rv32im_v2_22.zkr
    digest!("81f28a29a0676c09c9ca1032838660604fe69a3fa575a02b2436801040b28b3b"), // recursion lift_rv32im_v2_povw_14.zkr
    digest!("84a7b7260dfaa415a9175a6b2de68a7751afce1e14e8443fcd41783c55e1955c"), // recursion lift_rv32im_v2_povw_15.zkr
    digest!("1d4348164cec616d9856e31049c805529dbd201902611f45edfbf25766241f2d"), // recursion lift_rv32im_v2_povw_16.zkr
    digest!("655bf446c4e48d0d619c2349f062a12e214c09222e6013584c60a5616d7ea773"), // recursion lift_rv32im_v2_povw_17.zkr
    digest!("5014374d155c9f3ce347fc21f1e9902d23f48d4b304d2b6e1d3ad0390a817c44"), // recursion lift_rv32im_v2_povw_18.zkr
    digest!("4881b452199cca0c7278305fa0ff75427f8c0d0939fde90883d66924a3df3814"), // recursion lift_rv32im_v2_povw_19.zkr
    digest!("b742d86a7ee5fb13e9429b4c11c6b604a20c17319818a417e338146cac8fe133"), // recursion lift_rv32im_v2_povw_20.zkr
    digest!("7627652882072c012dd84150dd99aa5ee7a26557190b376f7ae42c73fc874551"), // recursion lift_rv32im_v2_povw_21.zkr
    digest!("a6afee227dfb64603be499139129fa77428b23548ecadc5aef77b71de2b8a843"), // recursion lift_rv32im_v2_povw_22.zkr
    digest!("7f58d10b82c7d548d8355f64e5303329480c486333513c41cb94c2616f475141"), // recursion resolve.zkr
    digest!("8c2264269ca0fd2bb2887b09217f260638e4bd3b3de9d275080ad55775238766"), // recursion resolve_keccak_14.zkr
    digest!("168a5a6d87b2093110f1626e2f1cb1411ee7b32a756aad051e066f4ce665e94f"), // recursion resolve_keccak_15.zkr
    digest!("d0efd535956b965ea615db2dd5430b1890eec55daa041651d3e9b20001b2aa6e"), // recursion resolve_keccak_16.zkr
    digest!("c2ab9241a6c7de32c56b8458c5149b2d03041811e7b400736efda93cf147c40d"), // recursion resolve_keccak_17.zkr
    digest!("fc7e5f0815dbf37189c72129837d0b543595e722e404b605ed27ba6021497f60"), // recursion resolve_keccak_18.zkr
    digest!("2e627251d3e2021533686f0420fb4d166e0823405dfe4c12a731536225b1ff58"), // recursion resolve_povw.zkr
    digest!("4db8be30442d0a2df0063e0ccbaf0a4c2afa77053a0cb72e1c4c190017965e66"), // recursion resolve_unwrap_povw.zkr
    digest!("7276661956bc7a728cd7576dedeb0433ae4d610f680f006a314df9351e21034e"), // recursion union.zkr
    digest!("10cb6873287c3f58868b7658bbc5b60115a65a4a435037134af83420d0a52645"), // recursion unwrap_povw.zkr
    digest!("3315020f812be010fa6ea7529a851d47ec7c7729aa042941d5df0e5118c6143b"), // recursion identity.zkr at po2 19
];

/// Root of the Merkle tree constructed from [ALLOWED_CONTROL_IDS], using Poseidon2.
pub const ALLOWED_CONTROL_ROOT: Digest =
    digest!("8bcb08325337483ab13d3f2dbaefe93b6df2114382da9303557dc22e2223c846");

/// Control ID for the identity recursion programs (ZKR), using Poseidon over the BN254 scalar field.
pub const BN254_IDENTITY_CONTROL_ID: Digest =
    digest!("88f32dd7aa174d8ef4c20887fec76afd4bf93d6b64e04011ed3521122ae5032c");

/// Control ID for the identity recursion program (ZKR) run at the wrap height, using Poseidon2.
pub const WRAP_CONTROL_ID: Digest =
    digest!("3315020f812be010fa6ea7529a851d47ec7c7729aa042941d5df0e5118c6143b");

/// Control IDs for included recursion programs (ZKRs), using Poseidon2 over BabyBear.
pub const POSEIDON2_CONTROL_IDS: [(&str, Digest); 47] = [
    (
        "identity.zkr",
        digest!("dc55eb081bd0c34dd89bb43bcc30b50b9a6515219aacc84e740d1e687cc8f70d"),
    ),
    (
        "join.zkr",
        digest!("9b061f68017fe5348a9f2b0bbbe74f554a677a705873ff25fe4c356243378b0d"),
    ),
    (
        "join_povw.zkr",
        digest!("a18e6c39c5cd203e1c9e6f5b84ab575ed6fb54716bf6d206b214d2619c1dba66"),
    ),
    (
        "join_unwrap_povw.zkr",
        digest!("74250523265a966549b20b47b81c162fe4538a62ca082852c49bbc62b83e315c"),
    ),
    (
        "lift_rv32im_v2_14.zkr",
        digest!("94ad9b37995fee69e861f65edc1e63654bc5f7310becb260e9e4f6755d19cd68"),
    ),
    (
        "lift_rv32im_v2_15.zkr",
        digest!("499b5c3e682f2d4c1e8ec046b5787f2c3889602a3657f36ce8c3f205dfb81f51"),
    ),
    (
        "lift_rv32im_v2_16.zkr",
        digest!("ce82c5657343281a72b83e724ec2bc4dec74c503607eae6c58fe7e0ceaae9809"),
    ),
    (
        "lift_rv32im_v2_17.zkr",
        digest!("13ff39227e6c8c0ca6744054f2311c172befa942cd1cd4474f0da602cd32fc64"),
    ),
    (
        "lift_rv32im_v2_18.zkr",
        digest!("c315980d5961cb03214a6144da1aa86ca09844121e889811c054160cba01bf4c"),
    ),
    (
        "lift_rv32im_v2_19.zkr",
        digest!("655f632305e4dc4026df205956e18a5a53372469ed848e5feb8b860f5011f447"),
    ),
    (
        "lift_rv32im_v2_20.zkr",
        digest!("25fc3263d267850a75f2740cea41f120657a470b6530af3233975c527a692c5e"),
    ),
    (
        "lift_rv32im_v2_20_keccak_14.zkr",
        digest!("7472c34fcdab873d431ed801ef29c34a4b53db2555d4da0e4ddd8d57a7dc0072"),
    ),
    (
        "lift_rv32im_v2_20_keccak_15.zkr",
        digest!("4c2d311af94f443df45b2244d1798b1926696171994e3f1c4667281c2a14062c"),
    ),
    (
        "lift_rv32im_v2_20_keccak_16.zkr",
        digest!("65cd6854435bf84ef7cb9d73a9dd9d5ffc3dc51fa986e75b5044c717090f0b3a"),
    ),
    (
        "lift_rv32im_v2_20_keccak_17.zkr",
        digest!("82a64c0d145fe7193c245025e0096d2ddd37f03fec501703ca44c31a791cc776"),
    ),
    (
        "lift_rv32im_v2_20_keccak_18.zkr",
        digest!("27ac46009033a642c8358a3e872e603967d059283804461ae818646e7b6c5011"),
    ),
    (
        "lift_rv32im_v2_21.zkr",
        digest!("dd58e52308a3a10670c069052514443e82a03c4d9527ac27ef6f1e264f33185c"),
    ),
    (
        "lift_rv32im_v2_21_keccak_14.zkr",
        digest!("e28572357070ec5027002840f7100d44854fa3298aca7e56eed08746f42f2f4b"),
    ),
    (
        "lift_rv32im_v2_21_keccak_15.zkr",
        digest!("faee893629ee0717a80c5a4f0a87dd1090a6955856124a5c8f246158dea2b035"),
    ),
    (
        "lift_rv32im_v2_21_keccak_16.zkr",
        digest!("9c622f07654a9805810d023b2bef3524f277eb1ac6b8b05d9b87bb432fb2c00c"),
    ),
    (
        "lift_rv32im_v2_21_keccak_17.zkr",
        digest!("fd23e50068b6d608180f2b0603dae81d8e264c39a6fabf771a4f884edddeba60"),
    ),
    (
        "lift_rv32im_v2_21_keccak_18.zkr",
        digest!("e8bc733f4416740bee12843dbf34df32d55c6650b73604766f66543495aaf96a"),
    ),
    (
        "lift_rv32im_v2_22.zkr",
        digest!("a39c5c2102cc6a222e26b556ada447175ffbfd4ad325ac69f21dd255ed877457"),
    ),
    (
        "lift_rv32im_v2_23.zkr",
        digest!("8b8d6939d190af43b639772a4f0054061d3ac82d86ed2e32ee4d4f13e036f755"),
    ),
    (
        "lift_rv32im_v2_24.zkr",
        digest!("5f344e15bede9e402e2a564ed5e1d9626295a85a8cb8e421ac554c1f5800eb29"),
    ),
    (
        "lift_rv32im_v2_povw_14.zkr",
        digest!("81f28a29a0676c09c9ca1032838660604fe69a3fa575a02b2436801040b28b3b"),
    ),
    (
        "lift_rv32im_v2_povw_15.zkr",
        digest!("84a7b7260dfaa415a9175a6b2de68a7751afce1e14e8443fcd41783c55e1955c"),
    ),
    (
        "lift_rv32im_v2_povw_16.zkr",
        digest!("1d4348164cec616d9856e31049c805529dbd201902611f45edfbf25766241f2d"),
    ),
    (
        "lift_rv32im_v2_povw_17.zkr",
        digest!("655bf446c4e48d0d619c2349f062a12e214c09222e6013584c60a5616d7ea773"),
    ),
    (
        "lift_rv32im_v2_povw_18.zkr",
        digest!("5014374d155c9f3ce347fc21f1e9902d23f48d4b304d2b6e1d3ad0390a817c44"),
    ),
    (
        "lift_rv32im_v2_povw_19.zkr",
        digest!("4881b452199cca0c7278305fa0ff75427f8c0d0939fde90883d66924a3df3814"),
    ),
    (
        "lift_rv32im_v2_povw_20.zkr",
        digest!("b742d86a7ee5fb13e9429b4c11c6b604a20c17319818a417e338146cac8fe133"),
    ),
    (
        "lift_rv32im_v2_povw_21.zkr",
        digest!("7627652882072c012dd84150dd99aa5ee7a26557190b376f7ae42c73fc874551"),
    ),
    (
        "lift_rv32im_v2_povw_22.zkr",
        digest!("a6afee227dfb64603be499139129fa77428b23548ecadc5aef77b71de2b8a843"),
    ),
    (
        "lift_rv32im_v2_povw_23.zkr",
        digest!("33090d104ffd2600a358654f481dc54c0f11ef5595213c0bc2d9b362e8fe9c3f"),
    ),
    (
        "lift_rv32im_v2_povw_24.zkr",
        digest!("6f16ed292aff582a4f38b5689a50a545204c0032d6a7c8728168bb36bc020d55"),
    ),
    (
        "resolve.zkr",
        digest!("7f58d10b82c7d548d8355f64e5303329480c486333513c41cb94c2616f475141"),
    ),
    (
        "resolve_keccak_14.zkr",
        digest!("8c2264269ca0fd2bb2887b09217f260638e4bd3b3de9d275080ad55775238766"),
    ),
    (
        "resolve_keccak_15.zkr",
        digest!("168a5a6d87b2093110f1626e2f1cb1411ee7b32a756aad051e066f4ce665e94f"),
    ),
    (
        "resolve_keccak_16.zkr",
        digest!("d0efd535956b965ea615db2dd5430b1890eec55daa041651d3e9b20001b2aa6e"),
    ),
    (
        "resolve_keccak_17.zkr",
        digest!("c2ab9241a6c7de32c56b8458c5149b2d03041811e7b400736efda93cf147c40d"),
    ),
    (
        "resolve_keccak_18.zkr",
        digest!("fc7e5f0815dbf37189c72129837d0b543595e722e404b605ed27ba6021497f60"),
    ),
    (
        "resolve_povw.zkr",
        digest!("2e627251d3e2021533686f0420fb4d166e0823405dfe4c12a731536225b1ff58"),
    ),
    (
        "resolve_unwrap_povw.zkr",
        digest!("4db8be30442d0a2df0063e0ccbaf0a4c2afa77053a0cb72e1c4c190017965e66"),
    ),
    (
        "test_recursion_circuit.zkr",
        digest!("99b97162a909d6692b79c5070f1c4a3b66327d07ffb6cf775538025f8bd11818"),
    ),
    (
        "union.zkr",
        digest!("7276661956bc7a728cd7576dedeb0433ae4d610f680f006a314df9351e21034e"),
    ),
    (
        "unwrap_povw.zkr",
        digest!("10cb6873287c3f58868b7658bbc5b60115a65a4a435037134af83420d0a52645"),
    ),
];

/// Control IDs for included recursion programs (ZKRs), using SHA-256.
pub const SHA256_CONTROL_IDS: [(&str, Digest); 47] = [
    (
        "identity.zkr",
        digest!("9f7f61746ba038aac771d6e69a334c3eaf18df2715ec9d61c50449ebd37bf924"),
    ),
    (
        "join.zkr",
        digest!("dbb57c6c2623715310e3499375aacb4511ed9184bc0141d1409e9ade3271db56"),
    ),
    (
        "join_povw.zkr",
        digest!("cd3968eb9b46b42438157594afea49f02bddf3a98a6b801dbd7b6f4fd8dfb40c"),
    ),
    (
        "join_unwrap_povw.zkr",
        digest!("8d3000919bb70ec1c7478447a33efe49fe807eff2e1edbf93d282540f5dab8ed"),
    ),
    (
        "lift_rv32im_v2_14.zkr",
        digest!("c9c51e472560a3089155e4c8e0bed669f746a95ff5d686bcb74afe20db918a39"),
    ),
    (
        "lift_rv32im_v2_15.zkr",
        digest!("a0e3646d2ea8e534b4ac2aa643191582b97aeded92304a30d3ede05c6de6626c"),
    ),
    (
        "lift_rv32im_v2_16.zkr",
        digest!("6993707e5f9e3f5375f8e98bc6f0bc434d503d9a24c50b7963db34b61c679d8a"),
    ),
    (
        "lift_rv32im_v2_17.zkr",
        digest!("35f27ee227de147a4f77a6af65577e5ceb0e791686384b57381afbcab79e62b7"),
    ),
    (
        "lift_rv32im_v2_18.zkr",
        digest!("8767ac58bae0084c6d8350615b399b66c8fa34b46549c8fc20976989aed2ff2e"),
    ),
    (
        "lift_rv32im_v2_19.zkr",
        digest!("dfe0cd0285da2578cc04b7033d13163493e48ba786bdd565b363150475312db4"),
    ),
    (
        "lift_rv32im_v2_20.zkr",
        digest!("305567ab8203c933e801938410f418169f9cae4693e6143c986430d5e1a9135a"),
    ),
    (
        "lift_rv32im_v2_20_keccak_14.zkr",
        digest!("b2a8802b2c738bd85e006c1070d994594a6968bbd41f959609e9797e86d96ca6"),
    ),
    (
        "lift_rv32im_v2_20_keccak_15.zkr",
        digest!("ffb3d00d8cb41858b331504e27ada3e2f42b3658b1a872e940df4f172d73bdef"),
    ),
    (
        "lift_rv32im_v2_20_keccak_16.zkr",
        digest!("e8f26a2fd2eb8f9b1bc5615a2772bb60cd877f37003184947128dce822d02fbf"),
    ),
    (
        "lift_rv32im_v2_20_keccak_17.zkr",
        digest!("29e5f82b271a90ab028853153ae5719af2aa02b4f01b936c9fc76f4760713947"),
    ),
    (
        "lift_rv32im_v2_20_keccak_18.zkr",
        digest!("8a4355a095090fa2eaa0bfd87292c047a2a7e437b2dac25e80fe18e644aa8eba"),
    ),
    (
        "lift_rv32im_v2_21.zkr",
        digest!("d7ebd7f2fd4d3746224c6907c2ab110509bc6bd71ade97edcc2b7286f542747b"),
    ),
    (
        "lift_rv32im_v2_21_keccak_14.zkr",
        digest!("5eaed4b9d09751e58514e13fcaad68fc7eb9f3704aad9e9cbb58032c99bf69f8"),
    ),
    (
        "lift_rv32im_v2_21_keccak_15.zkr",
        digest!("ca6c9f003eb1476935289216abfe7562f20425326387730f233885001a6fd583"),
    ),
    (
        "lift_rv32im_v2_21_keccak_16.zkr",
        digest!("9241f81338808e1d139b814b0aed3f5691e9bb625dcfe9e4440376aa245fc04e"),
    ),
    (
        "lift_rv32im_v2_21_keccak_17.zkr",
        digest!("ebbdc4689aa2aeb9d53d061a45def3c3a9060941fd6eb617de2e49330687116f"),
    ),
    (
        "lift_rv32im_v2_21_keccak_18.zkr",
        digest!("264110d4fce13d8a3cbf2a0a0c6982bda799425de8f2864cdd262daf6f762161"),
    ),
    (
        "lift_rv32im_v2_22.zkr",
        digest!("1ebc89dda5e401da03ccaba0fe37fe8bb8a5080423ef52ab0b7c62e912c46f39"),
    ),
    (
        "lift_rv32im_v2_23.zkr",
        digest!("4a63f295e71b948b8fdd5b7899a5b4fdae962afe9c47247559ca208cef014aac"),
    ),
    (
        "lift_rv32im_v2_24.zkr",
        digest!("a63b7e2ecb1fd91e70ed4c7f107514b335e2e0ea7aff9c124b3729b4903696b6"),
    ),
    (
        "lift_rv32im_v2_povw_14.zkr",
        digest!("240cfdcf8b08a72e5e3432457f9c02191248aae09ba837b4c983f4beb0f5e79d"),
    ),
    (
        "lift_rv32im_v2_povw_15.zkr",
        digest!("62b092068d9725552a734e32d2655c6c43a8d8f0b7f9a655e92303bf9184fc66"),
    ),
    (
        "lift_rv32im_v2_povw_16.zkr",
        digest!("a2973c0305d0939ea9a34be482c32741006f118b281ce01e85c9353b6f50d906"),
    ),
    (
        "lift_rv32im_v2_povw_17.zkr",
        digest!("f153043194297df44ec8d95cf48bf18c412b8fcac99f1f988fc8f24760182372"),
    ),
    (
        "lift_rv32im_v2_povw_18.zkr",
        digest!("17e302f306405e6fca46a6e2ed2b78f417be9be043dc33714675960b12e039ea"),
    ),
    (
        "lift_rv32im_v2_povw_19.zkr",
        digest!("157ebcfc6f35a381544f4fb88fb5d7300d5ebcde1de976d5d360a5cdfcb6fdda"),
    ),
    (
        "lift_rv32im_v2_povw_20.zkr",
        digest!("ca5479160f083defde2bca5fbe2dac57e436da55cd34b7ff78841175cc6252ee"),
    ),
    (
        "lift_rv32im_v2_povw_21.zkr",
        digest!("6af34efc4f384bcc29da7dea768a3ad1175dddd277909b8bb36e34c603265341"),
    ),
    (
        "lift_rv32im_v2_povw_22.zkr",
        digest!("7408b297b3ed34da82f02ff2555450e3e4488fae451420f27970596a031cc4d7"),
    ),
    (
        "lift_rv32im_v2_povw_23.zkr",
        digest!("2d4ff8b6a7be6e1578a02d7cb9c23dc708b6396a707e91bb0b27d84c8e407940"),
    ),
    (
        "lift_rv32im_v2_povw_24.zkr",
        digest!("2e7a5a11b5c8917d10152f02cf7ab5d677d4c92938c1542c42f0697375342ab4"),
    ),
    (
        "resolve.zkr",
        digest!("ff02f7d74dccad0c3aa0d38ab2060dc57c7fa43570b42ef67fa41af9d8323d46"),
    ),
    (
        "resolve_keccak_14.zkr",
        digest!("a298cb04ff252b597fd846da058fd29bc9efaad7240b0e4740e2b30cf1edadba"),
    ),
    (
        "resolve_keccak_15.zkr",
        digest!("ea2d7ec9ab51488154ae6df0394d80ad777b0a39dbb29343c74ce8e3dd406776"),
    ),
    (
        "resolve_keccak_16.zkr",
        digest!("e02a6436c27119f03c826210d691caf0007aba157f1b7bd06fa6477f08a20229"),
    ),
    (
        "resolve_keccak_17.zkr",
        digest!("b188551ba8160f915c65600246132c5cf353ca9def58efcc6ba49423a26c6258"),
    ),
    (
        "resolve_keccak_18.zkr",
        digest!("e55221d91c9d653e029bbb83ee76eb8f2b31084848ab0b3c4ee9d01548804845"),
    ),
    (
        "resolve_povw.zkr",
        digest!("80e0b3e40aafe4e5916632aecd1cb7eb2840c2c6049d2aeeddc708a3fc39ad69"),
    ),
    (
        "resolve_unwrap_povw.zkr",
        digest!("5062c14c6da0feba518c70b657bd3da5718a78613947385c3bb1d5f0ec7d59bb"),
    ),
    (
        "test_recursion_circuit.zkr",
        digest!("4b1d775f59f62ee3a6e4ebc50326b034f62b339ae467ccf99cf55c0340758e3d"),
    ),
    (
        "union.zkr",
        digest!("f33bd8e00b6b9bb40a3c66db62c404d7760ea67556ea3845eecfca5c371a99dc"),
    ),
    (
        "unwrap_povw.zkr",
        digest!("1f75205fc3bce3c2c4e144a37013e197fdd324cd95cf267c15fbe0b70ad78406"),
    ),
];
