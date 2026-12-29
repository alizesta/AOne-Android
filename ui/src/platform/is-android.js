// Shared PC-only features check this; the Android app keeps its own screens.
export const IS_ANDROID = typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent);
