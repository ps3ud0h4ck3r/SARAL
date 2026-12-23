# SARAL 1.0.0

SARAL is a beginner-first programming language and creator platform designed to let students move from "I want to make something" to real software without requiring traditional programming knowledge first.

Source files use the `.srl` extension.

## Architecture

```text
Natural Language <-> Visual Blocks <-> SARAL Code
                         |
                  Universal Semantics
                         |
        Runtime <-> Debugger <-> AI <-> Studio
                         |
       Game / Web / App / Hardware targets
```

## Included in SARAL 1.0.0

- Rust compiler pipeline, lexer, parser, AST, semantic analysis, types and IR
- Universal semantic model and stable source mapping
- Semantic execution and semantic-to-IR lowering
- Unified event and resource systems
- Game engine
- Web and app engine
- Semantic AI development system
- Hardware and IoT engine
- SARAL Studio platform contract
- Class 5 to 12 adaptive learning experiences
- Classroom policies, assignments and learner progress
- Validation and release checks
- Security and performance hardening contracts
- SDK and package ecosystem contracts
- Translation Triangle, Natural Language, Blocks and Code

## Class-aware experience

SARAL adapts its surface by learner class and confidence:

- Class 5, Explorer
- Class 6, Creator
- Class 7, Builder
- Class 8, Maker
- Class 9, Developer
- Class 10, Engineer
- Class 11, Technologist
- Class 12, Professional

The class changes the experience, not the underlying language meaning.

## CLI

SARAL source files use the `.srl` extension.

```text
saral run main.srl
saral check main.srl
saral build main.srl
saral debug main.srl
saral ir main.srl
saral bytecode main.srl
saral --version
saral --help
```

Run-time debugging options:

```text
saral run main.srl --trace
saral run main.srl --inspect
saral run main.srl --breakpoint 12
```

The Linux CLI verifies the complete path from a `.srl` source file through validation, parsing, IR generation, bytecode compilation, and execution.

## Release status

SARAL 1.0.0 is an architectural and implementation milestone. The source tree and platform contracts are included in this repository.

Native Rust compilation still requires a machine with `rustc` and `cargo` installed.


## Web Version

**SARAL Web Studio:** The real SARAL compiler and bytecode runtime are compiled to WebAssembly and packaged by the `SARAL Web Studio` GitHub Actions workflow. GitHub Pages deployment is configured, but the repository owner must enable Pages for GitHub Actions in repository settings before the public browser URL becomes active.

Run SARAL directly in your browser, with no installation required.

## Downloads

### Linux

- [Download SARAL Linux executable](https://github.com/ps3ud0h4ck3r/SARAL/releases/download/main/saral)
- [Download SARAL Studio Linux executable](https://github.com/ps3ud0h4ck3r/SARAL/releases/download/main/saral-studio)
- [Download Linux .deb package](https://github.com/ps3ud0h4ck3r/SARAL/releases/download/main/saral-1.0.0-amd64.deb)
- [Download Linux portable package](https://github.com/ps3ud0h4ck3r/SARAL/releases/download/main/saral-1.0.0-linux-x86_64.tar.gz)

### Windows

- [Download SARAL Windows executable](https://github.com/ps3ud0h4ck3r/SARAL/releases/download/v1.0.0-windows/saral.exe)
- [Download SARAL Studio Windows executable](https://github.com/ps3ud0h4ck3r/SARAL/releases/download/v1.0.0-windows/saral-studio.exe)
- [View all SARAL releases](https://github.com/ps3ud0h4ck3r/SARAL/releases)

## License

MIT


L2 native build gate enabled.
