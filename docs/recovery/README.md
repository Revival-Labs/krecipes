# Recovery

Recovery work asks whether the original software can be inspected, built, tested, or run reproducibly without unapproved redesign.

## Current state

No recovery attempt has been authorized or performed. Do not install dependencies, run CMake, execute build scripts, or launch application binaries under the current authorization.

## Future requirements

Before recovery, obtain the applicable human authorization, review build and installer scripts, pin the environment and dependency sources, use a disposable isolated environment, restrict credentials and network access, and record exact commands and outputs. A successful build is not proof of correct behavior or release readiness.
