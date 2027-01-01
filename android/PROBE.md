# Android probe (aone-host, aarch64)

Upstream f077fed9dc924b0ec03632fbc2e8c5121e3f19c2, exit code 101.

```
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> aone_host/src/bootstrap.rs:930:34
    |
930 |     tool_factories.push(Arc::new(crate::vision_runtime::VisionRuntimeGuidance::new(
    |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
933 |         eye_mode_enabled,
--
error: could not compile `aone-host` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install aarch64-linux-android
---
    |
930 |     tool_factories.push(Arc::new(crate::vision_runtime::VisionRuntimeGuidance::new(
    |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
933 |         eye_mode_enabled,
    |         ---------------- argument #3 of type `CaptureHandle` is missing
    |
note: associated function defined here
   --> aone_host/src/vision_runtime.rs:31:12
    |
 30 | impl VisionRuntimeGuidance {
 31 |     pub fn new(
    |            ^^^
...
 34 |         capture: CaptureHandle,
    |         ----------------------
help: provide the argument
    |
930 |     tool_factories.push(Arc::new(crate::vision_runtime::VisionRuntimeGuidance::new(
931 |         voice,
932 |         vision_live,
933 ~         /* CaptureHandle */,
934 ~         eye_mode_enabled,
    |

For more information about this error, try `rustc --explain E0061`.
error: could not compile `aone-host` (lib) due to 1 previous error
note: If the build failed due to a missing target, you can run this command:
note: 
note:     rustup target install aarch64-linux-android
```
