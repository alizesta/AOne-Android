# Android APK build: failure (upstream 10cffa1, source 4358718)

```
---
info: downloading component rust-std
  File "android/prepare.py", line 15
    shutil.copy("android/fixes.css", "ui/src/android-fixes.css")\n\n# Install Android-only composer and theme styles after upstream sync.\nshutil.copy("android/android-ux.css", "ui/src/platform/android-ux.css")
                                                                 ^
SyntaxError: unexpected character after line continuation character
```
