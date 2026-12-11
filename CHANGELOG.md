# Changelog

## [2.0.2](https://github.com/nodejs/amaro/compare/v2.0.1...v2.0.2) (2026-12-11)


### Bug Fixes

* improve isRecoverableError ([4b2dd46](https://github.com/nodejs/amaro/commit/4b2dd464b7b9094bf5ab9c8bbc1155db54c05e48))

## [2.0.1](https://github.com/nodejs/amaro/compare/v2.0.0...v2.0.1) (2026-12-11)


### Bug Fixes

* **package:** remove duplicate WASM ([5918c83](https://github.com/nodejs/amaro/commit/5918c83e0a0772c4132c51d28de4756d975641e0))

## [2.0.0](https://github.com/nodejs/amaro/compare/v1.3.0...v2.0.0) (2026-12-11)


### ⚠ BREAKING CHANGES

* remove TypeScript transform mode

### Features

* add the fix to the angle-bracket type assertion error ([2a78e61](https://github.com/nodejs/amaro/commit/2a78e61bb3dae9fc673260f91d6c26fb9a52a9d0))
* remove TypeScript transform mode ([5fbc12b](https://github.com/nodejs/amaro/commit/5fbc12b4ff96e2d62931ebcfae6ae320cc6231e0))
* use SWC Next for TypeScript stripping and transformation ([81d853f](https://github.com/nodejs/amaro/commit/81d853f99b3ab097750762899d1dc8a7d00e672c))


### Bug Fixes

* drop the redundant SyntaxError prefix from strip messages ([5c42ff5](https://github.com/nodejs/amaro/commit/5c42ff5e9adc56bf99b64c9113e423bde4d70a4f))
* handle a leading BOM and report errors in source order ([0c93886](https://github.com/nodejs/amaro/commit/0c93886ff7a5366e0a09af7d0b7c171771ec0fdc))
* honor the decorators parser option ([702fceb](https://github.com/nodejs/amaro/commit/702fcebdf2e48817ed1b7929ee894a9e9a7fd9eb))
* keep diagnostic positions after a second leading BOM ([45a414f](https://github.com/nodejs/amaro/commit/45a414f912d1be074cb83484c71e42bc67a7991c))
* preserve unsupported syntax diagnostics before recoverable parse errors ([305c0f7](https://github.com/nodejs/amaro/commit/305c0f7d6043108ac832208e9e80a73094866a59))


### Core

* document that type-only import-equals declarations are rejected ([f8cf8bb](https://github.com/nodejs/amaro/commit/f8cf8bb5d346032e9a2828612cacf0006574d134))
* note that `import =` in ambient declarations is erased ([b0df777](https://github.com/nodejs/amaro/commit/b0df777762b6e80e6877fc1376b45e8e255dec14))
* replace anyhow with a marker error type ([ced64b0](https://github.com/nodejs/amaro/commit/ced64b009a7c54e4874394ee74f0739f7842a48c))
* reuse parsed AST for type stripping and validation ([f05ce16](https://github.com/nodejs/amaro/commit/f05ce16748aff80f15f9fa9996bc5427662d6e0b))
* run wasm-opt -Oz on the WebAssembly module ([6cf8c16](https://github.com/nodejs/amaro/commit/6cf8c167297bf68587f2ed65ebfc6d85d536ebbf))
* scan only erased text for deprecated `module` declarations ([96046d1](https://github.com/nodejs/amaro/commit/96046d13e7e55fc757447a542382956618b0e95e))
* share one SWC parser instance across the Node.js helpers ([3983ec4](https://github.com/nodejs/amaro/commit/3983ec48805eb946a3f32e66800d38722e63454c))
* skip the deprecated `module` parse when no declaration exists ([2ea0581](https://github.com/nodejs/amaro/commit/2ea0581daf2b837464ce7d1053d87a27ed564ff4))
* start with 16 MiB of memory, so that most sources don't grow it ([9c9475f](https://github.com/nodejs/amaro/commit/9c9475f566d7fb6db9c23b94bb31d0316d8719e5))


### Miscellaneous

* add tests for node 26 ([9a153f3](https://github.com/nodejs/amaro/commit/9a153f393abee48eefd4f6380b9b46b6d5a72341))
* allow the foldhash Zlib license ([a3da304](https://github.com/nodejs/amaro/commit/a3da304a8a1fcce539ac3a8106613c2cec87b8e4))
* **deps:** bump actions/setup-node from 7.1.0 to 7.2.0 ([ed9b29e](https://github.com/nodejs/amaro/commit/ed9b29ed91b523aa36a35e166c33713d31c1a574))
* **deps:** bump biomejs/setup-biome from 2.7.1 to 2.8.0 ([60473c1](https://github.com/nodejs/amaro/commit/60473c1a6be437c24dbd6753d5b5a136720cd57a))
* **deps:** bump github/codeql-action/upload-sarif ([2e4d486](https://github.com/nodejs/amaro/commit/2e4d486b6a32beded81546e8e2d5bd46deb480bd))
* **deps:** bump ossf/scorecard-action from 2.5.0 to 2.6.0 ([a6dfce9](https://github.com/nodejs/amaro/commit/a6dfce9b39a01dad74e5c0e6a173db642282958b))
* **deps:** bump step-security/harden-runner from 2.22.2 to 2.23.0 ([4809ec8](https://github.com/nodejs/amaro/commit/4809ec8358d952c388d6bc0243f0396b9948f9a5))
* **deps:** bump step-security/harden-runner from 2.23.0 to 2.24.0 ([5b0a950](https://github.com/nodejs/amaro/commit/5b0a950da097274a5181f859a43e8a6df08c9f37))
* **deps:** bump the rust-dependencies group across 1 directory with 2 updates ([e602225](https://github.com/nodejs/amaro/commit/e6022251ca766aa8a2702499b532483310050e3b))
* **deps:** bump the swc group in /crates/amaro with 2 updates ([f0b3ae5](https://github.com/nodejs/amaro/commit/f0b3ae530eafa6fe99910a86bf1a6a3b381355f4))
* **deps:** update serde_json to 1.0.157 ([52b09f4](https://github.com/nodejs/amaro/commit/52b09f4ed867d24c443250f6feda050876e57bd1))
* **deps:** update SWC Next to 0.5.0 ([2449282](https://github.com/nodejs/amaro/commit/2449282e5096749a0c388bcd8043d47707898236))
* **deps:** update SWC Next to 0.6.0 ([9d41cbb](https://github.com/nodejs/amaro/commit/9d41cbb8b83f40c2c8c66f56ccec9fdbaaabb21a))
* **deps:** update SWC Next to 0.6.1 ([49394cf](https://github.com/nodejs/amaro/commit/49394cff65a07aa803f043bdefd474750297a8ad))
* **deps:** update SWC Next to 0.9.1 ([7592e1a](https://github.com/nodejs/amaro/commit/7592e1a70fece2c7f350b800f77718995e666074))
* **deps:** update url to 2.5.9 ([2334eca](https://github.com/nodejs/amaro/commit/2334eca50a720160b592597f7b4481390e58ecc6))
* **deps:** use published SWC Next crates ([acd69ae](https://github.com/nodejs/amaro/commit/acd69aeb7f2c1c5f127bb126050dab351cf7a1d4))

## [1.3.0](https://github.com/nodejs/amaro/compare/v1.2.2...v1.3.0) (2026-10-27)


### Features

* use module.registerHooks for amaro/strip and amaro/transform ([b6bf196](https://github.com/nodejs/amaro/commit/b6bf196ae1e954da44a0f35532cd30b2e0969202))


### Miscellaneous

* **deps:** bump actions/checkout from 7.0.0 to 7.0.1 ([6a70c42](https://github.com/nodejs/amaro/commit/6a70c423b013e75faa538e8a3b7d190ea3e25eaf))
* **deps:** bump github/codeql-action/upload-sarif ([362dfb5](https://github.com/nodejs/amaro/commit/362dfb548f33fff7c36671c1b3394d6d9e618fd0))
* **deps:** bump step-security/harden-runner from 2.22.1 to 2.22.2 ([14a4b50](https://github.com/nodejs/amaro/commit/14a4b50ebea07402c4e6eb77b5b822fa5d71c6ee))
* remove RELEASE_PLEASE_GITHUB_TOKEN ([c1e27f5](https://github.com/nodejs/amaro/commit/c1e27f501b3f98fdf25ee3c8285470ed8ba78509))

## [1.2.2](https://github.com/nodejs/amaro/compare/v1.2.1...v1.2.2) (2026-10-20)


### Core

* skip unused transform options in strip-only mode ([4ac51d6](https://github.com/nodejs/amaro/commit/4ac51d64cffac6da99e6183fe8d6e767bb707798))
* use separate default options per mode ([2ae5622](https://github.com/nodejs/amaro/commit/2ae562294b662c52e522d257d4003931463219d6))


### Miscellaneous

* build wasm from swc v1.16.18 ([656552c](https://github.com/nodejs/amaro/commit/656552c6558c4e6c1760df47b694f1f74c2ae837))
* **deps:** bump actions/download-artifact from 8.0.1 to 8.0.2 ([b45e32e](https://github.com/nodejs/amaro/commit/b45e32eef7a55e5f78705cc0c10bf0f9c44410d6))
* **deps:** bump actions/setup-node from 7.0.0 to 7.1.0 ([3e566c7](https://github.com/nodejs/amaro/commit/3e566c713c8f50aea8187f84765bdd83107ca920))
* **deps:** bump actions/upload-artifact from 7.0.1 to 7.0.2 ([1d80992](https://github.com/nodejs/amaro/commit/1d80992750f6d15d5bf225a10b4afc695c6678c1))
* **deps:** bump actions/upload-artifact from 7.0.1 to 7.0.2 ([d758f69](https://github.com/nodejs/amaro/commit/d758f69e520e127bb8abb3efbd907b249d913378))
* **deps:** bump github/codeql-action/upload-sarif ([a80ad33](https://github.com/nodejs/amaro/commit/a80ad33c388f9a3c3720c412a6dc4e9c5864be13))
* **deps:** bump github/codeql-action/upload-sarif ([95280ab](https://github.com/nodejs/amaro/commit/95280abb207b4181546efe51f5c13034f0dbe26b))
* **deps:** bump ossf/scorecard-action from 2.4.4 to 2.5.0 ([2f33f83](https://github.com/nodejs/amaro/commit/2f33f83cb9416d65145366b1392df287f322d09c))
* **deps:** bump serde_json ([755a09e](https://github.com/nodejs/amaro/commit/755a09e01d57acebd3391e0058270f7d77fad880))
* **deps:** bump step-security/harden-runner from 2.21.1 to 2.22.1 ([9b0ccf1](https://github.com/nodejs/amaro/commit/9b0ccf1e808f84b5c9c088a9e4831962905dee24))
* **deps:** bump the swc group in /crates/amaro with 3 updates ([49c6da0](https://github.com/nodejs/amaro/commit/49c6da0c8b3225266ac91427a54c363ad66feb72))
* self-maintain Node.js features ([1d7e012](https://github.com/nodejs/amaro/commit/1d7e0126f3e601103d93586a6f872144f2789dad))
* update swc to v1.16.18 ([4caa87c](https://github.com/nodejs/amaro/commit/4caa87cda978f25211499266fcc99e637c582ebc))

## [1.2.1](https://github.com/nodejs/amaro/compare/v1.2.0...v1.2.1) (2026-09-21)


### Miscellaneous

* bundle ([264781f](https://github.com/nodejs/amaro/commit/264781f1c67c9d0ef185cfdf187a829252836ef7))
* bundle ([6222515](https://github.com/nodejs/amaro/commit/62225158ebb56148da3641166d5b22de07c4a3b1))
* **deps:** bump docker/setup-buildx-action from 4.3.0 to 4.4.1 ([d709707](https://github.com/nodejs/amaro/commit/d7097072a3f429a433e5269467f0ff4847a81a79))
* **deps:** bump github/codeql-action/upload-sarif ([f9b830e](https://github.com/nodejs/amaro/commit/f9b830e39757d2f1023e0b1f1257d8d415535f2a))

## [1.2.0](https://github.com/nodejs/amaro/compare/v1.1.11...v1.2.0) (2026-09-14)


### Features

* use `binding_nodejs_support_wasm` ([30fa9bd](https://github.com/nodejs/amaro/commit/30fa9bddeffbec38209ad7e82cd4b63bf2a3a3a2))


### Miscellaneous

* **deps:** bump actions/checkout from 7.0.0 to 7.0.1 ([6e8fc1c](https://github.com/nodejs/amaro/commit/6e8fc1cb3cc42b25e8c48fcadd14455ed7c5d134))
* **deps:** bump actions/setup-node from 6.4.0 to 7.0.0 ([1154f5c](https://github.com/nodejs/amaro/commit/1154f5c0e11e6279c6334035b895df2d3750dfe9))
* **deps:** bump docker/setup-buildx-action from 4.2.0 to 4.3.0 ([3b0ceb1](https://github.com/nodejs/amaro/commit/3b0ceb1ae7208763181b1f5924dcd5b0971983e3))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.20 to 2.1.1 ([fdf6b1e](https://github.com/nodejs/amaro/commit/fdf6b1ed5c84fd7921ec754f91967e0a4a123532))
* **deps:** bump github/codeql-action/upload-sarif ([a6ab544](https://github.com/nodejs/amaro/commit/a6ab5446e0c57eca1819a8afa1b002a42531a034))
* **deps:** bump ossf/scorecard-action from 2.4.3 to 2.4.4 ([59996dd](https://github.com/nodejs/amaro/commit/59996dd4a0db438ba4dda8f332d5a84b2ae6a90e))
* **deps:** bump step-security/harden-runner from 2.19.4 to 2.20.0 ([9c74ea0](https://github.com/nodejs/amaro/commit/9c74ea093bcfdf96e9b4098e35f102bdc6272bdc))
* **deps:** bump step-security/harden-runner from 2.20.0 to 2.21.0 ([9e9f25b](https://github.com/nodejs/amaro/commit/9e9f25b061fbfa35b4442abb4877fbe3b7596e81))
* **deps:** bump step-security/harden-runner from 2.21.0 to 2.21.1 ([2769444](https://github.com/nodejs/amaro/commit/27694442b862587c459155373560dc89e5094fa9))
* update swc ([91232f4](https://github.com/nodejs/amaro/commit/91232f4097e428f8982d1fc96676f74a809ddf41))

## [1.1.11](https://github.com/nodejs/amaro/compare/v1.1.10...v1.1.11) (2026-07-16)


### Bug Fixes

* **ci:** resolve security audit failures ([a5f2d83](https://github.com/nodejs/amaro/commit/a5f2d83842caa3cacefebf0fa9785068c107b1d8))


### Miscellaneous

* build wasm from swc v1.15.41 ([54d4e1f](https://github.com/nodejs/amaro/commit/54d4e1fd31e3d6efa5ca3ba9b4631ab2cdd70c0b))
* build wasm from swc v1.15.43 ([48deee9](https://github.com/nodejs/amaro/commit/48deee9fd87ddda088036a32400ae91c16f2a43a))
* **ci:** ignore anyhow advisory ([a9c4bd3](https://github.com/nodejs/amaro/commit/a9c4bd35651533294146dcfa90f931e30b2d0bfe))
* **ci:** ignore crossbeam-epoch advisory ([b2b1679](https://github.com/nodejs/amaro/commit/b2b167970eac700fc5e3a49a7bb8fae906218812))
* **deps:** bump actions/checkout from 6.0.2 to 6.0.3 ([4eb698d](https://github.com/nodejs/amaro/commit/4eb698d516dd4e15b5c073e7ac56da977387e3ce))
* **deps:** bump actions/checkout from 6.0.3 to 7.0.0 ([7b5616c](https://github.com/nodejs/amaro/commit/7b5616c32c5cf6c9685b82ddbf792bfdee5e3e8e))
* **deps:** bump docker/setup-buildx-action from 4.1.0 to 4.2.0 ([ee3759a](https://github.com/nodejs/amaro/commit/ee3759af4c6edc8315f931e8ea1e3c46b7e984cd))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.19 to 2.0.20 ([2ea3d54](https://github.com/nodejs/amaro/commit/2ea3d54b229fa991f78f4e8063961c06cd992eb5))
* **deps:** bump github/codeql-action from 4.36.0 to 4.36.2 ([2e02cb1](https://github.com/nodejs/amaro/commit/2e02cb1633e4cd0605307aeb4f60f21cf68f25d2))
* **deps:** bump github/codeql-action/analyze from 4.36.2 to 4.37.0 ([e15371f](https://github.com/nodejs/amaro/commit/e15371f87fb4b54315fc386939b3d86e6f92f088))
* **deps:** bump github/codeql-action/upload-sarif ([b63d300](https://github.com/nodejs/amaro/commit/b63d3009fcf1fc41108bd9080e5203ff01083043))
* update swc to v1.15.41 ([b5c4244](https://github.com/nodejs/amaro/commit/b5c4244ffb02a99f74bf1fbfb8a2f84b11f67943))
* update swc to v1.15.43 ([e642d3d](https://github.com/nodejs/amaro/commit/e642d3d61e9422302831e6e8c2916744fa2a48d5))

## [1.1.10](https://github.com/nodejs/amaro/compare/v1.1.9...v1.1.10) (2026-05-26)


### Miscellaneous

* build wasm from swc v1.15.33 ([626debc](https://github.com/nodejs/amaro/commit/626debcc64470085b575b6b621440a3d83b39d9d))
* build wasm from swc v1.15.40 ([04c080d](https://github.com/nodejs/amaro/commit/04c080d855dbde3321d0864cb2dc456a28eab4e2))
* declare workflow-level contents: read on ci and build-swc ([a147e52](https://github.com/nodejs/amaro/commit/a147e52e0555a8502fb52d4b59df50497957b738))
* **deps:** bump docker/setup-buildx-action from 4.0.0 to 4.1.0 ([e51115b](https://github.com/nodejs/amaro/commit/e51115be6822ade8f1450b72820ebefc008bb8de))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.15 to 2.0.19 ([80a7332](https://github.com/nodejs/amaro/commit/80a733262798eff1fc3034ab1479d95cf4487203))
* **deps:** bump github/codeql-action from 4.35.2 to 4.35.4 ([7f1ee48](https://github.com/nodejs/amaro/commit/7f1ee486f5fddb4f83db51f53373d9ed027a8cd7))
* **deps:** bump github/codeql-action from 4.35.4 to 4.36.0 ([5eb6bc7](https://github.com/nodejs/amaro/commit/5eb6bc74f3dcbaf063eefd87cdb616957859528b))
* **deps:** bump googleapis/release-please-action from 4.4.1 to 5.0.0 ([5b35ea8](https://github.com/nodejs/amaro/commit/5b35ea8cb891696154679685627e9c5bc2479749))
* **deps:** bump step-security/harden-runner from 2.18.0 to 2.19.1 ([5d24781](https://github.com/nodejs/amaro/commit/5d24781db3cef38f101fb9489e408cc3427d50d4))
* **deps:** bump step-security/harden-runner from 2.19.1 to 2.19.4 ([271d785](https://github.com/nodejs/amaro/commit/271d785fc6e323864f95f9e92d1f0e8b683936d2))
* update swc to v1.15.33 ([0b909f8](https://github.com/nodejs/amaro/commit/0b909f8d9d91883db700db270eb530f7fb092244))
* update swc to v1.15.40 ([f5a64f3](https://github.com/nodejs/amaro/commit/f5a64f3e2110ba8e1e16eda745f30d443f96e425))

## [1.1.9](https://github.com/nodejs/amaro/compare/v1.1.8...v1.1.9) (2026-04-29)


### Core

* remove mention of node_modules ([2b4249f](https://github.com/nodejs/amaro/commit/2b4249fb0b29e5dc556de232089e492de1093763))


### Miscellaneous

* build wasm from swc v1.15.21 ([dfd333f](https://github.com/nodejs/amaro/commit/dfd333f371462984937bb3543ed84b86a5e41f66))
* build wasm from swc v1.15.24 ([6eba3b9](https://github.com/nodejs/amaro/commit/6eba3b952074b7531b05e7dd5bb5bf4da784193e))
* build wasm from swc v1.15.30 ([10f015a](https://github.com/nodejs/amaro/commit/10f015aee3d0992bc283c31943f43df970eae4cb))
* **deps:** bump actions/setup-node from 6.2.0 to 6.3.0 ([b4b9d53](https://github.com/nodejs/amaro/commit/b4b9d53753e61ecfd288f732a70c442e70447381))
* **deps:** bump actions/setup-node from 6.3.0 to 6.4.0 ([a5b009a](https://github.com/nodejs/amaro/commit/a5b009a0773bffc79d26241d4f1e2c239e54f839))
* **deps:** bump actions/upload-artifact from 7.0.0 to 7.0.1 ([3a1b232](https://github.com/nodejs/amaro/commit/3a1b232e3e904a40272f12c7d2a70d12f23788d3))
* **deps:** bump biomejs/setup-biome from 2.7.0 to 2.7.1 ([db5c7ad](https://github.com/nodejs/amaro/commit/db5c7ad43e3b49dab8ddfcc3a39c1236e45d2c69))
* **deps:** bump docker/setup-buildx-action from 3.12.0 to 4.0.0 ([f39649c](https://github.com/nodejs/amaro/commit/f39649c298d3d59e083ed69fba7f8f58162ac8b1))
* **deps:** bump github/codeql-action from 4.32.6 to 4.34.1 ([bbc38d5](https://github.com/nodejs/amaro/commit/bbc38d5f6c354ae2f3c40ea08c4ceeb74da41116))
* **deps:** bump github/codeql-action from 4.34.1 to 4.35.1 ([f169d7d](https://github.com/nodejs/amaro/commit/f169d7d909f5608ea5e6a276672e5fb52807f989))
* **deps:** bump github/codeql-action from 4.35.1 to 4.35.2 ([8906d16](https://github.com/nodejs/amaro/commit/8906d1672b40f39dfa357c5e673b518e85786b1d))
* **deps:** bump googleapis/release-please-action from 4.4.0 to 4.4.1 ([97e8bb7](https://github.com/nodejs/amaro/commit/97e8bb726f9217c6099324757dd55468a2315408))
* **deps:** bump step-security/harden-runner from 2.15.0 to 2.15.1 ([1037205](https://github.com/nodejs/amaro/commit/1037205427fcebd54aecf942688e6c0aff742273))
* **deps:** bump step-security/harden-runner from 2.15.1 to 2.16.0 ([169e82e](https://github.com/nodejs/amaro/commit/169e82e4093ff49882f4afedf756649a47a10e5d))
* **deps:** bump step-security/harden-runner from 2.16.0 to 2.16.1 ([9c2d95f](https://github.com/nodejs/amaro/commit/9c2d95f0e1b825239b6e5ce59c7a140ae44a506f))
* **deps:** bump step-security/harden-runner from 2.16.1 to 2.17.0 ([797d9c2](https://github.com/nodejs/amaro/commit/797d9c238fd615e4f4a881777aac305d81ef12aa))
* **deps:** bump step-security/harden-runner from 2.17.0 to 2.18.0 ([b88f27a](https://github.com/nodejs/amaro/commit/b88f27ae0c8e41338e79e9d108db396e3f8800f4))
* update swc to v1.15.21 ([3a1702b](https://github.com/nodejs/amaro/commit/3a1702bfedaeddd9e9787cf4b5b652bc6e944d48))
* update swc to v1.15.24 ([402f99e](https://github.com/nodejs/amaro/commit/402f99e17a58924970decacdc9738e08e07958e6))
* update swc to v1.15.30 ([f0645e2](https://github.com/nodejs/amaro/commit/f0645e2590742d472ebab7af5e53edab4c635120))

## [1.1.8](https://github.com/nodejs/amaro/compare/v1.1.7...v1.1.8) (2026-03-07)


### Core

* document module.register bootstrap usage ([54e41ae](https://github.com/nodejs/amaro/commit/54e41ae4e7acaf9dd4b4d4a42fad07daa3ad3144))


### Miscellaneous

* build wasm from swc v1.15.18 ([d1b7913](https://github.com/nodejs/amaro/commit/d1b7913e6637e8e59e6701f1d6bbc16f21c11e53))
* **deps:** bump actions/upload-artifact from 6.0.0 to 7.0.0 ([ae100d5](https://github.com/nodejs/amaro/commit/ae100d5b05e6f5eb1b13772dec2d6789455e5797))
* **deps:** bump github/codeql-action from 4.31.11 to 4.32.0 ([6eaf6e2](https://github.com/nodejs/amaro/commit/6eaf6e246b395918f318f8706a71c55f677d8f2f))
* **deps:** bump github/codeql-action from 4.32.0 to 4.32.4 ([fe485f3](https://github.com/nodejs/amaro/commit/fe485f344ae2070fa49a7fbf4e8a447fcf7c96f1))
* **deps:** bump step-security/harden-runner from 2.14.0 to 2.14.1 ([59f14b8](https://github.com/nodejs/amaro/commit/59f14b8fe7b30fa42e1f347b8de25828e1f669b7))
* **deps:** bump step-security/harden-runner from 2.14.1 to 2.14.2 ([c996ca6](https://github.com/nodejs/amaro/commit/c996ca65f4b060cb6667bb5fc4cd1c9f9bf613d4))
* **deps:** bump step-security/harden-runner from 2.14.2 to 2.15.0 ([7b02116](https://github.com/nodejs/amaro/commit/7b02116191f313226e33e94cf7dc9926dbbc7e49))
* update swc to v1.15.18 ([f5f0229](https://github.com/nodejs/amaro/commit/f5f02290c24feac3ca214e43577b04907e151694))

## [1.1.7](https://github.com/nodejs/amaro/compare/v1.1.6...v1.1.7) (2026-02-01)


### Bug Fixes

* keep some testing deps ([d7324ec](https://github.com/nodejs/amaro/commit/d7324ec424453a42d9de6cfd192e27df1ec8497e))
* use detected format ([cf1e097](https://github.com/nodejs/amaro/commit/cf1e0975490823b1cf772c65c100ee82b55502c3))


### Core

* ignore codeql swc test folder ([b2a1704](https://github.com/nodejs/amaro/commit/b2a170499b7c3b112f592e44dd324b0bcdf43e1b))


### Miscellaneous

* build wasm from swc v1.15.11 ([717883b](https://github.com/nodejs/amaro/commit/717883b050ab908fe7648cfdcc70d15266c12677))
* **deps:** update deny.toml to support swc v1.15.11 ([ef34018](https://github.com/nodejs/amaro/commit/ef3401856ae1011880164655d3234b574e8bccb9))
* remove test file from swc ([f305fd7](https://github.com/nodejs/amaro/commit/f305fd745d75bc8d1e3a955076662f7827d6f8f0))
* update swc to v1.15.11 ([10f1d19](https://github.com/nodejs/amaro/commit/10f1d197686ae59db83d9e60be227ee835660130))

## [1.1.6](https://github.com/nodejs/amaro/compare/v1.1.5...v1.1.6) (2026-01-27)


### Bug Fixes

* broken swc update workflow ([5c3028b](https://github.com/nodejs/amaro/commit/5c3028b29b26b285cb57c78aa492a3edefa2a047))
* typo in warning ([efe98d6](https://github.com/nodejs/amaro/commit/efe98d64ff6988b085ab2dd5742cbb80d658a62a))


### Core

* yield to warnings printer ([25e2f9c](https://github.com/nodejs/amaro/commit/25e2f9c36796e7222ed05fc753d77f2e322f661e))


### Miscellaneous

* build wasm from swc v1.14.0 ([e40c997](https://github.com/nodejs/amaro/commit/e40c9973e72080e8e21a67f81935e9f82bf1517b))
* **deps:** bump actions/checkout from 5.0.0 to 6.0.0 ([a5b13c1](https://github.com/nodejs/amaro/commit/a5b13c175405df5c4d0d179b933ff3adb3882f59))
* **deps:** bump actions/checkout from 6.0.0 to 6.0.1 ([6d3b709](https://github.com/nodejs/amaro/commit/6d3b709d0df47484e0f3d77ce03ffdf3f8e2ac9f))
* **deps:** bump actions/checkout from 6.0.1 to 6.0.2 ([839639a](https://github.com/nodejs/amaro/commit/839639ad82ee38470d5d0031a5efa6dc42db365b))
* **deps:** bump actions/setup-node from 6.0.0 to 6.1.0 ([b04daa0](https://github.com/nodejs/amaro/commit/b04daa0c0a52d1ebdf6da6c6a0a0ddce7edc0784))
* **deps:** bump actions/setup-node from 6.1.0 to 6.2.0 ([fdea1dc](https://github.com/nodejs/amaro/commit/fdea1dc6983399b61c156d690deb77cf35c7f29a))
* **deps:** bump actions/upload-artifact from 5.0.0 to 6.0.0 ([dfae692](https://github.com/nodejs/amaro/commit/dfae692c15ebb4cbc5ec8e91f9170110b8328f57))
* **deps:** bump biomejs/setup-biome from 2.6.0 to 2.7.0 ([3f29692](https://github.com/nodejs/amaro/commit/3f296925de55b50ca2b84aa0f3f60667a0e5c633))
* **deps:** bump docker/setup-buildx-action from 3.11.1 to 3.12.0 ([74c731d](https://github.com/nodejs/amaro/commit/74c731d448986be7ff53e93580eaf051365c75d9))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.13 to 2.0.14 ([aca22a0](https://github.com/nodejs/amaro/commit/aca22a0ccd961ab683cd68f24d906f0c5e17cd5e))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.14 to 2.0.15 ([252e36d](https://github.com/nodejs/amaro/commit/252e36d5fda97b66cd71e342ff5f8fbb7f442d7e))
* **deps:** bump github/codeql-action from 4.31.0 to 4.31.2 ([9b58426](https://github.com/nodejs/amaro/commit/9b58426d45df80d42499c1b2ad3b59140ce8b532))
* **deps:** bump github/codeql-action from 4.31.10 to 4.31.11 ([5df8406](https://github.com/nodejs/amaro/commit/5df840626d20fc38332dc12852736033a5a812bc))
* **deps:** bump github/codeql-action from 4.31.2 to 4.31.4 ([f2db15a](https://github.com/nodejs/amaro/commit/f2db15a0a3a0b44b175a901cdfe2f579f6c8aedc))
* **deps:** bump github/codeql-action from 4.31.4 to 4.31.5 ([312206a](https://github.com/nodejs/amaro/commit/312206ace4a3e3b46a331e23269cf0c8661ad5fb))
* **deps:** bump github/codeql-action from 4.31.5 to 4.31.7 ([f660bd1](https://github.com/nodejs/amaro/commit/f660bd1aad9989be9ec364a82e8ff0b6d5c36e92))
* **deps:** bump github/codeql-action from 4.31.7 to 4.31.9 ([e3ef06e](https://github.com/nodejs/amaro/commit/e3ef06e2c5681c43cdcb88b01f9590aa8a0c9eee))
* **deps:** bump step-security/harden-runner from 2.13.1 to 2.13.2 ([bae37cc](https://github.com/nodejs/amaro/commit/bae37cc663c4e2efe040c23e5c98ab4e5c4af65a))
* **deps:** bump step-security/harden-runner from 2.13.2 to 2.13.3 ([f888a3a](https://github.com/nodejs/amaro/commit/f888a3a91a5da952a338dbe7d803647610ab40fe))
* **deps:** bump step-security/harden-runner from 2.13.3 to 2.14.0 ([9a9f8a9](https://github.com/nodejs/amaro/commit/9a9f8a9125810c7ae33bde904d12fef99a6c6d69))
* ignore deps folder ([8577127](https://github.com/nodejs/amaro/commit/8577127b21544156dd893fce3e372e4feb0c07da))
* include crates ([bda0581](https://github.com/nodejs/amaro/commit/bda0581c1f23061e15e4af7837c108816df9140a))
* update documentation to reflect changes in --experimental-strip-types ([29c8323](https://github.com/nodejs/amaro/commit/29c832334f41941b293264329c89ba005a541214))
* update swc to v1.14.0 ([b7dbf1a](https://github.com/nodejs/amaro/commit/b7dbf1a8ef59995b707529ad423fcb9076dc2bd2))
* update ubuntu image and use nvmrc ([896bd90](https://github.com/nodejs/amaro/commit/896bd901b4feeb236b8950ec68ac2a6de1e89400))

## [1.1.5](https://github.com/nodejs/amaro/compare/v1.1.4...v1.1.5) (2025-10-27)


### Miscellaneous

* build wasm from swc v1.13.5 ([4254372](https://github.com/nodejs/amaro/commit/4254372169c581c39a7544e3d4a4c4ecd766056b))
* **deps:** bump actions/setup-node from 5.0.0 to 6.0.0 ([eda770f](https://github.com/nodejs/amaro/commit/eda770f0b64c1000f6a9d13c36a57739b7227f20))
* **deps:** bump actions/upload-artifact from 4.6.2 to 5.0.0 ([807cf99](https://github.com/nodejs/amaro/commit/807cf99d646617f1f1eba92d885094324c301db9))
* **deps:** bump github/codeql-action from 3.30.3 to 3.30.6 ([a00453f](https://github.com/nodejs/amaro/commit/a00453f20bc110be7238ff3f2565a2755497322d))
* **deps:** bump github/codeql-action from 3.30.6 to 4.30.8 ([e142053](https://github.com/nodejs/amaro/commit/e142053f1720f261c9278d374697e771a4cafaa8))
* **deps:** bump github/codeql-action from 4.30.8 to 4.30.9 ([41d3071](https://github.com/nodejs/amaro/commit/41d3071d92004350ab268baf295841b9b42273c8))
* **deps:** bump github/codeql-action from 4.30.9 to 4.31.0 ([e495ebe](https://github.com/nodejs/amaro/commit/e495ebe90ab3c49804d67cbc3327a8a93a945ff9))
* **deps:** bump googleapis/release-please-action from 4.3.0 to 4.4.0 ([29afd53](https://github.com/nodejs/amaro/commit/29afd53858aaabdf7b96ccc3f852544daafac50c))
* **deps:** bump ossf/scorecard-action from 2.4.2 to 2.4.3 ([9177832](https://github.com/nodejs/amaro/commit/9177832f018adeec6ccab6ee56d612826eb98116))
* enable OIDC for publishing ([13ca0a4](https://github.com/nodejs/amaro/commit/13ca0a480c7a02f6db19c726243340692d33f499))
* update swc to v1.13.5 ([37ce8a8](https://github.com/nodejs/amaro/commit/37ce8a8fac6d803cc75f8eaca06d95769e910a28))

## [1.1.4](https://github.com/nodejs/amaro/compare/v1.1.3...v1.1.4) (2025-09-28)


### Miscellaneous

* build wasm from swc v1.13.20 ([f382d8a](https://github.com/nodejs/amaro/commit/f382d8a352f4ff463038f6064a662d58a747d5e2))
* update swc to v1.13.20 ([9a8bc4c](https://github.com/nodejs/amaro/commit/9a8bc4c3abc5cae646d7285de134e391c47c0580))

## [1.1.3](https://github.com/nodejs/amaro/compare/v1.1.2...v1.1.3) (2025-09-26)


### Core

* add snapshot for short-circuit assignments ([e8b2a13](https://github.com/nodejs/amaro/commit/e8b2a13326034c549b22671c09dc46fb7d3da6f3))


### Miscellaneous

* build wasm from swc v1.13.19 ([57fd6b6](https://github.com/nodejs/amaro/commit/57fd6b6a9c05a9da44855b50fbcfed2e3ce23271))
* **deps:** bump actions/setup-node from 4.4.0 to 5.0.0 ([ee5beed](https://github.com/nodejs/amaro/commit/ee5beed46957977de1f054973087673dde3fca73))
* **deps:** bump github/codeql-action from 3.29.11 to 3.30.3 ([cb98cb8](https://github.com/nodejs/amaro/commit/cb98cb8cd00e3b70f3d0ba906d566498fa4e74bd))
* **deps:** bump step-security/harden-runner from 2.13.0 to 2.13.1 ([37bcf71](https://github.com/nodejs/amaro/commit/37bcf7109dc437f9cb055c8e64d96aa7d591bf29))
* update swc to v1.13.19 ([02c1709](https://github.com/nodejs/amaro/commit/02c1709ea7a9e89a5799022dba3f03d86d776bfa))

## [1.1.2](https://github.com/nodejs/amaro/compare/v1.1.1...v1.1.2) (2025-08-25)


### Miscellaneous

* build wasm from swc v1.13.2 ([831c6fa](https://github.com/nodejs/amaro/commit/831c6fa416ba98e1eb3fb261c00233af2b5733a2))
* build wasm from swc v1.13.3 ([a1155b5](https://github.com/nodejs/amaro/commit/a1155b5daf043f0aad4e16da35518b1dc53feef0))
* build wasm from swc v1.13.5 ([980a0be](https://github.com/nodejs/amaro/commit/980a0be549df3934658ad64c10886f320be2dee7))
* **deps:** bump actions/checkout from 4.2.2 to 5.0.0 ([bcc65c7](https://github.com/nodejs/amaro/commit/bcc65c70fe50e36665d2a1b9d5963424a0e98885))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.12 to 2.0.13 ([4b7e09f](https://github.com/nodejs/amaro/commit/4b7e09ffd1ec7f627e277217c487aa6941709d89))
* **deps:** bump github/codeql-action from 3.29.2 to 3.29.4 ([55bb450](https://github.com/nodejs/amaro/commit/55bb450284cbaa1fa8431ee3643a33143266b16c))
* **deps:** bump github/codeql-action from 3.29.4 to 3.29.5 ([594f836](https://github.com/nodejs/amaro/commit/594f836d15900864e4313f48687321ecd41f9130))
* **deps:** bump github/codeql-action from 3.29.7 to 3.29.9 ([4e21518](https://github.com/nodejs/amaro/commit/4e21518b45b01383d12c39b568b7556f6170dfca))
* **deps:** bump github/codeql-action from 3.29.9 to 3.29.11 ([91540b3](https://github.com/nodejs/amaro/commit/91540b312931bfa013a760846875792046ce272a))
* **deps:** bump googleapis/release-please-action from 4.2.0 to 4.3.0 ([b6b7b37](https://github.com/nodejs/amaro/commit/b6b7b37f5bd16de3d8abc61d663a9c1041af3c0c))
* update swc to v1.13.2 ([3b656ec](https://github.com/nodejs/amaro/commit/3b656eccde1e345a8d1e0ab7fd9330a6868dc32f))
* update swc to v1.13.3 ([1ea9b80](https://github.com/nodejs/amaro/commit/1ea9b80851058e7eb45912abf377ddb41ea458d3))
* update swc to v1.13.5 ([a44b97d](https://github.com/nodejs/amaro/commit/a44b97d70c6994893aed6753d22dcba01e2ed328))

## [1.1.1](https://github.com/nodejs/amaro/compare/v1.1.0...v1.1.1) (2025-07-21)


### Bug Fixes

* set home env docker image ([bd31e17](https://github.com/nodejs/amaro/commit/bd31e17d2449d09564ef5222b755c355526f0eb0))


### Core

* add snapshot for import/export type declarations ([1f6e083](https://github.com/nodejs/amaro/commit/1f6e0839d8262dc959f54832a40695ee4a115992))
* strip private properties overload ([8b6498d](https://github.com/nodejs/amaro/commit/8b6498dac2ebef1d1103e25a0b86fbb4cfa3145f))


### Miscellaneous

* add wasm build action ([d6fab7c](https://github.com/nodejs/amaro/commit/d6fab7c64dc6a85b1c47db4bd8bf25b083072fe1))
* build wasm from swc v1.12.11 ([f599c29](https://github.com/nodejs/amaro/commit/f599c29cedd6bcd91642d1c28dfe4893230439f9))
* build wasm from swc v1.12.7 ([8265b58](https://github.com/nodejs/amaro/commit/8265b583c80dbd734931041f9a485c4787b0531e))
* build wasm from swc v1.13.0 ([a6d74c3](https://github.com/nodejs/amaro/commit/a6d74c371a443faedbf7c4fc9e7e3004d31d29bc))
* build wasm from swc v1.13.1 ([d5c30df](https://github.com/nodejs/amaro/commit/d5c30df3149e0716ab464f960aab812292503c04))
* **deps:** bump biomejs/setup-biome from 2.5.1 to 2.6.0 ([1de4a38](https://github.com/nodejs/amaro/commit/1de4a383ce597a0280d80bc3bdfe1a152e939c3d))
* **deps:** bump docker/setup-buildx-action from 3.10.0 to 3.11.1 ([1950cbc](https://github.com/nodejs/amaro/commit/1950cbcfecda40f158755a645e7bb2acd1f21518))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.11 to 2.0.12 ([9f09b4c](https://github.com/nodejs/amaro/commit/9f09b4cf7497ca9657548956f3a561e6b2df26ef))
* **deps:** bump github/codeql-action from 3.29.0 to 3.29.2 ([b28f07f](https://github.com/nodejs/amaro/commit/b28f07fac986e2d0aa248bfc1a4abc7673db0383))
* **deps:** bump step-security/harden-runner from 2.12.1 to 2.12.2 ([6dd256c](https://github.com/nodejs/amaro/commit/6dd256ccc2648c910de231adf6dd8ed08cf7bd62))
* fix docker mount options ([a9e569f](https://github.com/nodejs/amaro/commit/a9e569feba9094949ba7d6d255d3d7b248f70774))
* fix SWC Wasm build ([61e1114](https://github.com/nodejs/amaro/commit/61e11146a87f342561ca53fffd06764806b2bbfa))
* update swc to v1.12.11 ([599170f](https://github.com/nodejs/amaro/commit/599170ffac4718dde22515e6afe95ecc9b213a27))
* update swc to v1.12.7 ([61725bb](https://github.com/nodejs/amaro/commit/61725bb40ca5c4dbc5ea28d63c945f116ef3a6a5))
* update swc to v1.13.0 ([1018b36](https://github.com/nodejs/amaro/commit/1018b368e059374a8682c1100ac6a1c55851d65d))
* update swc to v1.13.1 ([bbe3295](https://github.com/nodejs/amaro/commit/bbe3295924e1a2e2d1673f026323dcfe60731867))

## [1.1.0](https://github.com/nodejs/amaro/compare/v1.0.0...v1.1.0) (2025-06-16)


### Features

* include types in published package ([afc687c](https://github.com/nodejs/amaro/commit/afc687c2471047a3673e5b3c6efc4e6e56fadbf0))


### Miscellaneous

* add package.json keywords ([be513d3](https://github.com/nodejs/amaro/commit/be513d36fb3eef0f3e6a07446f00753a13d4dfb2))
* build wasm from swc v1.12.1 ([732c564](https://github.com/nodejs/amaro/commit/732c5641ff080cd48792ff04639392cc4fa139e6))
* **deps:** bump github/codeql-action from 3.28.19 to 3.29.0 ([91b8711](https://github.com/nodejs/amaro/commit/91b8711631ec0acf86bc231878970ebf180b2080))
* **deps:** bump step-security/harden-runner from 2.12.0 to 2.12.1 ([d4194bc](https://github.com/nodejs/amaro/commit/d4194bc2e0a77c84c2f2dd5a08ed106841a7f481))
* update swc to v1.12.1 ([a429e15](https://github.com/nodejs/amaro/commit/a429e1558a6be5f3f9ca4a78c3a7fae19d79f97b))

## [1.0.0](https://github.com/nodejs/amaro/compare/v0.5.3...v1.0.0) (2025-06-09)


### ⚠ BREAKING CHANGES

* The amaro/register loader has been removed.

### Bug Fixes

* update snapshots ([ffd272c](https://github.com/nodejs/amaro/commit/ffd272cb715cbc1bab61de25e1a990797ebd392d))


### Core

* add snapshot for advanced type-level constructs (infer, keyof, typeof) ([21e1cb2](https://github.com/nodejs/amaro/commit/21e1cb248d249eba879ba129e2a2bdcffa4eb389))
* add snapshot for satisfies expressions ([40a7cc9](https://github.com/nodejs/amaro/commit/40a7cc9137eb6636b6d775d87b1d9cf8a6473e99))


### Miscellaneous

* adds a note about monorepo workflows ([45646df](https://github.com/nodejs/amaro/commit/45646df6119ef633a96d587c1757d2b697a219da))
* build wasm from swc v1.11.31 ([743f038](https://github.com/nodejs/amaro/commit/743f0383787d08c0af42466c96bc3b59336e219f))
* **deps:** bump biomejs/setup-biome from 2.5.0 to 2.5.1 ([9e85b83](https://github.com/nodejs/amaro/commit/9e85b83a1cf961457a4c717f4946cf5427c9b28a))
* **deps:** bump github/codeql-action from 3.28.17 to 3.28.18 ([3f23676](https://github.com/nodejs/amaro/commit/3f236762dbb1063d0d51554003aa7e63d6858762))
* **deps:** bump github/codeql-action from 3.28.18 to 3.28.19 ([8a3e2e7](https://github.com/nodejs/amaro/commit/8a3e2e78e51f20f93c96bac93035f750b9191026))
* **deps:** bump ossf/scorecard-action from 2.4.1 to 2.4.2 ([928172c](https://github.com/nodejs/amaro/commit/928172c7e09314d84af8eeea5ea57c3b23c07fb5))
* fix spelling ([d74400e](https://github.com/nodejs/amaro/commit/d74400eece93876e6da3ad174e0c3b105b32c72f))
* fix typos in the documentation ([2dbcf48](https://github.com/nodejs/amaro/commit/2dbcf489c56128611e213689e947115ee576050d))
* improve docs ([7503d5d](https://github.com/nodejs/amaro/commit/7503d5d07c12d05d25b60ec9c54a0d50d3ac1896))
* remove amaro/register ([125cf70](https://github.com/nodejs/amaro/commit/125cf70c0f019148c17b36b6fd70b51ef774b558))
* update README.md to include a paragraph about type stripping in dependencies ([cd8faad](https://github.com/nodejs/amaro/commit/cd8faad7262bd3f07e0069e496e65e9cec5a8957))
* update swc to v1.11.31 ([7413f85](https://github.com/nodejs/amaro/commit/7413f855247dbb4ff18862cf222d579ba1f02cff))
* update test range to v24 ([2481905](https://github.com/nodejs/amaro/commit/2481905d55a9ea51b240186389bf74276a041ae0))

## [0.5.3](https://github.com/nodejs/amaro/compare/v0.5.2...v0.5.3) (2025-05-05)


### Miscellaneous

* build wasm from swc v1.11.22 ([843e731](https://github.com/nodejs/amaro/commit/843e73114e12c2255f0b877cf3e8a1db5fcf6071))
* build wasm from swc v1.11.24 ([b1a6aba](https://github.com/nodejs/amaro/commit/b1a6aba3cbeeda3de40f62b9db6dae748a83e2eb))
* **deps:** bump github/codeql-action from 3.28.15 to 3.28.16 ([040c03c](https://github.com/nodejs/amaro/commit/040c03c25b9042d52f6688c22cc74261a940f00b))
* **deps:** bump github/codeql-action from 3.28.16 to 3.28.17 ([44f47cf](https://github.com/nodejs/amaro/commit/44f47cf0904990ed0f1737f8f4410347ab742545))
* **deps:** bump step-security/harden-runner from 2.11.1 to 2.12.0 ([11821f8](https://github.com/nodejs/amaro/commit/11821f837bbc7f2d057b3e2e90e483836da812f7))
* update swc to v1.11.22 ([ba05a1d](https://github.com/nodejs/amaro/commit/ba05a1dbdf3f54fbbcbbc7cc0486557f21a581bf))
* update swc to v1.11.24 ([67160ae](https://github.com/nodejs/amaro/commit/67160ae3bec164d2c86f2c0fae707dc437f9ce0c))

## [0.5.2](https://github.com/nodejs/amaro/compare/v0.5.1...v0.5.2) (2025-04-14)


### Core

* check deeply nested expression oob ([317a736](https://github.com/nodejs/amaro/commit/317a736593ec14496744fd279f241316d486b6cf))


### Miscellaneous

* build wasm from swc v1.11.16 ([8c04615](https://github.com/nodejs/amaro/commit/8c04615b3c4969f82582c628b4392dced8fb37e2))
* build wasm from swc v1.11.20 ([d53b148](https://github.com/nodejs/amaro/commit/d53b1480f669a20fe37a1bac36580c2ae7192b39))
* build wasm from swc v1.11.21 ([e2d86e8](https://github.com/nodejs/amaro/commit/e2d86e83ce2a170ff349081d3a34b7e01ec3b945))
* **deps:** bump actions/setup-node from 4.3.0 to 4.4.0 ([12e149b](https://github.com/nodejs/amaro/commit/12e149b53385e9f7301acc9d3d68b25cb6f44bc5))
* **deps:** bump github/codeql-action from 3.28.13 to 3.28.15 ([460fa7e](https://github.com/nodejs/amaro/commit/460fa7e06b1b78c0d231a6e23dc71fe0bf65584d))
* **deps:** bump step-security/harden-runner from 2.11.0 to 2.11.1 ([c880281](https://github.com/nodejs/amaro/commit/c880281bbe98bbae5cfe50bde57a5dd882552e16))
* update swc to v1.11.16 ([744fd41](https://github.com/nodejs/amaro/commit/744fd41c509448275bfb37a4e7647a8f7c4a102c))
* update swc to v1.11.20 ([e9f2c78](https://github.com/nodejs/amaro/commit/e9f2c784836d5d508ab2b979cfdec5bd2eea20bd))
* update swc to v1.11.21 ([789f5b7](https://github.com/nodejs/amaro/commit/789f5b77627552585bb066bb5e1aa8fabf98866f))

## [0.5.1](https://github.com/nodejs/amaro/compare/v0.5.0...v0.5.1) (2025-04-01)


### Bug Fixes

* use correct path in error message ([78f9192](https://github.com/nodejs/amaro/commit/78f9192d10ce2a7015b8348ab685a5a365345d70))


### Core

* update test for lateset swc ([722f8ba](https://github.com/nodejs/amaro/commit/722f8ba63caba00d2764420db0d5362a528519e1))


### Miscellaneous

* build wasm from swc v1.11.13 ([a483bef](https://github.com/nodejs/amaro/commit/a483befbafe299fcabd61963e19f04ff8f29b1d6))
* build wasm from swc v1.11.15 ([a1478a5](https://github.com/nodejs/amaro/commit/a1478a5b571ab2ff370477ca5af2aea4565d3277))
* create CODEOWNERS file ([0fb76e8](https://github.com/nodejs/amaro/commit/0fb76e8e89cf692f0224a5f304be094e1236921f))
* **deps:** bump actions/upload-artifact from 4.6.1 to 4.6.2 ([fab71f5](https://github.com/nodejs/amaro/commit/fab71f5f936857e39d0aaeb4b917d4435d5fc718))
* **deps:** bump biomejs/setup-biome from 2.3.0 to 2.5.0 ([b56fa04](https://github.com/nodejs/amaro/commit/b56fa049cf7d6605302ed003860064e1a9c99fa9))
* **deps:** bump github/codeql-action from 3.28.11 to 3.28.12 ([06ead41](https://github.com/nodejs/amaro/commit/06ead4152d1d012787fc9279e260029a5294dcb1))
* **deps:** bump github/codeql-action from 3.28.12 to 3.28.13 ([e51cb7f](https://github.com/nodejs/amaro/commit/e51cb7fbe5fec1ada483ad29cbcebe93d3aff6d8))
* update swc to v1.11.13 ([70b71c3](https://github.com/nodejs/amaro/commit/70b71c3721d76b36b9fff308cd0ec8daa43903bb))
* update swc to v1.11.15 ([29d4c2d](https://github.com/nodejs/amaro/commit/29d4c2dc63ac9c69f072471a101cf77d823b3677))

## [0.5.0](https://github.com/nodejs/amaro/compare/v0.4.1...v0.5.0) (2025-03-23)


### Features

* build error snippet manually ([ca68f6b](https://github.com/nodejs/amaro/commit/ca68f6bc672664de35ccac29dd0afef0cb19511d))


### Core

* check nested generics are handled correctly ([9c7580a](https://github.com/nodejs/amaro/commit/9c7580acde7a2a068a3aebb3740a1aca07f5550d))
* drop --experimental-test-snapshots ([1894330](https://github.com/nodejs/amaro/commit/1894330ef910942a7933c9abb4e8b381e805226f))


### Miscellaneous

* build wasm from swc v1.11.12 ([9d86a02](https://github.com/nodejs/amaro/commit/9d86a021c3fda994d02563534c4c374ccb54fe94))
* build wasm from swc v1.11.9 ([34311ed](https://github.com/nodejs/amaro/commit/34311ed60c87d8675e943c12e1c7a52129aeb03c))
* **deps:** bump actions/setup-node from 4.2.0 to 4.3.0 ([e8f9760](https://github.com/nodejs/amaro/commit/e8f9760e6378755079c5d903232ee3f8c7519d50))
* **deps:** bump docker/setup-buildx-action from 3.9.0 to 3.10.0 ([d44959c](https://github.com/nodejs/amaro/commit/d44959c66950965d91221c86fb69b9e7be14b7e9))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.10 to 2.0.11 ([d477d0d](https://github.com/nodejs/amaro/commit/d477d0db712da16fd0613b92a29fd9b08e573a79))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.5 to 2.0.6 ([0d89338](https://github.com/nodejs/amaro/commit/0d893382e2b4791f088d97eeb8016a12151e8fc3))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.6 to 2.0.10 ([c2a1506](https://github.com/nodejs/amaro/commit/c2a150695ea7fa1670a3159336eb8cfc5783d47d))
* **deps:** bump github/codeql-action from 3.28.10 to 3.28.11 ([05679c1](https://github.com/nodejs/amaro/commit/05679c18ecfc77c9b0b1cb21867a2d71533882d7))
* **deps:** bump googleapis/release-please-action from 4.1.3 to 4.1.4 ([597a8e1](https://github.com/nodejs/amaro/commit/597a8e11d5080ea3c767347ad825f8518a7e1150))
* **deps:** bump googleapis/release-please-action from 4.1.4 to 4.2.0 ([61dca14](https://github.com/nodejs/amaro/commit/61dca1481bc56f9a13ab6e0d81e206ffa4b0e7be))
* document amaro as loader ([1094c02](https://github.com/nodejs/amaro/commit/1094c0275116e3510c62141ebd0c97e95e801f29))
* update swc to v1.11.12 ([b7f663b](https://github.com/nodejs/amaro/commit/b7f663ba1e3e49cc73f8218b6649a1bef63a3531))
* update swc to v1.11.9 ([2b4a2df](https://github.com/nodejs/amaro/commit/2b4a2df52b6867559f639ef3c29dd96f0af69b5a))

## [0.4.1](https://github.com/nodejs/amaro/compare/v0.4.0...v0.4.1) (2025-02-28)


### Core

* make sure the right error is emitted ([9695cf8](https://github.com/nodejs/amaro/commit/9695cf859e7990d0b096de983a739a0f03df0744))


### Miscellaneous

* build wasm from swc v1.10.18 ([ba898ad](https://github.com/nodejs/amaro/commit/ba898aded7cbede4a2d9801caa455a5e53d86deb))
* build wasm from swc v1.11.4 ([4f345be](https://github.com/nodejs/amaro/commit/4f345be3d036eb40acc3e55b252144ca52e83644))
* build wasm from swc v1.11.5 ([95d2869](https://github.com/nodejs/amaro/commit/95d2869f7e8d6cb21fc3e24989628b3648cadaa7))
* **deps:** bump actions/upload-artifact from 4.6.0 to 4.6.1 ([a37726b](https://github.com/nodejs/amaro/commit/a37726b317fe494e514bb04d358573a1161d1e51))
* **deps:** bump EmbarkStudios/cargo-deny-action from 2.0.4 to 2.0.5 ([c31db0e](https://github.com/nodejs/amaro/commit/c31db0e6f06a666afbe772db99a76973713e3ee8))
* **deps:** bump github/codeql-action from 3.28.9 to 3.28.10 ([1230254](https://github.com/nodejs/amaro/commit/1230254436bd24f980f644f12d7ce8b10cbf1ca3))
* **deps:** bump ossf/scorecard-action from 2.4.0 to 2.4.1 ([2855ed6](https://github.com/nodejs/amaro/commit/2855ed6f163bd979dd40844983bdac6403321d6e))
* update swc to v1.10.18 ([ac490b2](https://github.com/nodejs/amaro/commit/ac490b291f71aedc1edd3b3759c3ecceb1eddf7f))
* update swc to v1.11.4 ([a41ab59](https://github.com/nodejs/amaro/commit/a41ab59b175823d21d1853a091cadb25c029d2d7))
* update swc to v1.11.5 ([25e13ea](https://github.com/nodejs/amaro/commit/25e13ea5f1552d138928243c6fcef1a2d2286b57))

## [0.4.0](https://github.com/nodejs/amaro/compare/v0.3.2...v0.4.0) (2025-02-18)


### Features

* add option deprecatedTsModuleAsError ([cfc3f00](https://github.com/nodejs/amaro/commit/cfc3f001e92e0fd8b36f21a7ecdc8b41a9b7d040))


### Miscellaneous

* build wasm from swc v1.10.15 ([4e993fd](https://github.com/nodejs/amaro/commit/4e993fd61f3636c9a277a94625b8758e47661add))
* build wasm from swc v1.10.16 ([b097846](https://github.com/nodejs/amaro/commit/b09784613de6e4b8c72ef2fedda0b140ecbdad47))
* **deps:** bump docker/setup-buildx-action from 3.8.0 to 3.9.0 ([65e736c](https://github.com/nodejs/amaro/commit/65e736cbaa38cbadd09a19e3cf378a02af45653e))
* **deps:** bump github/codeql-action from 3.28.8 to 3.28.9 ([936abc0](https://github.com/nodejs/amaro/commit/936abc03bf2735c9c9b20effe7a1c7826fc6e3e3))
* **deps:** bump step-security/harden-runner from 2.10.4 to 2.11.0 ([9438700](https://github.com/nodejs/amaro/commit/94387007a0ee57781d8e101c423aa2bb7bd33f26))
* remove manual update docs ([59e35a9](https://github.com/nodejs/amaro/commit/59e35a99ed08af369e2c12c8286cf8a38a02db61))
* update swc to v1.10.15 ([78391dd](https://github.com/nodejs/amaro/commit/78391dd8f3d8289486a774ddd4f69e6b69a8a9b5))
* update swc to v1.10.16 ([fd283be](https://github.com/nodejs/amaro/commit/fd283be9b9616ac1e00c6e192ff4eb1ee96f2bc5))

## [0.3.2](https://github.com/nodejs/amaro/compare/v0.3.1...v0.3.2) (2025-02-04)


### Core

* check erasable namespaces are supported ([e489d48](https://github.com/nodejs/amaro/commit/e489d48171d4abeb80a139ef339aa5be36736e31))
* swc allows invalid js syntax ([2a3fbe8](https://github.com/nodejs/amaro/commit/2a3fbe886215c7d41bc1ffc9a3e4cf745d9e2c59))


### Miscellaneous

* build wasm from swc v1.10.12 ([081dee3](https://github.com/nodejs/amaro/commit/081dee36877b046f6f9a361412adc0fe2c34c57e))
* build wasm from swc v1.10.14 ([4e6441c](https://github.com/nodejs/amaro/commit/4e6441c843a52e70bef56458799e267151b9cbc4))
* **deps:** bump actions/setup-node from 4.1.0 to 4.2.0 ([43ee356](https://github.com/nodejs/amaro/commit/43ee356f3e46fb1f980622c2fd8acd40356d87ac))
* **deps:** bump github/codeql-action from 3.28.5 to 3.28.8 ([85ca75b](https://github.com/nodejs/amaro/commit/85ca75bbcb60b36d60f883294d30d30a24a4a76f))
* update swc to v1.10.12 ([e2559e7](https://github.com/nodejs/amaro/commit/e2559e772f9d75cac26b52b8218e0cea2da48512))
* update swc to v1.10.14 ([fa2d3ac](https://github.com/nodejs/amaro/commit/fa2d3ac4daba345f115ab67382791eea055d5bc7))

## [0.3.1](https://github.com/nodejs/amaro/compare/v0.3.0...v0.3.1) (2025-01-27)


### Bug Fixes

* check undefined format ([722b484](https://github.com/nodejs/amaro/commit/722b4842ea2414b7f304128bbff9ea9db1cc7c28))


### Core

* check if newline on return works ([fe0f570](https://github.com/nodejs/amaro/commit/fe0f5704e9965ae50bb49f0ee7e1e4d6a4ee1d6b))
* check if yield and throw newline work ([96dba79](https://github.com/nodejs/amaro/commit/96dba7943a83deab3c705227e49fb99aa10d1580))


### Miscellaneous

* build wasm from swc v1.10.11 ([cdea312](https://github.com/nodejs/amaro/commit/cdea31243b1c32380f0dd442575038195f189486))
* **deps:** bump github/codeql-action from 3.28.1 to 3.28.5 ([ce514fa](https://github.com/nodejs/amaro/commit/ce514fad88b184a0717eec105b29dd99335e7ca2))
* **deps:** bump step-security/harden-runner from 2.10.3 to 2.10.4 ([9059a36](https://github.com/nodejs/amaro/commit/9059a366d277c2398dca62a91bd5814e9df41fff))
* **deps:** bump wagoid/commitlint-github-action from 6.2.0 to 6.2.1 ([1a876ff](https://github.com/nodejs/amaro/commit/1a876ffe67816b1f6f60c5631d74861ddaae2fe2))
* update swc to v1.10.11 ([e9a918c](https://github.com/nodejs/amaro/commit/e9a918ce7ea9969c1d930f69372c7d51e69fb6af))

## [0.3.0](https://github.com/nodejs/amaro/compare/v0.2.2...v0.3.0) (2025-01-13)


### Features

* wrap and rethrow swc errors ([8764122](https://github.com/nodejs/amaro/commit/87641224c949422f1d1b2734309bc1d907df69de))


### Miscellaneous

* build wasm from swc v1.10.7 ([35efcea](https://github.com/nodejs/amaro/commit/35efceaf8349d0b9c325f059591111c1bf0f2459))
* **deps:** bump actions/upload-artifact from 4.5.0 to 4.6.0 ([1d8a938](https://github.com/nodejs/amaro/commit/1d8a938ce7d32651c0eca220d62abf045b4202bb))
* **deps:** bump biomejs/setup-biome from 2.2.1 to 2.3.0 ([10c101c](https://github.com/nodejs/amaro/commit/10c101c03d9203822996c2e4cb22a3d9849cf7ff))
* **deps:** bump github/codeql-action from 3.28.0 to 3.28.1 ([4b29609](https://github.com/nodejs/amaro/commit/4b296094d713a88c241c6d80df713f505676350a))
* **deps:** bump step-security/harden-runner from 2.10.2 to 2.10.3 ([e355436](https://github.com/nodejs/amaro/commit/e355436679007ef78f6ca83942ec098269b86b09))
* exclude fixtures from typecheck ([2a3c016](https://github.com/nodejs/amaro/commit/2a3c016134fc34aad694e92c5cd1a90fc6107fb7))
* update swc to v1.10.7 ([8051db3](https://github.com/nodejs/amaro/commit/8051db3a2b6e7fa3335da9904ccf85d293c77826))

## [0.2.2](https://github.com/nodejs/amaro/compare/v0.2.1...v0.2.2) (2025-01-06)


### Miscellaneous

* build wasm from swc v1.10.4 ([a00240a](https://github.com/nodejs/amaro/commit/a00240acbebce535144b26b6ebb6bc65c7e04d8e))
* **deps:** bump github/codeql-action from 3.27.0 to 3.28.0 ([88051e0](https://github.com/nodejs/amaro/commit/88051e07265c4f33dd6b0e55e73df176492b1236))
* include chore in change logs ([9ab6341](https://github.com/nodejs/amaro/commit/9ab6341c697116fa4f5af656a1390c4f228531b9))
* update release actions ([9538187](https://github.com/nodejs/amaro/commit/95381873d9dd2fbe720ab01138b7653e3afc12d4))
* update swc to v1.10.4 ([af1fd9c](https://github.com/nodejs/amaro/commit/af1fd9c3aa795bc9e0adb3907662e8b254899b57))
