# xmip-core-report-information-technology-act

IT Act, as the Regulation Quest probes it (ADR-0072, amendment 2026-12-09).
India's Information Technology Act, 2000, section 69, with the Information
Technology (Procedure and Safeguards for Interception, Monitoring and
Decryption of Information) Rules, 2009: the installation's exposure, the
four requirements of `xmip-core-report-exposure`, each cited here, and
encryption in transit on each Location's wire.

| Item | What it is |
| --- | --- |
| `InformationTechnologyAct` | The `report::Regulation`, offered on every surface as `IT Act`, its requirements in order |
| `tests.rs` | Every state of every probe, and every word the regulation says held to ADR-0072 clause 8 (`report::fixture::held_to_its_words`) |

Each requirement, its citation and what its probe finds is tabled once, in
ADR-0072's amendment of 2026-12-09; the text read, and when, is in
`src/lib.rs`. A finding is evidence, a gap or not applicable, never a
verdict: whether an installation meets the regulation is its owner's legal
judgment.

`xmip-core-operate` composes it among the regulations every surface offers,
the Regulation Report's choices (`reports::regulations()`); nothing else
names it.

`architecture.toml` carries the maturity.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
