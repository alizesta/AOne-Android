# Android APK build: failure (upstream 1ca339c, source 70c2ed8)

```
       Error beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
---
dist/index.html                                              0.81 kB │ gzip:  0.40 kB
dist/assets/inter-vietnamese-wght-normal-CBcvBZtf.woff2     10.25 kB
dist/assets/inter-greek-ext-wght-normal-CGAr0uHJ.woff2      11.20 kB
dist/assets/geist-cyrillic-wght-normal-CHSlOQsW.woff2       14.69 kB
dist/assets/geist-latin-ext-wght-normal-DMtmJ5ZE.woff2      15.30 kB
dist/assets/inter-cyrillic-wght-normal-CMZtQduZ.woff2       18.74 kB
dist/assets/inter-greek-wght-normal-CaVNZxsx.woff2          19.07 kB
dist/assets/inter-cyrillic-ext-wght-normal-B2xhLi22.woff2   25.88 kB
dist/assets/geist-latin-wght-normal-Dm3htQBi.woff2          28.40 kB
dist/assets/inter-latin-wght-normal-C2S99t-D.woff2          48.44 kB
dist/assets/inter-latin-ext-wght-normal-CFHvXkgd.woff2      74.32 kB
dist/assets/Vazirmatn-Medium-kfdGqtUI.ttf                  122.65 kB
dist/assets/Vazirmatn-Regular-DjtWZjaf.ttf                 122.75 kB
dist/assets/Vazirmatn-SemiBold-Cob0Iht-.ttf                122.92 kB
dist/assets/Vazirmatn-Bold-CgBSX5Ju.ttf                    123.03 kB
dist/assets/vendor-CN3qVmXw.css                              2.76 kB │ gzip:  0.65 kB
dist/assets/src-CZO64G9o.css                                27.36 kB │ gzip:  5.50 kB
dist/assets/index-BiFFL4AD.css                             199.44 kB │ gzip: 35.00 kB
dist/assets/request-guard-C86lYFXG.js                        0.22 kB │ gzip:  0.15 kB
dist/assets/rolldown-runtime-Dl_DZoUm.js                     0.59 kB │ gzip:  0.35 kB
dist/assets/GalleryPage-obNwaEpV.js                          3.10 kB │ gzip:  1.40 kB
dist/assets/SettingsPage-Dbj-pjcB.js                         3.16 kB │ gzip:  1.61 kB
dist/assets/CompanionWindow-DoPVxieh.js                      6.05 kB │ gzip:  2.75 kB
dist/assets/VoiceControlPage-C-bMWlrj.js                     8.15 kB │ gzip:  3.02 kB
dist/assets/MemoriesPage-Dq_oYCnS.js                        13.40 kB │ gzip:  4.35 kB
dist/assets/VoicePage-C5OCGwse.js                           41.86 kB │ gzip: 12.92 kB
dist/assets/ChatWorkspace-Di7_Djll.js                       84.43 kB │ gzip: 27.43 kB
dist/assets/src-17YONoL_.js                                 87.95 kB │ gzip: 26.96 kB
dist/assets/index-CABm7HcU.js                               91.89 kB │ gzip: 31.72 kB
dist/assets/glisse-vendor-B72nIFez.js                      167.15 kB │ gzip: 47.17 kB
dist/assets/react-vendor-DCOlpqOh.js                       218.23 kB │ gzip: 68.14 kB

[32m✓ built in 257ms[39m
[UI] Production output cached (33 files).
Traceback (most recent call last):
  File "/home/runner/work/Kira-Android/Kira-Android/android/native.py", line 74, in <module>
    raise RuntimeError(f"Expected one versionCode in {gradle}, found {len(matches)}")
RuntimeError: Expected one versionCode in /home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/build.gradle.kts, found 0
beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
       Error beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
```
