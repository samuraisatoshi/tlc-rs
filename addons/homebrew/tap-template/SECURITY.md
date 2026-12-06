# Security Policy (`samuraisatoshi/homebrew-tap`)

## Supported Scope

This repository distributes official Homebrew formulas (`Formula/*.rb`) and casks (`Casks/*.rb`) for [`@samuraisatoshi`](https://github.com/samuraisatoshi) software releases.

## Supply-Chain Controls

1. Every change to `main` enters through a Pull Request verified by the `audit-formulas` status check.
2. Direct pushes, force-pushes, and branch deletions on `main` fail for all users, including administrators.
3. Every formula pins `https://github.com/samuraisatoshi/...` release archives with `64`-character `sha256` digests.

## Reporting a Vulnerability

Do not open a public GitHub issue for security defects.

1. Open the **Security** tab on GitHub and click **Report a vulnerability**.
2. Provide the affected formula file, expected SHA-256 digest, and reproduction steps.
