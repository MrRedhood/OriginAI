# Testing

Run from the repository root on Linux x86-64. Use Rust stable with rustfmt and Clippy, CMake 3.22+, Make, GCC with sanitizer runtimes, binutils and Python 3.11+. Cargo.lock fixes Rust dependencies. Python uses the standard library.

| Command | Evidence |
| --- | --- |
| `bash tools/check.sh` | Formatting, Clippy with warnings denied, CMake/CTest, cargo test, optimized Linux library and CLI, exported-symbol comparison, linked C11 consumer, Python smoke scenarios |
| `bash tools/sanitize.sh` | C++ unit suite under ASan, LSan and UBSan, JUnit in reports/native.xml |
| `python3 tools/scenarios.py --extended` | Uses the release CLI built by check.sh. Writes reports/extended.json |
| `bash tools/android.sh` | API 24 NDK builds, machine types and export lists for both ARM ABIs |
| `bash tools/package.sh v0.1.0` | After all builds, enforces Cargo version, verifies an extracted payload and archive checksum |

A traced sandbox can prevent LSan from examining threads. Run with ASAN_OPTIONS=detect_leaks=0 only when necessary and report that leak detection was skipped. CI runs with leak detection enabled. The sanitizer target covers C++ and its native test driver. Rust and the cross-language path are covered by functional tests.

## Reference and stress checks

Seed 12345, five_founders, no directives, 365 days gives SHA-256 `11096ee2957d05f7434e73ce435a28c0f2d9d1dfba023a434b83ca735b83cb11`. Rust and C consumers assert this vector. Python independently recomputes the digest from the emitted JSON. Investigate drift before accepting new vectors.

The extended suite uses generator seed 4486 and 16 full 32-year runs with 256 distinct directives and 24 checkpoint reloads each. It compares identical reruns, continuous execution, resume, validation and replay. It checks accounting at every checkpoint, invalid input rejection and a drought extinction fixture. Median wall time in nanoseconds includes CLI launch and JSON output for each direct full-horizon run. Treat this as a host trend metric only.

## GitHub Actions

- CI runs on every main push and supports manual dispatch. It also builds both Android targets with the same NDK setup used by the release job.
- Nightly runs at 02:37 UTC and supports manual dispatch. It extends the current founder simulation through the available horizon. No civilization-scale population model is present.
- Verify release candidate runs on version tags matching the Cargo version. It repeats mandatory checks and packages a private Actions artifact. No publication step exists.

A local pass does not establish a hosted pass. Check workflow conclusions for the exact commit. CI and nightly upload reports even after failures when available.
