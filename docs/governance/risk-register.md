# Initial Risk Register

This register records preliminary risks from the intake stage. Ratings are qualitative and must be revisited as evidence improves.

| ID | Risk | Initial severity | Evidence / status | Initial handling | Owner decision |
|---|---|---:|---|---|---|
| `RISK-0001` | Mixed or unclear license coverage may make source import or redistribution impermissible for some files. | HIGH | `EVIDENCE-0005`; official Invent file-level audit pending | Do not import or redistribute source material until the canonical tree is audited. Preserve all notices. | Pending |
| `RISK-0002` | Historical KDE 4 / Qt 4 build requirements may be unavailable or unsafe to reproduce on current systems. | HIGH | `EVIDENCE-0003`, `EVIDENCE-0004` | Do not install dependencies or execute build scripts until reviewed and isolated. | Pending |
| `RISK-0003` | The relationship among the KDE Invent source, the GitHub reference copy, and the historical anongit repository is not yet verified; source lineage may be incomplete. | HIGH | `EVIDENCE-0001`, `EVIDENCE-0002`, `EVIDENCE-0003` | Inspect the Invent history and compare mirrors, branches, tags, and archives before selecting or claiming a canonical baseline. | Pending |
| `RISK-0004` | Old database formats, migration utilities, or import/export paths may cause data loss. | HIGH | README and source build inventory; behavioral investigation pending | Do not run conversions against real data. Use synthetic fixtures only after authorization. | Pending |
| `RISK-0005` | Personal recipe collections or metadata may be present in future user-supplied databases and logs. | HIGH | Product domain; no user data received | Default to synthetic data; redact logs and avoid sending private data to external AI services. | Pending |
| `RISK-0006` | Documentation may describe intended behavior that differs from actual code. | MEDIUM | Historical README; runtime behavior not verified | Treat docs as evidence of documented expectations only; later use characterization tests after G3. | Pending |
| `RISK-0007` | Lack of recent upstream commits and unmaintained status may leave unresolved bugs and dependency vulnerabilities. | HIGH | `EVIDENCE-0001`, `EVIDENCE-0002` | Inventory dependencies and known risks before recovery or distribution. Do not infer security from lack of reported issues. | Pending |

## Stop conditions

+Stop the affected activity and seek owner review if:

- source or asset redistribution rights are unclear;
- source integrity differs between mirrors or archives;
- secrets or personal data are discovered;
- a build step requests privileged access, executes unknown remote code, or accesses the network unexpectedly;
- an operation may write to or migrate a real recipe database;
- an agent cannot establish the exact authorized scope or required gate.
