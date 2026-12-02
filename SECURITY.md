# Security policy

Photolight is a local desktop image editor built from the PhotoCraft engine. It parses complex
image and PSD data, so files and automation input should be treated as potentially malicious.
The application does not include telemetry, analytics or a document upload feature, and it makes
no network requests of its own; external links open in the system browser.

## Reporting a vulnerability

Please report privately through GitHub's security advisories:

<https://github.com/kinowill/Photolight/security/advisories/new>

Do not open a public issue containing a working exploit, a secret, private document content, a
crash dump with personal paths, or a malicious attachment. A minimal non-exploitable summary in
public is acceptable if private reporting is unavailable.

Include:

- the Photolight version or commit;
- the operating system and architecture;
- the affected component or file path;
- the security impact and required attacker access;
- reproduction steps;
- expected and actual behaviour;
- relevant logs with credentials and personal paths removed.

## Scope

Only the latest `main` and the latest release are supported. Vulnerabilities inherited from
upstream PhotoCraft should also be reported to the upstream project when appropriate.
