# Approved-Input Ledger — KRecipes Modern

**Purpose:** Record the exact requirements and technical references allowed for the initial Modern bootstrap. This ledger does not grant source-import, distribution, merge or release rights.

## Owner-approved project inputs

All document blob identifiers below were read from repository `main` at commit `694634c142996a0cf506c8803b5b958500acf4b483dc669374b71da78cc35fd0`.

| ID | Document | Git blob SHA | Permitted use in KRE-036 |
|---|---|---|---|
| ADR-0001 | `docs/adr/ADR-0001-modern-desktop-stack-and-application-architecture.md` | `015a1e3c2863b04cb88201f0cf0c8120a96ef7f3613b2a4fa363681690d80f1a` | Stack pins, Rust/Qt/CXX-Qt boundary and C++17 scope |
| ADR-0002 | `docs/adr/ADR-0002-local-first-storage-and-data-migration.md` | `1efec17e6c36cd4de3f98f948b146268583732183faab9db209d55850ac13db5` | Negative boundary only: no database/storage implementation in this bootstrap |
| ADR-0003 | `docs/adr/ADR-0003-functional-parity-and-interchange-compatibility.md` | `062303982bae721f9b572671518ef70767ff53c0f3da02231bac2d87ca521bfc` | Product scope boundary; no historical source or fixtures |
| ADR-0004 | `docs/adr/ADR-0004-versioning-branches-and-release-channels.md` | `adc6d6e6f878cf8d5bfee3d261d0c509415daddfe0492f356eda8bba482f9d52` | Modern/legacy branch separation and release-gate constraints |
| KRE-034-G2 | `docs/governance/G2-DECISION-KRE-034.md` | `49857031439ce9dac602595d5b854211f4d4cd754043b1ae672f7a59b70930e1` | Aggregate G2 decisions and conditions |
| KRE-033-OWNER | `docs/governance/KRE-033-owner-decision-record.md` | `02c975dce816f7226633bf35fc4f42d98a8d0c6bd271d6d49ad59c7fce63e831` | GPL-3.0-or-later new-code direction and clean-room exclusions |
| CLEAN-ROOM | `docs/governance/clean-room-development-protocol.md` | `38d5cbe1268a69eb0791bbcbff19b7f736a56358bbd2aa84199550dd405994ac` | Approved-input, exposure, DCO and no-copy rules |
| NEW-CODE-LICENSE | `docs/provenance/new-code-licensing-policy.md` | `d3e3e4ace6eddf1f8a897762e687872f29c2abd1d513294fad612a21842e733d` | New-code licensing and pre-distribution review requirements |
| TARGET-ARCH | `docs/architecture/target-architecture.md` | `3057889e577c16a3dd1a7ed63ce6cf595f830189383acf96d021c04b9aecc597` | Accepted G2 modular monolith and dependency boundaries |
| FUNCTIONAL | `docs/product/functional-parity-spec.md` | `36b932a95e23438119e2bb56ff0f9c2b90d9fb3472b4fb690b7f9decca9b4f2c` | Requirements context only; no legacy implementation or data reuse |
| NFR | `docs/product/non-functional-requirements.md` | `f0514e553735b78158794fd4c1b2c3b970e6d4d420a0cb936ea4cdd6c598ad9c` | Quality/security/platform constraints |
| PLATFORMS | `docs/product/supported-platforms.md` | `64797f6de6869b8fc6e9625aa1a8138d80a386365608d3069142b5a3b4d363d1` | Ubuntu 24.04 x86_64 first build target; other rows unverified |

## Public build-tool references

These immutable, independently maintained build-tool references were consulted solely to use their documented integration interfaces. No KRecipes historical source, generated application code, artwork, fixtures or data was copied.

| Component | Immutable source | Permitted use |
|---|---|---|
| CXX-Qt | `KDAB/cxx-qt` tag `v0.10.0`, commit `61562797ba25558a7c7dba8017deca038f3ee9e4` | Public CMake integration and QObject bridge API shape |
| CXX-Qt CMake | `KDAB/cxx-qt-cmake` tag `0.10.0`, commit `64e63f560737b3b7f85ef8267c5918e4b8176d5a` | CMake import helper |
| Corrosion | `corrosion-rs/corrosion` tag `v0.5.2`, commit `a1a1aaa057a5da656c06c3d8505b767a4e941709` | Cargo-to-CMake build integration |

## Explicitly disallowed inputs

- The KDE Invent preservation bundle, any legacy working tree or mirror, unreviewed upstream refs, generated legacy files, historical tests and fixture payloads.
- Legacy artwork, icons, fonts, screenshots, sample recipes, SQL databases, exports or binaries.
- Real user recipe collections, personal backups or private data.
- Any source or asset whose licence/provenance remains `UNKNOWN` or blocked under KRE-033.

The Modern source tree is independently authored from the approved requirements and public technical interfaces. If an implementation contribution is found to depend on a prohibited or unreviewed input, stop, quarantine the affected paths and record the disposition before proceeding.
