
Official CI and release builds target Linux x86_64 and Windows x86_64. macOS is no longer supported. Any macOS archives or instructions below refer to historical releases only.
<p align="center">
  <img src="https://diegopn.github.io/potoo-site/src/assets/images/language-interpreter-icon.svg?v=1c651ca7" alt="Potoo IDE language interpreter icon" width="120" />
</p>

<h1 align="center">Linotte Interpreter</h1>

<p align="center">An independent Rust interpreter library and CLI for the Linotte programming language.</p>

<p align="center">
  <a href="https://github.com/diegopn/potoo-linotte-interpreter/releases/latest">Download</a> ·
  <a href="https://diegopn.github.io/potoo-site/">Website</a> ·
  <a href="https://diegopn.github.io/potoo-site/manual/linotte/">User manual</a>
</p>

<p align="center">
  <a href="https://www.rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white"></a>
  <a href="https://doc.rust-lang.org/cargo/"><img alt="Cargo" src="https://img.shields.io/badge/Cargo-DEA584?style=for-the-badge&logo=rust&logoColor=white"></a>
  <img alt="Rust library" src="https://img.shields.io/badge/Rust_library-4A86CF?style=for-the-badge">
  <img alt="CLI" src="https://img.shields.io/badge/CLI-6A4C93?style=for-the-badge">
</p>

Run French Linotte books against the pinned 3.14 reference in a CLI or Rust library.

**Key features**

- Interpret UTF-8 books using the selected release grammar, vocabulary, and actions.
- Use numeric and text expressions, conversions, comparisons, and documented math.
- Run structured actions, paragraphs, calls, returns, and imported books.
- Check declared input/output transcripts through the explicit test-mode entry point.
- Connect graphics, audio, network, and other environment services through Host.


Linotte is an educational programming language written in French. This interpreter targets release 3.14 at revision [`0ab8043bd6676e443f279410910ab6a3e1d354e1`](https://github.com/cpc6128/LangageLinotte/tree/0ab8043bd6676e443f279410910ab6a3e1d354e1). The official project describes it as a pedagogical programming language; this interpreter does not claim support for every profile or feature configurable in the Atelier.

### Verified binary targets

The v0.3.0 GitHub release provides native builds for these targets:

- Linux x86_64 GNU (`x86_64-unknown-linux-gnu`), as a `.tar.gz` archive
- Windows x86_64 MSVC (`x86_64-pc-windows-msvc`), as a `.zip` archive containing `potoo-linotte.exe`
- Intel macOS x86_64 (`x86_64-apple-darwin`), as a `.tar.gz` archive
- Apple silicon macOS arm64 (`aarch64-apple-darwin`), as a `.tar.gz` archive

The macOS archives are architecture-specific, not universal. Other source-build targets are not verified by this project.

## Original language references

- [Linotte 3 tutorial](https://github.com/cpc6128/LangageLinotte/wiki/D%C3%A9couvrir-Linotte-3-en-dix-minutes) and [examples from the 3.14 release](https://github.com/cpc6128/LangageLinotte/tree/0ab8043bd6676e443f279410910ab6a3e1d354e1/linotte-resources/src/main/exemples)
- [Grammar and vocabulary](https://github.com/cpc6128/LangageLinotte/tree/0ab8043bd6676e443f279410910ab6a3e1d354e1/linotte-resources/src/main/resources/grammaires) and [execution actions](https://github.com/cpc6128/LangageLinotte/tree/0ab8043bd6676e443f279410910ab6a3e1d354e1/linotte-moteur/src/main/java/org/linotte/moteur/xml/actions)
- [Numeric evaluation](https://github.com/cpc6128/LangageLinotte/blob/0ab8043bd6676e443f279410910ab6a3e1d354e1/linotte-moteur/src/main/java/org/linotte/moteur/xml/analyse/Mathematiques.java) and [arithmetic operations](https://github.com/cpc6128/LangageLinotte/tree/0ab8043bd6676e443f279410910ab6a3e1d354e1/linotte-moteur/src/main/java/org/linotte/moteur/xml/operation/simple)

See [reference coverage](REFERENCE-COVERAGE.md) for the pinned release coverage, tests, and environment boundaries.

The original repository specifies GPL version 3. This independent implementation is licensed under [GPL-3.0-or-later](LICENSE).

## Source example

Save this Linotte book as `bonjour.liv`:

```text
affiche "Bonjour !"
```

## Development

Use Rust 1.93 or later for local development. Run these commands from the repository root:

```sh
cargo fmt --all -- --check
cargo check --locked
cargo test --locked --all-targets
```

## Standalone command-line runner

### Command-line usage

```text
potoo-linotte <file.liv>
```

The command accepts exactly one source file and has no read-eval-print loop or command-line options. Linotte programs can use `demande` to read from standard input. When standard input is a terminal, the runner displays `>` before each read; when input is piped, it reads without the terminal marker. For example, this book asks for a name:

```text
prénom est un texte
affiche "Quel est ton prénom ?"
demande prénom
affiche "Bonjour " + prénom
```

Run it interactively with `potoo-linotte salut.liv`, or provide a line without an interactive terminal:

```sh
printf 'Jade\n' | potoo-linotte salut.liv
```

For a numeric actor, the runner repeats the input when it cannot parse the value as a number. File, parsing and runtime errors are reported to standard error with the book path and source location when available. The process exits with a failure status when it cannot run the book; invalid command-line usage exits with status 2.

## Install a prebuilt runner

The v0.3.0 release provides native CLI packages for Linux x86_64 GNU, Windows x86_64 MSVC, Intel macOS x86_64, and Apple silicon macOS arm64. Download the archive for your system and `SHA256SUMS` from the [latest release](https://github.com/diegopn/potoo-linotte-interpreter/releases/latest), then run the commands below from the folder containing both files. Each archive contains `potoo-linotte` (or `potoo-linotte.exe` on Windows) and the repository license. The package does not include a sample book; use your own `.liv` file or create the example shown above.

### Linux x86_64 GNU

```sh
set -euo pipefail
archive="potoo-linotte-interpreter-v0.3.0-x86_64-unknown-linux-gnu.tar.gz"
grep -F "  $archive" SHA256SUMS | sha256sum --check -
tar -xzf "$archive"
mkdir -p "$HOME/.local/bin"
install -m 755 "${archive%.tar.gz}/potoo-linotte" "$HOME/.local/bin/potoo-linotte"
export PATH="$HOME/.local/bin:$PATH"
potoo-linotte bonjour.liv
```

To keep the command available in new Linux sessions, add the `export PATH="$HOME/.local/bin:$PATH"` line to your shell profile.

### Windows x86_64 MSVC (PowerShell)

```powershell
$archive = "potoo-linotte-interpreter-v0.3.0-x86_64-pc-windows-msvc.zip"
$line = Get-Content .\SHA256SUMS | Where-Object { $_.EndsWith("  $archive") } | Select-Object -First 1
if (-not $line) { throw "No SHA256SUMS entry found for $archive" }
$expected = ($line -split '\s+')[0]
$actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $expected) { throw "SHA-256 mismatch for $archive" }
$installDir = Join-Path $env:USERPROFILE ".local\bin"
New-Item -ItemType Directory -Force $installDir | Out-Null
Expand-Archive -LiteralPath $archive -DestinationPath $installDir
$exe = Join-Path $installDir "potoo-linotte-interpreter-v0.3.0-x86_64-pc-windows-msvc\potoo-linotte.exe"
& $exe .\bonjour.liv
```

To run `potoo-linotte.exe` from any folder, add `$env:USERPROFILE\.local\bin\potoo-linotte-interpreter-v0.3.0-x86_64-pc-windows-msvc` to your user `Path` environment variable in Windows Settings.

### Intel macOS x86_64

```sh
set -euo pipefail
archive="potoo-linotte-interpreter-v0.3.0-x86_64-apple-darwin.tar.gz"
grep -F "  $archive" SHA256SUMS | shasum -a 256 -c -
tar -xzf "$archive"
mkdir -p "$HOME/.local/bin"
install -m 755 "${archive%.tar.gz}/potoo-linotte" "$HOME/.local/bin/potoo-linotte"
export PATH="$HOME/.local/bin:$PATH"
potoo-linotte bonjour.liv
```

### Apple silicon macOS arm64

```sh
set -euo pipefail
archive="potoo-linotte-interpreter-v0.3.0-aarch64-apple-darwin.tar.gz"
grep -F "  $archive" SHA256SUMS | shasum -a 256 -c -
tar -xzf "$archive"
mkdir -p "$HOME/.local/bin"
install -m 755 "${archive%.tar.gz}/potoo-linotte" "$HOME/.local/bin/potoo-linotte"
export PATH="$HOME/.local/bin:$PATH"
potoo-linotte bonjour.liv
```

On macOS, add the `export PATH="$HOME/.local/bin:$PATH"` line to `~/.zprofile` to keep the command available in future sessions.

## Install from source

Install Rust 1.93 or later, then install the CLI from the stable `main` branch:

```sh
cargo install --git https://github.com/diegopn/potoo-linotte-interpreter.git --branch main --locked --bin potoo-linotte
```

Alternatively, clone the repository and build or install the checked-out source:

```sh
git clone --branch main https://github.com/diegopn/potoo-linotte-interpreter.git
cd potoo-linotte-interpreter
cargo install --path . --locked --bin potoo-linotte
```

To run a book directly from a source checkout without installing the executable, use:

```sh
cargo run --locked --bin potoo-linotte -- bonjour.liv
```

Cargo places an installed executable in its configured binary directory. Ensure that directory is included in your `PATH` to invoke `potoo-linotte` from any folder.

## Use as a Rust library

Add the crate to a Rust application's `Cargo.toml`:

```toml
[dependencies]
potoo-linotte-interpreter = { git = "https://github.com/diegopn/potoo-linotte-interpreter.git", branch = "main" }
```

Use `execute` for a book that only needs console output:

```rust
use potoo_linotte_interpreter::execute;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"affiche "Bonjour !""#;
    let mut output = Vec::new();

    execute(source, &mut output)?;
    print!("{}", String::from_utf8(output)?);
    Ok(())
}
```

`execute_with_host(book, source, host)` accepts a `Host` for input, books, files, random values, dates, graphics, audio, plugins, network access, cancellation, and callbacks. The embedding application must implement each service it needs.

`execute_with_atelier_tests(book, source, host)` opts into the book's Atelier transcript checks. It supplies declared `>` input, compares each `<` expected output in sequence, accepts `*` as an output wildcard, and returns the number of checks consumed. Normal execution leaves these declarations as metadata and sends them to `Host::transcript`.

The standalone CLI provides terminal input and output, local books and files, random numbers, calendar fields, and delays. This repository does not include an adapter for the current Potoo IDE; its separate service implementations are not wired to this `Host` interface, so IDE support is unverified.

Compatibility targets the pinned 3.14 release. Graphic rendering and input, MIDI/audio playback, plugins, and network behavior require a host implementation. The standalone runner does not provide those services.

Text values that contain isolated UTF-16 surrogates use `Value::TextUnits`, created with `Value::from_utf16_units`; text operations and file actor transfers preserve those code units. Console output and host text input use UTF-8 strings, so an isolated surrogate is rendered as the replacement character at that boundary. The standalone runner also replaces isolated surrogates when writing a UTF-8 file. File paths and imported book source use the host's UTF-8 string interface.

The release is the compatibility target, not a claim of exhaustive equivalence. The regression suite covers selected official 3.14 examples and host contracts. Known differences and limits are:

- The Java reference applies the process locale to some full-string case conversions; this interpreter uses locale-independent Unicode mappings for those operations.
- The Java reference's `hasard` operation uses `Math.random()` and exposes no language-level seed. The standalone CLI also exposes no seed and does not promise the same random sequence; an embedding `Host` can supply deterministic values for repeatable tests.
- The interpreter rejects nested parsing, calls, imports, and values past a depth of 128. This is an explicit safety policy and may differ from the JVM's stack limit.
- Graphics, audio, plugins, network access, and file behavior depend on the host and operating system.

## License

This project is licensed under [GPL-3.0-or-later](LICENSE).

## Support

If this interpreter is useful in your work, you can support its continued development:

<p align="left">
  <a href="https://github.com/sponsors/diegopn"><img alt="Become a sponsor" src="https://img.shields.io/badge/Become_a_sponsor-EA4AAA?style=for-the-badge&logo=githubsponsors&logoColor=white"></a>
</p>

## Project policies

- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Contributing](CONTRIBUTING.md)
- [Security Policy](SECURITY.md)

## DOI and citation

No Figshare DOI is assigned for this project. Use the repository's [main branch](https://github.com/diegopn/potoo-linotte-interpreter/tree/main) as the source.

Suggested reference (ABNT NBR 6023:2018):

> NASCIMENTO, Diego Pereira do. *Linotte Interpreter*. 2026. Programa de computador. Disponível em: https://github.com/diegopn/potoo-linotte-interpreter/tree/main. Acesso em: 3 dez. 2026.
