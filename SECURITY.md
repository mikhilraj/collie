# Security Policy

## Reporting a Vulnerability

Please report security issues privately through GitHub Security Advisories on `mikhilraj/collie` rather than opening a public issue.

## Security Model

- Collie is local-first: all coordination state stays in `<common-git-dir>/collie/state.db` (`0700` directory permissions on Unix).
- No network ports are opened and no external services are contacted.
- Git CLI invocations never use a shell and reject branch-flag injection (`-`) and `..` path traversal.
