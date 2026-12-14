# cli-which

A POSIX `which` utility in Rust that resolves executable binaries across `PATH`, supporting all-match lookup (`-a`), silent status checks (`-s`), explicit path arguments, and Unix executable permission bits.

---

## Architecture

```text
  command names + PATH env --> [ env::split_paths(PATH) ]
                                         |
                                         v
                           [ is_executable(dir / cmd) ]
                             meta.is_file() && (mode & 0o111 != 0)
                                         |
                                         v
                           First match | All matches (-a) | Silent (-s)
                           ExitCode: 0 (all found) | 1 (any missing)
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `is_executable` permission checker and `resolve_in_path` resolver with isolated temp-dir unit tests. |
| `src/main.rs` | `clap` CLI (`-a`, `-s`, multi-command resolution) and POSIX exit code handling. |
| `tests/cli.rs` | Integration test verifying non-zero exit status on unresolved commands. |

---

## Design Decisions & Trade-Offs

- **Direct Path Short-Circuit:** If an argument already contains `/` (or platform separator), `cli-which` tests it directly instead of joining it onto `PATH` directories.
- **Permission Bit Verification (`0o111`):** On Unix, a regular file inside a `PATH` directory is ignored unless at least one execute bit (`u+x`, `g+x`, or `o+x`) is set.
- **Injectable `path_env` Parameter:** Passing `path_env: &str` into `resolve_in_path` keeps unit tests deterministic and parallel-safe without mutating process-global environment variables.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(C * P)` | `C` queried commands across `P` directories in `PATH`. |
| Space Complexity | `O(M)` | Stores only matched `PathBuf` entries. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-which sh cargo
./target/release/cli-which -a python3
./target/release/cli-which -s docker && echo "docker installed"

make test && make lint
```

---

## Key Engineering Learnings

- **Cross-Platform `PATH` Splitting:** `std::env::split_paths` handles `:` on Unix and `;` on Windows plus quoted directory entries automatically.
- **Silent Mode (`-s`) for Shell Guards:** Suppressing stdout while preserving `0`/`1` exit codes makes `cli-which` ideal for CI prerequisite checks.
