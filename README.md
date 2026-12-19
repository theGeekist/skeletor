# Skeletor

<p align="center">
  <img src="assets/banner.png" alt="Skeletor — Project scaffolding, reimagined" width="100%" />
</p>

<p align="center">
  <a href="https://crates.io/crates/skeletor"><img src="https://img.shields.io/crates/v/skeletor.svg" alt="Crates.io" /></a>
  <a href="https://github.com/theGeekist/skeletor/actions/workflows/CI.yml"><img src="https://github.com/theGeekist/skeletor/actions/workflows/CI.yml/badge.svg" alt="Build status" /></a>
  <a href="https://codecov.io/gh/theGeekist/skeletor"><img src="https://codecov.io/gh/theGeekist/skeletor/branch/main/graph/badge.svg" alt="Coverage" /></a>
</p>

<p align="center">
  <strong>A blazing-fast Rust scaffolding tool.</strong><br>
    Generate thousands of files and directories with file contents from a <code>YAML</code> configuration in milliseconds.
<br>
  <small>Capture existing nested folders as YAML templates with snapshot mode.</small>
</p>


## Usage
Skeletor simplifies **project scaffolding** with an easy-to-use YAML configuration.


### Generate Files and Directories

#### With a `.skeletorrc` file
```bash
skeletor apply
```
#### Using a custom YAML config
```bash
skeletor apply custom.yml
```

### Example .skeletorrc Configuration
Create a YAML file (`.skeletorrc`) to define the directory structure:

```yaml
directories:
  src:
    main.rs: |
      fn main() {
          println!("Hello, Skeletor!");
      }
    lib.rs: ""
  tests:
    integration.rs: |
      #[test]
      fn sample_test() {
          assert_eq!(2 + 2, 4);
      }
  Cargo.toml: |
    [package]
    name = "my_project"
    version = "0.1.0"
```

**Apply the Configuration**
```bash
skeletor apply
```
This will **generate the entire folder structure** instantly!

**Use a Custom Template**
```bash
skeletor apply my-template.yml
```

**Preview Before Running**
```bash
# Quick summary of what would be created
skeletor apply --dry-run

# With custom template
skeletor apply my-template.yml --dry-run

# Detailed listing of all operations (useful for debugging)
skeletor apply --dry-run --verbose
skeletor apply my-template.yml --dry-run --verbose
```

**Common Options (Apply)**
- `config.yml` → Use a custom config file (default: `.skeletorrc`)
- `-o ./path` → Output directory (default: current directory)
- `--dry-run` → Preview changes (default: off; summary by default)
- `--verbose` → Show full operation listing (default: off; affects dry-run and apply output)
- `--overwrite` → Overwrite existing files (default: off)
- `--allow-external-symlinks` → Follow existing symlinks to destinations outside the selected output directory (default: off).

**Apply semantics**

- The explicitly selected output directory may itself be a symlink. Existing links
  inside it are supported when their resolved destinations remain inside that
  physical directory. Links to external destinations require the explicit option
  above. Dangling links and file/directory conflicts are errors.
- Dry runs validate the current output paths without writing. Apply rechecks paths
  before execution. This is not a filesystem sandbox against concurrent changes
  to symlinks, mounts or hard links; use a trusted output directory.
- Directory counts include actual new directories, including missing implicit
  parents. Existing directories do not count as creations. For compatibility,
  the file count includes writes performed with `--overwrite`, which are also
  reported separately.
- A filesystem error returns a nonzero exit code rather than a successful
  completion. Earlier successful writes are not rolled back.

Library callers can use `apply_config_with_options` and
`ApplyOptions { allow_external_symlinks: true, ..Default::default() }` when
external links are intentional. The existing `apply_config` function uses
the bounded default.


## Installation

### Option 1: ![Bash](https://img.shields.io/badge/Bash-000000?style=flat-square&logo=gnu-bash&logoColor=white) Install via Script
```bash
curl -fsSL https://raw.githubusercontent.com/theGeekist/skeletor/main/install.sh | bash
```
**tip:** Review the script before running to ensure security.  

### Option 2: ![NPM](https://img.shields.io/badge/NPM-000000?style=flat-square&logo=npm&logoColor=white)
```bash
# Install globally
npm install -g @geekist/skeletor

# Use via npx without installing
npx @geekist/skeletor apply
```

### Option 3: ![Homebrew](https://img.shields.io/badge/Homebrew-000000?style=flat-square&logo=homebrew&logoColor=white)
```bash
brew tap theGeekist/skeletor
brew install skeletor
```
Easiest method if Homebrew is installed. 

### Option 4: ![Cargo](https://img.shields.io/badge/Cargo-000000?style=flat-square&logo=rust&logoColor=white)
```bash
cargo install skeletor
```
Installs directly from crates.io.

### Option 5: ![Git](https://img.shields.io/badge/Source-000000?style=flat-square&logo=git&logoColor=white)
```bash
git clone https://github.com/theGeekist/skeletor.git
cd skeletor
cargo install --path .
```
Rust & Cargo need to be installed on your system.  

## Key Features
- Generate Nested Files & Directories Instantly
- Dry-Run Mode – Preview before applying
- Snapshot Mode – Convert an existing folder into YAML
- Ignore Patterns & Binary File Detection
- Metadata & Stats Included

## Snapshot Mode
Capture a YAML snapshot of an existing folder.

**Create a Snapshot**
```bash
# Write .skeletorrc
skeletor snapshot .

# Save to file
skeletor snapshot . -o my-template.yml

# Print YAML to stdout
skeletor snapshot . --stdout
```

**Ignore files and add a note**
```bash
skeletor snapshot -n "Initial snapshot" -i .gitignore -i .git/ .
```

**Preview Before Creating**
```bash
# Quick summary of what would be captured
skeletor snapshot --dry-run .

# Detailed listing with ignore pattern matching
skeletor snapshot --dry-run --verbose .
```

**Common Options**
- `-o custom.yml` → Save snapshot to file (default: `.skeletorrc`)
- `--stdout` → Print snapshot YAML to stdout instead of writing a file (default: write to file)
- `-i "*.log"` → Exclude files based on patterns (default: none; can be used multiple times)
- `-i .gitignore` → Use .gitignore file patterns for exclusion (default: none; auto-detected)
- `--ignore-file .gitignore` → Explicitly read ignore patterns from a file (default: none)
- `-n "Initial snapshot"` → Add custom notes to the snapshot (default: none)
- `--exclude-contents` → Exclude file contents (default: include contents; binary files still detected)
- `--verbose` → Show detailed ignore pattern matching and file processing info (default: off)

## Info Mode
Display metadata from a `.skeletorrc` file.

```bash
# Show info for .skeletorrc
skeletor info

# Show info for custom file
skeletor info my-template.yml
```

## Library Usage
Skeletor can be used as a Rust library for programmatic scaffolding in your applications.

### Add to Cargo.toml
```toml
[dependencies]
skeletor = "0.3"
```

### Basic Usage
```rust
use skeletor::{SkeletorConfig, apply_config};
use std::path::Path;

// Load configuration from YAML string
let config = SkeletorConfig::from_yaml_str(r#"
directories:
  src:
    main.rs: |
      fn main() {
          println!("Hello, world!");
      }
  tests:
    test.rs: "// Test content"
"#)?;

// Apply configuration to target directory
let result = apply_config(&config, Path::new("./my-project"), false, false)?;

println!("Created {} files and {} directories in {:?}",
    result.files_created, result.dirs_created, result.duration);
```

### Use Cases
- **MCP Servers**: Integrate with Model Context Protocol for AI-driven scaffolding
- **Web Services**: Create project templates via REST APIs
- **Build Tools**: Generate code structures in build pipelines
- **IDE Extensions**: Provide scaffolding capabilities in editors
- **Custom CLIs**: Build domain-specific scaffolding tools

See [`examples/library_demo.rs`](examples/library_demo.rs) for a complete example.

## Contributing
Contributions are welcome! Open an issue or submit a pull request.

For comprehensive development guidelines, see [DEVELOPMENT.md](DEVELOPMENT.md).

### Quick Development Setup
```bash
# Clone and set up development environment
git clone https://github.com/theGeekist/skeletor.git
cd skeletor
./scripts/setup-git-hooks.sh

# Run tests and quality checks
cargo test
cargo clippy -- -D warnings
```

### Documentation
- **[DEVELOPMENT.md](DEVELOPMENT.md)**: Complete development workflow and version management guide
- **[CHANGELOG.md](CHANGELOG.md)**: Project history and release notes  
- **Version Management**: Automated system prevents version drift - see [DEVELOPMENT.md](DEVELOPMENT.md#version-management)
- **Testing Standards**: Shared utilities and >80% coverage target - see [DEVELOPMENT.md](DEVELOPMENT.md#testing-standards)

### Releases
This project uses [cargo-release](https://github.com/crate-ci/cargo-release) for automated releases:

```bash
# Dry-run (see what would happen)
cargo release patch        # 0.3.1 → 0.3.2
cargo release minor        # 0.3.1 → 0.4.0  
cargo release major        # 0.3.1 → 1.0.0

# Actual release (maintainers only)
cargo release patch --execute
```

**⚠️ CRITICAL**: Never manually edit version numbers! Use `cargo release` only.
See [DEVELOPMENT.md](DEVELOPMENT.md#version-management) for complete version management guidelines.

## License
This project is licensed under the MIT License.
Enjoy effortless scaffolding with Skeletor!

<p align="center">
  <sub>
    Proudly brought to you by 
    <a href="https://github.com/theGeekist" target="_blank">@theGeekist</a> and <a href="https://github.com/pipewrk" target="_blank">@pipewrk</a>
  </sub>
</p>
