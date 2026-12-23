# SARAL Linux 1.0.0

SARAL Linux 1.0.0 is the first verified Linux distribution of the SARAL compiler, runtime, Studio, game/media foundation, and developer tooling.

## Included

- `saral`, native SARAL compiler and CLI
- `saral-studio`, native Linux Studio
- `.srl` source files
- 2D game runtime
- Linux window/input runtime
- WAV media foundation
- Project-scoped filesystem APIs
- HTTP networking APIs
- Linux OS integration
- Debian package
- Portable Linux tarball

## Verified platforms

- Ubuntu GitHub Actions runner
- Debian Bookworm
- Fedora
- Arch Linux

## Quick start

```bash
saral run hello.srl
saral check hello.srl
saral ir hello.srl
saral bytecode hello.srl
saral-studio
```

## Release verification

The release workflow verifies formatting, release builds, all tests, compiler execution, Studio startup under Xvfb, package contents, and native binary metadata before publishing the release artifact.
