# Android probe (kira-host, aarch64)

Upstream caaef5ce50e8b966d1203aae4d051bfce1f7c370, exit code 101.

```
error: cargo-ndk panicked! Generating report...
location: /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cargo-ndk-4.1.2/src/cli/mod.rs:523:40
message: unknown package: kira-host
args: ["/home/runner/.cargo/bin/cargo-ndk", "ndk", "-t", "arm64-v8a", "check", "--locked", "-p", "kira-host", "--lib", "--keep-going"]
pwd: /home/runner/work/Kira-Android/Kira-Android/rust
env:
  ACCEPT_EULA="Y"
--
error: end of panic report. Please report the above to: <https://github.com/bbqsrc/cargo-ndk/issues>
---
  PIPX_HOME="/opt/pipx"
  POWERSHELL_DISTRIBUTION_CHANNEL="GitHub-Actions-Linux"
  PSModulePath="/root/.local/share/powershell/Modules:/usr/local/share/powershell/Modules:/opt/microsoft/powershell/7/Modules:/usr/share/az_15.6.1"
  PWD="/home/runner/work/Kira-Android/Kira-Android/rust"
  RUNNER_ARCH="X64"
  RUNNER_ENVIRONMENT="github-hosted"
  RUNNER_NAME="GitHub Actions 1000017369"
  RUNNER_OS="Linux"
  RUNNER_TEMP="/home/runner/work/_temp"
  RUNNER_TOOL_CACHE="/opt/hostedtoolcache"
  RUNNER_TRACKING_ID="github_db30efa2-317c-47e1-9770-45b698870247"
  RUNNER_WORKSPACE="/home/runner/work/Kira-Android"
  RUSTUP_HOME="/home/runner/.rustup"
  RUSTUP_TOOLCHAIN="stable-x86_64-unknown-linux-gnu"
  RUSTUP_TOOLCHAIN_SOURCE="default"
  RUST_RECURSION_COUNT="1"
  SELENIUM_JAR_PATH="/usr/share/java/selenium-server.jar"
  SHELL="/bin/bash"
  SHLVL="0"
  SSL_CERT_DIR="/usr/lib/ssl/certs"
  SSL_CERT_FILE="/usr/lib/ssl/cert.pem"
  SWIFT_PATH="/usr/share/swift/usr/bin"
  SYSTEMD_EXEC_PID="1842"
  USER="runner"
  USE_BAZEL_FALLBACK_VERSION="silent:"
  VCPKG_INSTALLATION_ROOT="/usr/local/share/vcpkg"
  XDG_CONFIG_HOME="/home/runner/.config"
  XDG_RUNTIME_DIR="/run/user/1001"
  _="/home/runner/.cargo/bin/cargo"
error: end of panic report. Please report the above to: <https://github.com/bbqsrc/cargo-ndk/issues>
```
