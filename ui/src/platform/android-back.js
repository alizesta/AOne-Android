export function resolveAndroidBackAction({
  drawerOpen = false,
  settingsDetail = false,
  memoryPage = false,
  voicePage = false
} = {}) {
  if (drawerOpen) return "close-drawer";
  if (memoryPage || voicePage) return "open-settings";
  if (settingsDetail) return "show-settings-menu";
  return "delegate";
}
