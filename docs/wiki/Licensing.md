# Licensing

CNAAX is source-available under the **CNAAX Source License (CSL) Version 1.0
— Draft**. The authoritative text is the [LICENSE](https://github.com/EmadNik/cnaax/blob/main/LICENSE)
file at the repository root. This page is an operational summary; if the
summary and the license differ, the license governs.

## At a glance

| Question | Answer |
|----------|--------|
| Can I read and inspect the source? | Yes. |
| Can I use it for personal, educational, or non-commercial research? | Yes, under the license terms. |
| Can I modify it for non-commercial purposes? | Yes. |
| Can I distribute it or a modified version non-commercially? | Yes, with attribution, license inclusion, and change disclosure. |
| Can I use it for commercial or revenue-generating purposes? | Only with prior written authorization from the copyright holder. |
| Can I sell it or offer paid services based on it? | Only with prior written authorization. |
| Can I use the CNAAX name or logos commercially? | No general trademark right is granted; written authorization is required. |
| Is there a warranty? | No. The software is provided “as is”. |

The license is a **draft**. Section 14 defers governing law and jurisdiction
to a separate, legally reviewed version before publication, and the contact
block contains placeholders. Treat the current text as the project's stated
terms, not as a substitute for legal advice.

## Non-commercial grant

Section 2 grants a limited, non-exclusive, non-transferable, revocable license
to:

- access and inspect the software;
- download and use it for personal purposes;
- use it for educational and academic purposes;
- use it for non-commercial research;
- modify it for permitted non-commercial purposes;
- create and maintain modified versions for those purposes.

No payment or prior authorization is required for these express
non-commercial activities. The grant is conditioned on compliance with the
rest of the license.

## Commercial use requires authorization

Section 4 is explicit: commercial use is not permitted without prior written
authorization from the copyright holder. The section lists examples rather
than an exhaustive definition:

- selling the software or a modified version;
- incorporating it into commercial products;
- offering paid services based on it;
- providing it as part of a paid security assessment or commercial service;
- deploying it for internal business operations;
- redistributing it inside a commercial package;
- offering hosted or managed services based on it.

“Commercial Use” is defined broadly in Section 1 as use for commercial,
business, revenue-generating, or profit-oriented purposes, directly or
indirectly. An internal deployment by a business is therefore not covered by
the non-commercial grant. Organizations should obtain authorization before
evaluating CNAAX in a commercial environment, not after deployment.

The copyright holder may establish separate commercial terms, fees, and
conditions.

## Modification and distribution

Modification for non-commercial purposes is permitted. Anyone distributing a
modified version must:

1. clearly identify that the software was modified;
2. maintain a record of significant modifications;
3. identify modified files or components where reasonably practicable;
4. preserve original copyright notices and license references;
5. avoid presenting the modified version as an official CNAAX release.

Private, non-distributed modifications do not require publication or
disclosure. The license does not force source publication merely because the
software was modified; it is not a copyleft license.

Distribution, where permitted, must include a copy of the license, preserve
copyright and attribution notices, identify modifications, respect trademark
restrictions, and inform recipients of the applicable terms. Commercial
distribution additionally requires authorization under Section 4.

## Attribution

Permitted public distribution must include, in the accompanying
documentation:

- the name “CNAAX”;
- a reference to the original CNAAX project;
- a link to the official repository where available;
- the applicable license name and version;
- a statement identifying whether the distributed version was modified.

Attribution must not imply endorsement, sponsorship, or official affiliation
with the CNAAX project.

## Trademarks and branding

“CNAAX”, “CNAAX Security”, associated logos, and visual identities remain the
property of their respective rights holders. The license grants no general
right to use CNAAX trademarks.

Without prior written authorization, no one may:

- rename or rebrand the official project;
- use CNAAX logos or visual assets in commercial products;
- register confusingly similar names, domains, or trademarks;
- present a modified product as an official CNAAX release;
- suggest official affiliation, endorsement, or certification.

A modified version must preserve appropriate identification of the original
project while clearly distinguishing the distributor's own identity.

## Third-party components

CNAAX depends on third-party Rust crates recorded in `Cargo.toml` and
`Cargo.lock` (for example `serde`, `serde_yaml`, `chrono`, `rand`, `sha2`, and
`libc`). Those components remain under their own licenses and copyright
notices. The CSL does not override rights granted independently by those
licenses. Distributors are responsible for reviewing and complying with them.

## Contributions

Contributions remain subject to the applicable contribution terms. Unless
otherwise agreed in writing, contributors retain copyright in their original
contributions. The copyright holder must obtain appropriate rights to
incorporate and license contributions under the CNAAX model. A Contributor
License Agreement may be required before a contribution is accepted.

## Warranty and liability

The software is provided “as is”, without express or implied warranties,
including merchantability, fitness for a particular purpose, and
non-infringement. The copyright holder does not warrant that the software will
be error-free, secure, uninterrupted, or suitable for any particular
environment.

To the maximum extent permitted by law, the copyright holder is not liable for
indirect, incidental, special, consequential, or punitive damages arising from
use or inability to use the software. Liability that cannot legally be
excluded or limited is unaffected.

This matters operationally: CNAAX changes privileged system configuration.
Validate every plan, retain out-of-band access, and test in a representative
environment before applying changes to production. The
[Safety Model](Safety-Model.md) describes the engine's technical safeguards;
they are not a warranty.

## Termination

Rights terminate automatically on a material violation of the license,
subject to mandatory legal requirements. On termination, the affected party
must stop activities that are no longer authorized. Rights and remedies that
already accrued are unaffected.

## License versions

The copyright holder may publish updated versions. Each CNAAX release
identifies the applicable version. Unless expressly stated otherwise, a new
version does not retroactively change the terms governing previously
authorized activities. This documentation targets the CNAAX Source License (CSL) 1.0 — Draft,
matching CNAAX 1.3.5. The license text itself has not been changed for 1.3.5.

## Contact

The license's contact block currently contains placeholders:

- **Project:** CNAAX
- **Official Repository:** [Official Repository URL]
- **Copyright Holder:** [Copyright Holder Name]
- **Contact:** [Official Contact Email]

Use the repository's issue tracker for ordinary questions. Commercial
authorization, trademark permission, and legal inquiries should go through
the copyright holder once the official contact details are published. Do not
treat this page as the formal authorization channel.

## Practical guidance

- **Individual evaluation:** permitted as non-commercial use under the grant.
- **Teaching and research:** permitted as non-commercial use.
- **Internal business deployment:** obtain written authorization first.
- **Consulting deliverable:** obtain written authorization before including
  CNAAX in paid work.
- **Fork for a commercial product:** obtain authorization and comply with
  attribution and trademark terms.
- **Redistribution:** include the license, preserve notices, disclose
  modifications, and do not imply endorsement.

When in doubt, request authorization in writing before the use begins. The
license text, not this summary, defines the obligation.

## See also

- [FAQ](FAQ.md) — common operational questions
- [Safety Model](Safety-Model.md) — technical safeguards and limits
- [Install & Build](Install-and-Build.md) — installation and removal
