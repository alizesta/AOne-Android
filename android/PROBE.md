# Android probe (aone-host, aarch64)

Upstream 9431b9feb87c7b6ac692db6b3730da9a3ade8c04, exit code 0.

```
---

warning: function `capture_approved_foreground_window` is never used
    --> aone_host/src/capture.rs:1028:4
     |
1028 | fn capture_approved_foreground_window(
     |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: function `wipe_credential_blob` is never used
  --> aone_host/src/credential_vault.rs:17:4
   |
17 | fn wipe_credential_blob(bytes: &mut [u8]) {
   |    ^^^^^^^^^^^^^^^^^^^^

warning: function `map_secret_buffer_error` is never used
  --> aone_host/src/credential_vault.rs:21:4
   |
21 | fn map_secret_buffer_error(error: SecretBufferError) -> CredentialVaultError {
   |    ^^^^^^^^^^^^^^^^^^^^^^^

warning: field `capture` is never read
  --> aone_host/src/vision_runtime.rs:26:5
   |
23 | pub struct VisionRuntimeGuidance {
   |            --------------------- field in this struct
...
26 |     capture: CaptureHandle,
   |     ^^^^^^^

warning: `aone-host` (lib) generated 7 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 38.48s
```
